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
#[byte_size(24)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { #[offset(0)] #[byte_size(24)] base_ : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ , }
impl std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { type DifferenceType = i64 ; type ValueType = Vec<i8> ; type Pointer = Ptr< Vec<i8> > ; type Reference = LvalueRef<Vec<i8> >; type IteratorCategory = RandomAccessIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ { #[offset(0)] #[byte_size(24)] base_ : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , }
impl std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ { type DifferenceType = i64 ; type ValueType = Vec<i8> ; type Pointer = Ptr< Vec<i8> > ; type Reference = LvalueRef<Const<Vec<i8> >>; type IteratorCategory = RandomAccessIteratorTag ; }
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
    type DifferenceType = i64;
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
    type DifferenceType = i64;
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
impl std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_ { pub  fn constructor_7(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_ >, ) { let _a0 = _a0.as_pointer(); field!(this, __base).write({ (*_a0.upgrade().deref()) . __base  } ); field!(this, element).write(field!(_a0, element).with_mut(|__v: &mut Vec<i8>| __v.take_chars()) ); } }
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
thread_local!(
    pub static value_1: Value<usize> = Rc::new(RefCell::new(2));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_tuple_size_std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int__
{}
pub fn __cpp2rust_element_2(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_ >,
) -> LvalueRef<Vec<i8>> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ref!(elements, element).as_pointer());
}
pub fn __cpp2rust_element_3(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__int_>,
) -> LvalueRef<i32> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_4(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_ >>,
) -> LvalueRef<Const<Vec<i8>>> {
    let elements = elements.const_cast();
    return LvalueRef::bind(field_ref!(elements, element).as_pointer());
}
pub fn __cpp2rust_element_5(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_1__int_>>,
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
impl std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ {
    pub fn constructor_3_1(this: Ptr<Self>, values_0: Ptr<i8>, values_1: RvalueRef<i32>) {
        let values_1 = values_1.as_pointer();
        std___cpp2rust_tuple_elements_0__std_basic_string_char__std_char_traits_char___std_allocator_char____int_::constructor_2_1(field_ptr!(this, __elements), <std___cpp2rust_elements_tag >::default() , (values_0 ).clone() , RvalueRef::bind((values_1 ).clone() )) ;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_tuple_std_basic_string_char___int__unusable {}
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
        {
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::__swap_32_0_1 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , <std___cpp2rust_indices_0__1_ >::default() , )
        };
    }
    fn __assign_moved_30_class_std_basic_string_char__int_0_1(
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
                ({ __cpp2rust_element_2(LvalueRef::bind(field_ptr!(this, __elements))) })
                    .as_pointer(),
                ({ __cpp2rust_element_2(LvalueRef::bind(field_ptr!(other, __elements))) })
                    .as_pointer(),
            ) {
                (__tmp_0, __tmp_1) => {
                    __tmp_0.write(__tmp_1.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
                }
            };
            let __rhs = ({
                __cpp2rust_element_3(LvalueRef::bind(field_ptr!(
                    field_ptr!(other, __elements),
                    __base
                )))
            })
            .as_pointer()
            .read();
            ({
                __cpp2rust_element_3(LvalueRef::bind(field_ptr!(
                    field_ptr!(this, __elements),
                    __base
                )))
            })
            .as_pointer()
            .write(__rhs)
        };
    }
    fn __swap_32_0_1(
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
                (({ __cpp2rust_element_2(LvalueRef::bind(field_ptr!(this, __elements))) })
                    .as_pointer())
                .bind_lvalue(),
                (({ __cpp2rust_element_2(LvalueRef::bind(field_ptr!(other, __elements))) })
                    .as_pointer())
                .bind_lvalue(),
            );
            swap(
                (({
                    __cpp2rust_element_3(LvalueRef::bind(field_ptr!(
                        field_ptr!(this, __elements),
                        __base
                    )))
                })
                .as_pointer())
                .bind_lvalue(),
                (({
                    __cpp2rust_element_3(LvalueRef::bind(field_ptr!(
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
        {
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::__assign_moved_30_class_std_basic_string_char__int_0_1 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , <std___cpp2rust_indices_0__1_ >::default() , )
        };
        return LvalueRef::bind((this).clone());
    }
}
pub fn get_6(
    t: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
) -> LvalueRef<Const<Vec<i8>>> {
    let t = t.const_cast();
    return LvalueRef::bind(
        ({ __cpp2rust_element_4(LvalueRef::bind(field_ptr!(t, __elements))) }).const_cast(),
    );
}
pub fn get_7(
    t: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
) -> LvalueRef<Const<i32>> {
    let t = t.const_cast();
    return LvalueRef::bind(
        ({
            __cpp2rust_element_5(LvalueRef::bind(field_ptr!(
                field_ptr!(t, __elements),
                __base
            )))
        })
        .const_cast(),
    );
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
        return ((&(*({ get_6(LvalueRef::bind((a).clone())) })
            .const_cast()
            .upgrade()
            .deref()))
            == (&(*({ get_6(LvalueRef::bind((b).clone())) })
                .const_cast()
                .upgrade()
                .deref())))
            && ({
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
        return ({
            ({ get_7(LvalueRef::bind((a).clone())) })
                .const_cast()
                .read()
        } == {
            ({ get_7(LvalueRef::bind((b).clone())) })
                .const_cast()
                .read()
        }) && ({
            __cpp2rust_tuple_equal_10(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_tuple_equal_10(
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
pub fn operator_eq_11(
    a: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
    b: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        __cpp2rust_tuple_equal_8(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
    };
}
pub fn __cpp2rust_element_order_12(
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
pub fn __cpp2rust_element_order_13(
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
        let order: Value<libcc2rs::StrongOrdering> = Rc::new(RefCell::new({
            __cpp2rust_element_order_12(
                LvalueRef::bind(({ get_6(LvalueRef::bind((a).clone())) }).const_cast()),
                LvalueRef::bind(({ get_6(LvalueRef::bind((b).clone())) }).const_cast()),
            )
        }));
        if !(libcc2rs::is_eq({ *order.borrow() })) {
            return *order.borrow();
        }
        return {
            __cpp2rust_tuple_order_15(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
        };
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
        let order: Value<libcc2rs::StrongOrdering> = Rc::new(RefCell::new({
            __cpp2rust_element_order_13(
                LvalueRef::bind(({ get_7(LvalueRef::bind((a).clone())) }).const_cast()),
                LvalueRef::bind(({ get_7(LvalueRef::bind((b).clone())) }).const_cast()),
            )
        }));
        if !(libcc2rs::is_eq({ *order.borrow() })) {
            return *order.borrow();
        }
        return {
            __cpp2rust_tuple_order_16(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_tuple_order_16(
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
        return *libcc2rs::strong_ordering_equal().upgrade().deref();
    }
    panic!("ub: non-void function does not return a value")
}
pub fn operator_cmp_17(
    a: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
    b: LvalueRef<
        Const<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_>,
    >,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        __cpp2rust_tuple_order_14(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
    };
}
pub fn __cpp2rust_new_node_18(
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
pub fn __cpp2rust_new_node_19(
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
pub fn __cpp2rust_new_node_20(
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
pub fn __cpp2rust_new_node_21(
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
pub fn __cpp2rust_new_element_22(
    allocator: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    args: RvalueRef<Vec<i8>>,
) -> Ptr<Vec<i8>> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            __cpp2rust_new_node_18(
                LvalueRef::bind((allocator).clone()),
                RvalueRef::bind((args).clone()),
            )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_element_23(
    allocator: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    args: LvalueRef<Const<Vec<i8>>>,
) -> Ptr<Vec<i8>> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            __cpp2rust_new_node_19(
                LvalueRef::bind((allocator).clone()),
                LvalueRef::bind((args).clone()),
            )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_24(
    allocator: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    mut object: Ptr<Vec<i8>>,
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
pub fn __cpp2rust_delete_25(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    mut object: Ptr<std___cpp2rust_list_node_int_>,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_copied_26(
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
pub fn __cpp2rust_copied_27(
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
pub fn __cpp2rust_same_allocator_28(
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
pub fn __cpp2rust_same_allocator_29(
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
pub fn __cpp2rust_takes_memory_30(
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
pub fn __cpp2rust_takes_memory_31(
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
pub fn __cpp2rust_move_allocator_32(
    allocator: LvalueRef<CxxAllocator<Vec<i8>>>,
    other: LvalueRef<CxxAllocator<Vec<i8>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_33(
    allocator: LvalueRef<CxxAllocator<i32>>,
    other: LvalueRef<CxxAllocator<i32>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_swap_allocators_34(
    a: LvalueRef<CxxAllocator<Vec<i8>>>,
    b: LvalueRef<CxxAllocator<Vec<i8>>>,
) {
    let a = a.as_pointer();
    let b = b.as_pointer();
    {}
}
pub fn __cpp2rust_swap_allocators_35(
    a: LvalueRef<CxxAllocator<i32>>,
    b: LvalueRef<CxxAllocator<i32>>,
) {
    let a = a.as_pointer();
    let b = b.as_pointer();
    {}
}
pub fn __cpp2rust_equal_36(
    a: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
    b: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    let i : Value<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(  { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_20 ( LvalueRef::bind((a ).clone()) , ) }   )) ;
    let j : Value<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(  { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_20 ( LvalueRef::bind((b ).clone()) , ) }   )) ;
    'loop_: while {
        temporary!(__tmp_2: Value<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (!({
            temporary!(
                __tmp_2 = Rc::new(RefCell::new({
                    std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_23 ( LvalueRef::bind((a ).clone()) , )
                }))
            );
            operator_eq_37(
                LvalueRef::bind(i.as_pointer()),
                LvalueRef::bind(__tmp_2.as_pointer()),
            )
        })) && (!({
            temporary!(
                __tmp_3 = Rc::new(RefCell::new({
                    std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_23 ( LvalueRef::bind((b ).clone()) , )
                }))
            );
            operator_eq_37(
                LvalueRef::bind(j.as_pointer()),
                LvalueRef::bind(__tmp_3.as_pointer()),
            )
        }))
    } {
        if ! (   (&(*(  { std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_deref ( LvalueRef::bind(i .as_pointer() ) , ) }   ).const_cast().upgrade().deref()) ) == (&(*(  { std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_deref ( LvalueRef::bind(j .as_pointer() ) , ) }   ).const_cast().upgrade().deref()) )   ) { return false ;
}
        std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_inc_7 ( LvalueRef::bind(i .as_pointer() ) , ) ;
        std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_inc_7 ( LvalueRef::bind(j .as_pointer() ) , ) ;
    }
    return {
        temporary!(__tmp_4: Value<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_5: Value<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_4 = Rc::new(RefCell::new({
                    std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_23 ( LvalueRef::bind((a ).clone()) , )
                }))
            );
            operator_eq_37(
                LvalueRef::bind(i.as_pointer()),
                LvalueRef::bind(__tmp_4.as_pointer()),
            )
        }) && ({
            temporary!(
                __tmp_5 = Rc::new(RefCell::new({
                    std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_23 ( LvalueRef::bind((b ).clone()) , )
                }))
            );
            operator_eq_37(
                LvalueRef::bind(j.as_pointer()),
                LvalueRef::bind(__tmp_5.as_pointer()),
            )
        })
    };
}
pub fn __cpp2rust_equal_38(
    a: LvalueRef<Const<std_list_int__std_allocator_int__>>,
    b: LvalueRef<Const<std_list_int__std_allocator_int__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    let i: Value<std___cpp2rust_list_iterator_int__true_> = Rc::new(RefCell::new({
        std_list_int__std_allocator_int__::begin_20(LvalueRef::bind((a).clone()))
    }));
    let j: Value<std___cpp2rust_list_iterator_int__true_> = Rc::new(RefCell::new({
        std_list_int__std_allocator_int__::begin_20(LvalueRef::bind((b).clone()))
    }));
    'loop_: while {
        temporary!(__tmp_6: Value<std___cpp2rust_list_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_7: Value<std___cpp2rust_list_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (!({
            temporary!(
                __tmp_6 = Rc::new(RefCell::new({
                    std_list_int__std_allocator_int__::end_23(LvalueRef::bind((a).clone()))
                }))
            );
            operator_eq_39(
                LvalueRef::bind(i.as_pointer()),
                LvalueRef::bind(__tmp_6.as_pointer()),
            )
        })) && (!({
            temporary!(
                __tmp_7 = Rc::new(RefCell::new({
                    std_list_int__std_allocator_int__::end_23(LvalueRef::bind((b).clone()))
                }))
            );
            operator_eq_39(
                LvalueRef::bind(j.as_pointer()),
                LvalueRef::bind(__tmp_7.as_pointer()),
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
        temporary!(__tmp_8: Value<std___cpp2rust_list_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_9: Value<std___cpp2rust_list_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_8 = Rc::new(RefCell::new({
                    std_list_int__std_allocator_int__::end_23(LvalueRef::bind((a).clone()))
                }))
            );
            operator_eq_39(
                LvalueRef::bind(i.as_pointer()),
                LvalueRef::bind(__tmp_8.as_pointer()),
            )
        }) && ({
            temporary!(
                __tmp_9 = Rc::new(RefCell::new({
                    std_list_int__std_allocator_int__::end_23(LvalueRef::bind((b).clone()))
                }))
            );
            operator_eq_39(
                LvalueRef::bind(j.as_pointer()),
                LvalueRef::bind(__tmp_9.as_pointer()),
            )
        })
    };
}
pub fn __cpp2rust_three_way_40(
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
pub fn __cpp2rust_three_way_41(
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
pub fn __cpp2rust_compare_42(
    a: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
    b: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    let i : Value<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(  { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_20 ( LvalueRef::bind((a ).clone()) , ) }   )) ;
    let j : Value<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(  { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_20 ( LvalueRef::bind((b ).clone()) , ) }   )) ;
    'loop_: while {
        temporary!(__tmp_10: Value<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_11: Value<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (!({
            temporary!(
                __tmp_10 = Rc::new(RefCell::new({
                    std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_23 ( LvalueRef::bind((a ).clone()) , )
                }))
            );
            operator_eq_37(
                LvalueRef::bind(i.as_pointer()),
                LvalueRef::bind(__tmp_10.as_pointer()),
            )
        })) && (!({
            temporary!(
                __tmp_11 = Rc::new(RefCell::new({
                    std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_23 ( LvalueRef::bind((b ).clone()) , )
                }))
            );
            operator_eq_37(
                LvalueRef::bind(j.as_pointer()),
                LvalueRef::bind(__tmp_11.as_pointer()),
            )
        }))
    } {
        let order: Value<libcc2rs::StrongOrdering> = Rc::new(RefCell::new({
            __cpp2rust_three_way_40 ( LvalueRef ::bind ( (  { std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_deref ( LvalueRef::bind(i .as_pointer() ) , ) }   ).const_cast() ) , LvalueRef ::bind ( (  { std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_deref ( LvalueRef::bind(j .as_pointer() ) , ) }   ).const_cast() ) , )
        }));
        if !(libcc2rs::is_eq({ *order.borrow() })) {
            return *order.borrow();
        }
        std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_inc_7 ( LvalueRef::bind(i .as_pointer() ) , ) ;
        std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_inc_7 ( LvalueRef::bind(j .as_pointer() ) , ) ;
    }
    return if {
        temporary!(__tmp_12: Value<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        !({
            temporary!(
                __tmp_12 = Rc::new(RefCell::new({
                    std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_23 ( LvalueRef::bind((a ).clone()) , )
                }))
            );
            operator_eq_37(
                LvalueRef::bind(i.as_pointer()),
                LvalueRef::bind(__tmp_12.as_pointer()),
            )
        })
    } {
        *libcc2rs::strong_ordering_greater().upgrade().deref()
    } else {
        if {
            temporary!(__tmp_13: Value<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !({
                temporary!(
                    __tmp_13 = Rc::new(RefCell::new({
                        std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_23 ( LvalueRef::bind((b ).clone()) , )
                    }))
                );
                operator_eq_37(
                    LvalueRef::bind(j.as_pointer()),
                    LvalueRef::bind(__tmp_13.as_pointer()),
                )
            })
        } {
            *libcc2rs::strong_ordering_less().upgrade().deref()
        } else {
            *libcc2rs::strong_ordering_equal().upgrade().deref()
        }
    };
}
pub fn __cpp2rust_compare_43(
    a: LvalueRef<Const<std_list_int__std_allocator_int__>>,
    b: LvalueRef<Const<std_list_int__std_allocator_int__>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    let i: Value<std___cpp2rust_list_iterator_int__true_> = Rc::new(RefCell::new({
        std_list_int__std_allocator_int__::begin_20(LvalueRef::bind((a).clone()))
    }));
    let j: Value<std___cpp2rust_list_iterator_int__true_> = Rc::new(RefCell::new({
        std_list_int__std_allocator_int__::begin_20(LvalueRef::bind((b).clone()))
    }));
    'loop_: while {
        temporary!(__tmp_14: Value<std___cpp2rust_list_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_15: Value<std___cpp2rust_list_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (!({
            temporary!(
                __tmp_14 = Rc::new(RefCell::new({
                    std_list_int__std_allocator_int__::end_23(LvalueRef::bind((a).clone()))
                }))
            );
            operator_eq_39(
                LvalueRef::bind(i.as_pointer()),
                LvalueRef::bind(__tmp_14.as_pointer()),
            )
        })) && (!({
            temporary!(
                __tmp_15 = Rc::new(RefCell::new({
                    std_list_int__std_allocator_int__::end_23(LvalueRef::bind((b).clone()))
                }))
            );
            operator_eq_39(
                LvalueRef::bind(j.as_pointer()),
                LvalueRef::bind(__tmp_15.as_pointer()),
            )
        }))
    } {
        let order: Value<libcc2rs::StrongOrdering> = Rc::new(RefCell::new({
            __cpp2rust_three_way_41(
                LvalueRef::bind(
                    ({
                        std___cpp2rust_list_iterator_int__true_::operator_deref(LvalueRef::bind(
                            i.as_pointer(),
                        ))
                    })
                    .const_cast(),
                ),
                LvalueRef::bind(
                    ({
                        std___cpp2rust_list_iterator_int__true_::operator_deref(LvalueRef::bind(
                            j.as_pointer(),
                        ))
                    })
                    .const_cast(),
                ),
            )
        }));
        if !(libcc2rs::is_eq({ *order.borrow() })) {
            return *order.borrow();
        }
        std___cpp2rust_list_iterator_int__true_::operator_inc_6(LvalueRef::bind(i.as_pointer()));
        std___cpp2rust_list_iterator_int__true_::operator_inc_6(LvalueRef::bind(j.as_pointer()));
    }
    return if {
        temporary!(__tmp_16: Value<std___cpp2rust_list_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        !({
            temporary!(
                __tmp_16 = Rc::new(RefCell::new({
                    std_list_int__std_allocator_int__::end_23(LvalueRef::bind((a).clone()))
                }))
            );
            operator_eq_39(
                LvalueRef::bind(i.as_pointer()),
                LvalueRef::bind(__tmp_16.as_pointer()),
            )
        })
    } {
        *libcc2rs::strong_ordering_greater().upgrade().deref()
    } else {
        if {
            temporary!(__tmp_17: Value<std___cpp2rust_list_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !({
                temporary!(
                    __tmp_17 = Rc::new(RefCell::new({
                        std_list_int__std_allocator_int__::end_23(LvalueRef::bind((b).clone()))
                    }))
                );
                operator_eq_39(
                    LvalueRef::bind(j.as_pointer()),
                    LvalueRef::bind(__tmp_17.as_pointer()),
                )
            })
        } {
            *libcc2rs::strong_ordering_less().upgrade().deref()
        } else {
            *libcc2rs::strong_ordering_equal().upgrade().deref()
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
impl std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { pub  fn constructor_2(this: Ptr<Self>, mut slots: Ptr< Ptr< Vec<i8> > > , mut mask: usize , mut position: usize , ) { field!(this, __slots_).write((slots ).clone() ); field!(this, __mask_).write(mask ); field!(this, __position_).write(position ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Vec<i8> > { let this = this.const_cast(); return LvalueRef ::bind (   elem!(field!(this , __slots_).cloned() ,   field!(this , __position_).read() & field!(this , __mask_).read()   ) .read()   ) ;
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
impl std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { pub  fn constructor_2(this: Ptr<Self>, mut slots: Ptr< Ptr< Vec<i8> > > , mut mask: usize , mut position: usize , ) { field!(this, __slots_).write((slots ).clone() ); field!(this, __mask_).write(mask ); field!(this, __position_).write(position ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<Vec<i8> >> { let this = this.const_cast(); return LvalueRef ::bind (   elem!(field!(this , __slots_).cloned() ,   field!(this , __position_).read() & field!(this , __mask_).read()   ) .read()   ) ;
} pub fn operator_inc_7 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > { let this = this.as_pointer(); field!(this , __position_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl IteratorTraits for std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { type DifferenceType = isize ; type ValueType = Vec<i8> ; type Pointer = Ptr< Vec<i8> > ; type Reference = LvalueRef<Const<Vec<i8> >>; type IteratorCategory = RandomAccessIteratorTag ; }
pub fn operator_eq_37(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __position_).read() } == { field!(b, __position_).read() };
}
pub fn operator_eq_44(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ >>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ >>,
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
impl std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub  fn constructor_6(this: Ptr<Self>, values: ParameterObject<CxxInitializerList<Vec<i8>> >, allocator: LvalueRef<Const<CxxAllocator<Vec<i8>> >>, ) { let values = values.as_pointer(); let allocator = allocator.const_cast(); field!(this, slots_).write(Ptr::<Ptr< Vec<i8> >>::null() ); field!(this, capacity_).write(0_usize ); field!(this, first_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, allocator_).write(Default::default() );   { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__append_70_const_class_std_basic_string_char__ptr ( LvalueRef::bind(this.clone()) ,  { ( *values.upgrade().deref()  ).begin() }  ,  { ( *values.upgrade().deref()  ).end() }  , ) }   ;
} pub  fn constructor_7(this: Ptr<Self>, other: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>, ) { let other = other.const_cast(); field!(this, slots_).write(Ptr::<Ptr< Vec<i8> >>::null() ); field!(this, capacity_).write(0_usize ); field!(this, first_).write(0_usize ); field!(this, size_).write(0_usize );   { __cpp2rust_copied_26 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__append_70_class_std___cpp2rust_deque_iterator_class_std_basic_string_char___true_ ( LvalueRef::bind(this.clone()) ,   { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_20 ( LvalueRef::bind((other ).clone()) , ) }   ,   { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_23 ( LvalueRef::bind((other ).clone()) , ) }   , ) }   ;
} pub  fn constructor_9(this: Ptr<Self>, other: RvalueRef<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let other = other.as_pointer(); field!(this, slots_).write(field!(other, slots_).cloned() ); field!(this, capacity_).write(field!(other, capacity_).read() ); field!(this, first_).write(field!(other, first_).read() ); field!(this, size_).write(field!(other, size_).read() ); field!(this, allocator_).write(Default::default() ); field!(other, slots_) .write( Ptr::<Ptr< Vec<i8> >>::null() ) ;
field!(other, capacity_) .write( 0_usize ) ;
field!(other, first_) .write( 0_usize ) ;
field!(other, size_) .write( 0_usize ) ;
} pub fn begin_19 ( this: LvalueRef<Self> , ) -> std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { let this = this.as_pointer(); return   { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__iterator ( LvalueRef::bind(this.clone()) , 0_usize , ) }   ;
} pub fn begin_20 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { let this = this.const_cast(); return   { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__const_iterator ( LvalueRef::bind(this.clone()) , 0_usize , ) }   ;
} pub fn end_22 ( this: LvalueRef<Self> , ) -> std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { let this = this.as_pointer(); return   { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__iterator ( LvalueRef::bind(this.clone()) , field!(this , size_).read() , ) }   ;
} pub fn end_23 ( this: LvalueRef<Const<Self>> , ) -> std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { let this = this.const_cast(); return   { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__const_iterator ( LvalueRef::bind(this.clone()) , field!(this , size_).read() , ) }   ;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return field!(this , size_).read() ;
} pub fn push_back_45 ( this: LvalueRef<Self> , value: LvalueRef<Const<Vec<i8> >>, ) { let this = this.as_pointer(); let value = value.const_cast();   { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__link_back ( LvalueRef::bind(this.clone()) ,   { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__new_63_const_class_std_basic_string_char__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (value ).clone() ) , ) }   , ) }   ;
} pub fn push_back_46 ( this: LvalueRef<Self> , value: RvalueRef<Vec<i8> >, ) { let this = this.as_pointer(); let value = value.as_pointer();   { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__link_back ( LvalueRef::bind(this.clone()) ,   { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__new_63_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (value ).clone() ) , ) }   , ) }   ;
} pub fn pop_front ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__delete ( LvalueRef::bind(this.clone()) ,   elem!(field!(this , slots_).cloned() ,   field!(this , first_).read() & ( ( field!(this , capacity_).read() ) . wrapping_sub ( 1_usize ) )   ) .read()   , ) }   ;
field!(this , first_) .with_mut(|__v| { __v. prefix_inc (); }) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_dec (); }) ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); 'loop_: while   field!(this , size_).read() > 0_usize   {   { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::pop_front ( LvalueRef::bind(this.clone()) , ) }   ;
} } pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let this = this.as_pointer(); let other = other.as_pointer();   { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
  { __cpp2rust_swap_allocators_34 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
} fn __delete ( this: LvalueRef<Self> , mut value : Ptr< Vec<i8> > , ) { let this = this.as_pointer();   { __cpp2rust_delete_24 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (value ).clone() , ) }   ;
} fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); swap((field_ptr!(this , slots_) ).bind_lvalue(), (field_ptr!(other , slots_) ).bind_lvalue()) ;
swap(((field_ptr!(this , capacity_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , capacity_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap(((field_ptr!(this , first_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , first_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if   { __cpp2rust_same_allocator_28 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} else { { let position : Value<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > = Rc::new(RefCell::new(  { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_19 ( LvalueRef::bind((other ).clone()) , ) }   )) ;
;
;
'loop_: while { temporary!(__tmp_18: Value<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));! (   { temporary!(__tmp_18 = Rc::new(RefCell::new(  { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_22 ( LvalueRef::bind((other ).clone()) , ) }   ))); operator_eq_44 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_18.as_pointer() ) , ) }   ) } { 'for_body: {   { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::push_back_46 ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).as_pointer() ) , ) }   ;
} std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ :: operator_inc_7 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} } fn __iterator ( this: LvalueRef<Const<Self>> , mut index : usize , ) -> std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { let this = this.const_cast(); return { let __v: Value<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_2(__v.as_pointer(), field!(this , slots_).cloned() , ( field!(this , capacity_).read() ) . wrapping_sub ( 1_usize ) , ( field!(this , first_).read() ) . wrapping_add ( index ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __const_iterator ( this: LvalueRef<Const<Self>> , mut index : usize , ) -> std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { let this = this.const_cast(); return { let __v: Value<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_2(__v.as_pointer(), field!(this , slots_).cloned() , ( field!(this , capacity_).read() ) . wrapping_sub ( 1_usize ) , ( field!(this , first_).read() ) . wrapping_add ( index ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __reserve_one ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if   field!(this , size_).read() < field!(this , capacity_).read()   { ;
return ;
;
} let mut capacity : usize = if   field!(this , capacity_).read() == 0_usize   { 8_usize } else { ( field!(this , capacity_).read() ) . wrapping_mul ( 2_usize ) } ;
;
;
let mut slots : Ptr< Ptr< Vec<i8> > > = Ptr::alloc_array((0..capacity ).map(|_| Ptr::<Vec<i8>>::null()).collect::<Box<[Ptr< Vec<i8> > ]>>()) ;
;
;
{ let mut i : usize = 0_usize ;
;
;
'loop_: while   i < field!(this , size_).read()   { 'for_body: { elem!(slots , i ) .write(   elem!(field!(this , slots_).cloned() ,   ( ( field!(this , first_).read() ) . wrapping_add ( i ) ) & ( ( field!(this , capacity_).read() ) . wrapping_sub ( 1_usize ) )   ) .read()   ) ;
} i . prefix_inc () ;
} } field!(this , slots_).cloned() .delete() ;
field!(this , slots_) .write( (slots ).clone() ) ;
field!(this , capacity_) .write( capacity ) ;
field!(this , first_) .write( 0_usize ) ;
} fn __link_back ( this: LvalueRef<Self> , mut value : Ptr< Vec<i8> > , ) { let this = this.as_pointer();   { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__reserve_one ( LvalueRef::bind(this.clone()) , ) }   ;
elem!(field!(this , slots_).cloned() ,   ( ( field!(this , first_).read() ) . wrapping_add ( field!(this , size_).read() ) ) & ( ( field!(this , capacity_).read() ) . wrapping_sub ( 1_usize ) )   ) .write( (value ).clone() ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
} fn __new_63_class_std_basic_string_char_ ( this: LvalueRef<Self> , args: RvalueRef<Vec<i8> >, ) -> Ptr< Vec<i8> > { let this = this.as_pointer(); let args = args.as_pointer(); return   { __cpp2rust_new_element_22 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_63_const_class_std_basic_string_char__ref ( this: LvalueRef<Self> , args: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< Vec<i8> > { let this = this.as_pointer(); let args = args.const_cast(); return   { __cpp2rust_new_element_23 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __append_70_const_class_std_basic_string_char__ptr ( this: LvalueRef<Self> , mut first : Ptr< Vec<i8> > , mut last : Ptr< Vec<i8> > , ) { let this = this.as_pointer(); 'loop_: while  { (first ).clone() } != { (last ).clone() }  {   { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::push_back_45 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (first ).clone() ) , ) }   ;
first . prefix_inc () ;
} } fn __append_70_class_std___cpp2rust_deque_iterator_class_std_basic_string_char___true_ ( this: LvalueRef<Self> , first : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , last : std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , ) { let this = this.as_pointer(); let first : Value<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >  = Rc::new(RefCell::new(first)) ;
let last : Value<std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >  = Rc::new(RefCell::new(last)) ;
'loop_: while ! (   { operator_eq_37 ( LvalueRef ::bind ( first .as_pointer() ) , LvalueRef ::bind ( last .as_pointer() ) , ) }   ) {   { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::push_back_45 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_deref ( LvalueRef::bind(first .as_pointer() ) , ) }   ).const_cast() ) , ) }   ;
std___cpp2rust_deque_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_inc_7 ( LvalueRef::bind(first .as_pointer() ) , ) ;
} } }
impl Destructible for std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::clear ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , slots_).cloned() .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl MoveAssignable for std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) -> LvalueRef<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ > { let this = this.as_pointer(); let other = other.as_pointer(); if   this != ( other )   {   { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::clear ( LvalueRef::bind(this.clone()) , ) }   ;
if   { __cpp2rust_takes_memory_30 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { __cpp2rust_move_allocator_32 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} else {   { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} } return LvalueRef ::bind ( (this ).clone() ) ;
} }
pub fn operator_eq_45(
    a: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
    b: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({
        {
            std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::size ( LvalueRef::bind((a ).clone()) , )
        }
    } == {
        {
            std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::size ( LvalueRef::bind((b ).clone()) , )
        }
    }) && ({
        __cpp2rust_equal_36(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
    });
}
pub fn operator_cmp_46(
    a: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
    b: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return { __cpp2rust_compare_42(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) };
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
        field!(this, value).write(args.read());
    }
}
impl std___cpp2rust_list_node_int_ {
    pub fn constructor_1_2(this: Ptr<Self>, args: LvalueRef<Const<i32>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_list_link>::default());
        field!(this, value).write(args.read());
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
            (field!(this, __link_).cloned()).map_non_null(|__p| __p
                .derived_ptr::<std___cpp2rust_list_node_int_>(offset_of_field!(
                    std___cpp2rust_list_node_int_,
                    __base
                ))),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_list_iterator_int__false_> {
        let this = this.as_pointer();
        field!(this, __link_).write(field!(field!(this, __link_).cloned(), next).cloned());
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
        field!(this, __link_).write(field!(other, __link_).cloned());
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
            (field!(this, __link_).cloned()).map_non_null(|__p| __p
                .derived_ptr::<std___cpp2rust_list_node_int_>(offset_of_field!(
                    std___cpp2rust_list_node_int_,
                    __base
                ))),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_list_iterator_int__true_> {
        let this = this.as_pointer();
        field!(this, __link_).write(field!(field!(this, __link_).cloned(), next).cloned());
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits for std___cpp2rust_list_iterator_int__true_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub fn operator_eq_39(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_int__true_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_int__true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } == { field!(b, __link_).cloned() };
}
pub fn operator_eq_47(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_int__false_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_int__false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } == { field!(b, __link_).cloned() };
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
        {
            std_list_int__std_allocator_int__::__reset(LvalueRef::bind(this.clone()))
        };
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
        {
            std_list_int__std_allocator_int__::__reset(LvalueRef::bind(this.clone()))
        };
        {
            temporary!(__tmp_19: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_list_int__std_allocator_int__::insert_52_const_int_ptr_0(
                    LvalueRef::bind(this.clone()),
                    {
                        let __v: Value<std___cpp2rust_list_iterator_int__true_> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                            __v.as_pointer(),
                            LvalueRef::bind(temporary!(
                                __tmp_19 = Rc::new(RefCell::new({
                                    std_list_int__std_allocator_int__::end_22(LvalueRef::bind(
                                        this.clone(),
                                    ))
                                }))
                            )),
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                    { (*values.upgrade().deref()).begin() },
                    { (*values.upgrade().deref()).end() },
                )
            }
        };
    }
    pub fn constructor_7(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_list_int__std_allocator_int__>>,
    ) {
        let other = other.const_cast();
        field!(this, end_).write(Ptr::alloc(<std___cpp2rust_list_link>::default()));
        field!(this, size_).write(0_usize);
        {
            __cpp2rust_copied_27(
                field_ptr!(this, allocator_),
                LvalueRef::bind(field_ptr!(other, allocator_)),
            )
        };
        {
            std_list_int__std_allocator_int__::__reset(LvalueRef::bind(this.clone()))
        };
        {
            temporary!(__tmp_20: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_list_int__std_allocator_int__::insert_52_class_std___cpp2rust_list_iterator_int__true__0 ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_list_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_list_iterator_int__true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_20 = Rc::new(RefCell::new(  { std_list_int__std_allocator_int__::end_22 ( LvalueRef::bind(this.clone()) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ,   { std_list_int__std_allocator_int__::begin_20 ( LvalueRef::bind((other ).clone()) , ) }   ,   { std_list_int__std_allocator_int__::end_23 ( LvalueRef::bind((other ).clone()) , ) }   , )
            }
        };
    }
    pub fn constructor_9(this: Ptr<Self>, other: RvalueRef<std_list_int__std_allocator_int__>) {
        let other = other.as_pointer();
        field!(this, end_).write(field!(other, end_).cloned());
        field!(this, size_).write(field!(other, size_).read());
        field!(this, allocator_).write(Default::default());
        let __rhs = Ptr::alloc(<std___cpp2rust_list_link>::default());
        field!(other, end_).write(__rhs);
        {
            std_list_int__std_allocator_int__::__reset(LvalueRef::bind((other).clone()))
        };
    }
    pub fn begin_19(this: LvalueRef<Self>) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_pointer();
        return {
            let __v: Value<std___cpp2rust_list_iterator_int__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_int__false_::constructor_2(
                __v.as_pointer(),
                field!(field!(this, end_).cloned(), next).cloned(),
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
                field!(field!(this, end_).cloned(), next).cloned(),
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
                field!(this, end_).cloned(),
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
                field!(this, end_).cloned(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return field!(this, size_).read();
    }
    pub fn push_back_45(this: LvalueRef<Self>, value: RvalueRef<i32>) {
        let this = this.as_pointer();
        let value = value.as_pointer();
        {
            std_list_int__std_allocator_int__::__link(
                LvalueRef::bind(this.clone()),
                field!(this, end_).cloned(),
                ({
                    std_list_int__std_allocator_int__::__new_75_int(
                        LvalueRef::bind(this.clone()),
                        RvalueRef::bind((value).clone()),
                    )
                })
                .map_non_null(|__p| field_ptr!(__p, __base)),
            )
        };
    }
    pub fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        let mut link: Ptr<std___cpp2rust_list_link> =
            field!(field!(this, end_).cloned(), next).cloned();
        'loop_: while { (link).clone() } != { field!(this, end_).cloned() } {
            let mut next: Ptr<std___cpp2rust_list_link> = field!(link, next).cloned();
            {
                std_list_int__std_allocator_int__::__delete(
                    LvalueRef::bind(this.clone()),
                    (link).map_non_null(|__p| {
                        __p.derived_ptr::<std___cpp2rust_list_node_int_>(offset_of_field!(
                            std___cpp2rust_list_node_int_,
                            __base
                        ))
                    }),
                )
            };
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
        {
            __cpp2rust_swap_allocators_35(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                LvalueRef::bind(field_ptr!(other, allocator_)),
            )
        };
    }
    fn __delete(this: LvalueRef<Self>, mut node: Ptr<std___cpp2rust_list_node_int_>) {
        let this = this.as_pointer();
        {
            __cpp2rust_delete_25(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                (node).clone(),
            )
        };
    }
    fn __take(this: LvalueRef<Self>, other: LvalueRef<std_list_int__std_allocator_int__>) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if {
            __cpp2rust_same_allocator_29(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                LvalueRef::bind(field_ptr!(other, allocator_)),
            )
        } {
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
            let position: Value<std___cpp2rust_list_iterator_int__false_> =
                Rc::new(RefCell::new({
                    std_list_int__std_allocator_int__::begin_19(LvalueRef::bind((other).clone()))
                }));
            'loop_: while {
                temporary!(__tmp_21: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                !({
                    temporary!(
                        __tmp_21 = Rc::new(RefCell::new({
                            std_list_int__std_allocator_int__::end_22(LvalueRef::bind(
                                (other).clone(),
                            ))
                        }))
                    );
                    operator_eq_47(
                        LvalueRef::bind(position.as_pointer()),
                        LvalueRef::bind(__tmp_21.as_pointer()),
                    )
                })
            } {
                'for_body: {
                    {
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
                    };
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
        field!(field!(this, end_).cloned(), next).write(field!(this, end_).cloned());
        field!(field!(this, end_).cloned(), previous).write(field!(this, end_).cloned());
        field!(this, size_).write(0_usize);
    }
    fn __link(
        this: LvalueRef<Self>,
        mut next: Ptr<std___cpp2rust_list_link>,
        mut link: Ptr<std___cpp2rust_list_link>,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_pointer();
        field!(link, next).write((next).clone());
        field!(link, previous).write(field!(next, previous).cloned());
        field!(field!(next, previous).cloned(), next).write((link).clone());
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
    pub fn insert_52_const_int_ptr_0(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_int__true_,
        mut first: Ptr<i32>,
        mut last: Ptr<i32>,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_pointer();
        let mut before: Ptr<std___cpp2rust_list_link> = field!(position.__link_, previous).cloned();
        'loop_: while { (first).clone() } != { (last).clone() } {
            {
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
            };
            first.prefix_inc();
        }
        return {
            let __v: Value<std___cpp2rust_list_iterator_int__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_int__false_::constructor_2(
                __v.as_pointer(),
                field!(before, next).cloned(),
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
        let mut before: Ptr<std___cpp2rust_list_link> = field!(position.__link_, previous).cloned();
        'loop_: while !({
            operator_eq_39(
                LvalueRef::bind(first.as_pointer()),
                LvalueRef::bind(last.as_pointer()),
            )
        }) {
            {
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
            };
            std___cpp2rust_list_iterator_int__true_::operator_inc_6(LvalueRef::bind(
                first.as_pointer(),
            ));
        }
        return {
            let __v: Value<std___cpp2rust_list_iterator_int__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_int__false_::constructor_2(
                __v.as_pointer(),
                field!(before, next).cloned(),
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
        return {
            __cpp2rust_new_node_20(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                RvalueRef::bind((args).clone()),
            )
        };
    }
    fn __new_75_const_int_ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<i32>>,
    ) -> Ptr<std___cpp2rust_list_node_int_> {
        let this = this.as_pointer();
        let args = args.const_cast();
        return {
            __cpp2rust_new_node_21(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                LvalueRef::bind((args).clone()),
            )
        };
    }
}
impl Destructible for std_list_int__std_allocator_int__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_list_int__std_allocator_int__::clear(LvalueRef::bind(this.clone()))
        };
        field!(this, end_).cloned().delete();
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
    }
}
impl MoveAssignable for std_list_int__std_allocator_int__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_list_int__std_allocator_int__>,
    ) -> LvalueRef<std_list_int__std_allocator_int__> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if this != (other) {
            {
                std_list_int__std_allocator_int__::clear(LvalueRef::bind(this.clone()))
            };
            if {
                __cpp2rust_takes_memory_31(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            } {
                {
                    __cpp2rust_move_allocator_33(
                        LvalueRef::bind(field_ptr!(this, allocator_)),
                        LvalueRef::bind(field_ptr!(other, allocator_)),
                    )
                };
                swap(
                    (field_ptr!(this, end_)).bind_lvalue(),
                    (field_ptr!(other, end_)).bind_lvalue(),
                );
                swap(
                    ((field_ptr!(this, size_)).reinterpret_cast::<u64>()).bind_lvalue(),
                    ((field_ptr!(other, size_)).reinterpret_cast::<u64>()).bind_lvalue(),
                );
            } else {
                {
                    std_list_int__std_allocator_int__::__take(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            }
        }
        return LvalueRef::bind((this).clone());
    }
}
pub fn operator_eq_48(
    a: LvalueRef<Const<std_list_int__std_allocator_int__>>,
    b: LvalueRef<Const<std_list_int__std_allocator_int__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ { std_list_int__std_allocator_int__::size(LvalueRef::bind((a).clone())) } } == {
        { std_list_int__std_allocator_int__::size(LvalueRef::bind((b).clone())) }
    }) && ({
        __cpp2rust_equal_38(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
    });
}
pub fn operator_cmp_49(
    a: LvalueRef<Const<std_list_int__std_allocator_int__>>,
    b: LvalueRef<Const<std_list_int__std_allocator_int__>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return { __cpp2rust_compare_43(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) };
}
pub fn run_50(v: ParameterObject<CxxVector<CxxVector<i32>>>) {
    let v = v.as_pointer();
    object!(x, CxxVector<i32>, |x| CxxVector::construct(
        x.clone(),
        (({ (*v.upgrade().deref()).element(1_usize) }).bind_lvalue_const(),)
    ));
    {
        temporary!(__tmp_26: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_27: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_25: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_30: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_31: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            {
                let mut __tmp_23 = {
                    (match (
                        temporary!(__tmp_25, {
                            let __it = (temporary!(
                                __tmp_26 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            ))
                            .bind_parameter_object();
                            let __last = (temporary!(
                                __tmp_27 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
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
                                __tmp_25.as_pointer(),
                                (__it.as_pointer().bind_rvalue(),),
                            );
                        }),
                        ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                    ) {
                        (__tmp_24, __tmp_28) => {
                            let __r: Value<isize> = Rc::new(RefCell::new(0));
                            Subtraction::subtraction(
                                __r.as_pointer(),
                                ((__tmp_24).clone()).bind_lvalue_const(),
                                ((__tmp_28).clone()).bind_lvalue_const(),
                            );
                            __r.as_pointer().read()
                        }
                    }) as i64
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_23));
                libcc2rs::cout()
            },
            {
                ({
                    temporary!(__tmp_30 = Rc::new(RefCell::new((*v.upgrade().deref()).begin())));
                    temporary!(__tmp_31 = Rc::new(RefCell::new((*v.upgrade().deref()).end())));
                    count_51(
                        ParameterObject::bind(__tmp_30.as_pointer()),
                        ParameterObject::bind(__tmp_31.as_pointer()),
                        LvalueRef::bind(x.as_pointer()),
                    )
                }) as i64
            },
        ) {
            (__tmp_22, mut __tmp_29) => {
                __tmp_22.with_mut(|__v: &mut Stream| __v.put(__tmp_29));
            }
        }
    };
    {
        temporary!(__tmp_36: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_37: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_35: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_42: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_43: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_41: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            {
                let mut __tmp_33 = {
                    (match (
                        temporary!(__tmp_35, {
                            let __it = (temporary!(
                                __tmp_36 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            ))
                            .bind_parameter_object();
                            let __last = (temporary!(
                                __tmp_37 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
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
                                __tmp_35.as_pointer(),
                                (__best.as_pointer().bind_rvalue(),),
                            );
                        }),
                        ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                    ) {
                        (__tmp_34, __tmp_38) => {
                            let __r: Value<isize> = Rc::new(RefCell::new(0));
                            Subtraction::subtraction(
                                __r.as_pointer(),
                                ((__tmp_34).clone()).bind_lvalue_const(),
                                ((__tmp_38).clone()).bind_lvalue_const(),
                            );
                            __r.as_pointer().read()
                        }
                    }) as i64
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_33));
                libcc2rs::cout()
            },
            {
                (match (
                    temporary!(__tmp_41, {
                        temporary!(
                            __tmp_42 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                        );
                        temporary!(__tmp_43 = Rc::new(RefCell::new((*v.upgrade().deref()).end())));
                        min_element_52(
                            __tmp_41.as_pointer(),
                            ParameterObject::bind(__tmp_42.as_pointer()),
                            ParameterObject::bind(__tmp_43.as_pointer()),
                        )
                    }),
                    ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                ) {
                    (__tmp_40, __tmp_44) => {
                        let __r: Value<isize> = Rc::new(RefCell::new(0));
                        Subtraction::subtraction(
                            __r.as_pointer(),
                            ((__tmp_40).clone()).bind_lvalue_const(),
                            ((__tmp_44).clone()).bind_lvalue_const(),
                        );
                        __r.as_pointer().read()
                    }
                }) as i64
            },
        ) {
            (__tmp_32, mut __tmp_39) => {
                __tmp_32.with_mut(|__v: &mut Stream| __v.put(__tmp_39));
            }
        }
    };
    match (
        match (
            match (
                {
                    let mut __tmp_48 = {
                        is_lt(CxxVector::compare_three_way(
                            ({ (*v.upgrade().deref()).element(0_usize) }).bind_lvalue_const(),
                            ({ (*v.upgrade().deref()).element(1_usize) }).bind_lvalue_const(),
                        ))
                    };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_48));
                    libcc2rs::cout()
                },
                {
                    Cpp17EqualityComparable::is_equal(
                        ({ (*v.upgrade().deref()).element(0_usize) }).bind_lvalue_const(),
                        ({ (*v.upgrade().deref()).element(2_usize) }).bind_lvalue_const(),
                    )
                },
            ) {
                (__tmp_47, mut __tmp_49) => {
                    __tmp_47.with_mut(|__v: &mut Stream| __v.put(__tmp_49));
                    (__tmp_47).clone()
                }
            },
            {
                is_gteq(CxxVector::compare_three_way(
                    ({ (*v.upgrade().deref()).element(1_usize) }).bind_lvalue_const(),
                    ({ (*v.upgrade().deref()).element(2_usize) }).bind_lvalue_const(),
                ))
            },
        ) {
            (__tmp_46, mut __tmp_50) => {
                __tmp_46.with_mut(|__v: &mut Stream| __v.put(__tmp_50));
                (__tmp_46).clone()
            }
        },
        {
            Cpp17EqualityComparable::is_equal(
                ((libcc2rs::min(
                    ({ (*v.upgrade().deref()).element(0_usize) }).bind_lvalue_const(),
                    ({ (*v.upgrade().deref()).element(1_usize) }).bind_lvalue_const(),
                ))
                .const_cast())
                .bind_lvalue_const(),
                ({ (*v.upgrade().deref()).element(0_usize) }).bind_lvalue_const(),
            )
        },
    ) {
        (__tmp_45, mut __tmp_51) => {
            __tmp_45.with_mut(|__v: &mut Stream| __v.put(__tmp_51));
        }
    };
    {
        temporary!(__tmp_52: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_53: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first =
                (temporary!(__tmp_52 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))))
                    .bind_parameter_object();
            let __last =
                (temporary!(__tmp_53 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))))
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
        temporary!(__tmp_56: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_57: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_55: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_54: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_58: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::erase_range(
            ((v).clone()).bind_lvalue(),
            (temporary!(
                __tmp_54,
                Constructor::construct(
                    __tmp_54.as_pointer(),
                    ((temporary!(__tmp_55, {
                        let __it = (temporary!(
                            __tmp_56 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                        ))
                        .bind_parameter_object();
                        let __last = (temporary!(
                            __tmp_57 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                        ))
                        .bind_parameter_object();
                        if Cpp17EqualityComparable::is_equal(
                            __it.as_pointer().bind_lvalue_const(),
                            __last.as_pointer().bind_lvalue_const(),
                        ) {
                            Constructor::construct(
                                __tmp_55.as_pointer(),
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
                                    MoveAssignable::move_assign(
                                        Indirection::indirection(
                                            __write.as_pointer().bind_lvalue_const(),
                                        ),
                                        Indirection::indirection(
                                            __it.as_pointer().bind_lvalue_const(),
                                        )
                                        .as_pointer()
                                        .bind_rvalue(),
                                    );
                                }
                                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                            }
                            PrefixIncrement::prefix_increment(__write.as_pointer().bind_lvalue());
                            Constructor::construct(
                                __tmp_55.as_pointer(),
                                (__write.as_pointer().bind_rvalue(),),
                            );
                        }
                    }))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_58,
                Constructor::construct(
                    __tmp_58.as_pointer(),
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
        temporary!(__tmp_63: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_64: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                match (
                    {
                        let mut __tmp_61 = { ((*v.upgrade().deref()).size()) as u64 };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_61));
                        libcc2rs::cout()
                    },
                    {
                        {
                            temporary!(
                                __tmp_63 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            );
                            temporary!(
                                __tmp_64 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            );
                            binary_search_53(
                                ParameterObject::bind(__tmp_63.as_pointer()),
                                ParameterObject::bind(__tmp_64.as_pointer()),
                                LvalueRef::bind(x.as_pointer()),
                            )
                        }
                    },
                ) {
                    (__tmp_60, mut __tmp_62) => {
                        __tmp_60.with_mut(|__v: &mut Stream| __v.put(__tmp_62));
                        (__tmp_60).clone()
                    }
                },
                {
                    Cpp17EqualityComparable::is_equal(
                        ((libcc2rs::max(
                            ({ (*v.upgrade().deref()).element(0_usize) }).bind_lvalue_const(),
                            ({ (*v.upgrade().deref()).element(1_usize) }).bind_lvalue_const(),
                        ))
                        .const_cast())
                        .bind_lvalue_const(),
                        ({ (*v.upgrade().deref()).element(1_usize) }).bind_lvalue_const(),
                    )
                },
            ) {
                (__tmp_59, mut __tmp_65) => {
                    __tmp_59.with_mut(|__v: &mut Stream| __v.put(__tmp_65));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
}
pub fn run_54(v: ParameterObject<CxxVector<CxxVector<Vec<i8>>>>) {
    let v = v.as_pointer();
    object!(x, CxxVector<Vec<i8>>, |x| CxxVector::construct(
        x.clone(),
        (({ (*v.upgrade().deref()).element(1_usize) }).bind_lvalue_const(),)
    ));
    {
        temporary!(__tmp_70: Value<RandomAccessIterator<CxxVector<Vec<i8>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_71: Value<RandomAccessIterator<CxxVector<Vec<i8>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_69: Value<RandomAccessIterator<CxxVector<Vec<i8>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_74: Value<RandomAccessIterator<CxxVector<Vec<i8>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_75: Value<RandomAccessIterator<CxxVector<Vec<i8>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            {
                let mut __tmp_67 = {
                    (match (
                        temporary!(__tmp_69, {
                            let __it = (temporary!(
                                __tmp_70 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            ))
                            .bind_parameter_object();
                            let __last = (temporary!(
                                __tmp_71 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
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
                                __tmp_69.as_pointer(),
                                (__it.as_pointer().bind_rvalue(),),
                            );
                        }),
                        ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                    ) {
                        (__tmp_68, __tmp_72) => {
                            let __r: Value<isize> = Rc::new(RefCell::new(0));
                            Subtraction::subtraction(
                                __r.as_pointer(),
                                ((__tmp_68).clone()).bind_lvalue_const(),
                                ((__tmp_72).clone()).bind_lvalue_const(),
                            );
                            __r.as_pointer().read()
                        }
                    }) as i64
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_67));
                libcc2rs::cout()
            },
            {
                ({
                    temporary!(__tmp_74 = Rc::new(RefCell::new((*v.upgrade().deref()).begin())));
                    temporary!(__tmp_75 = Rc::new(RefCell::new((*v.upgrade().deref()).end())));
                    count_55(
                        ParameterObject::bind(__tmp_74.as_pointer()),
                        ParameterObject::bind(__tmp_75.as_pointer()),
                        LvalueRef::bind(x.as_pointer()),
                    )
                }) as i64
            },
        ) {
            (__tmp_66, mut __tmp_73) => {
                __tmp_66.with_mut(|__v: &mut Stream| __v.put(__tmp_73));
            }
        }
    };
    {
        temporary!(__tmp_80: Value<RandomAccessIterator<CxxVector<Vec<i8>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_81: Value<RandomAccessIterator<CxxVector<Vec<i8>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_79: Value<RandomAccessIterator<CxxVector<Vec<i8>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_86: Value<RandomAccessIterator<CxxVector<Vec<i8>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_87: Value<RandomAccessIterator<CxxVector<Vec<i8>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_85: Value<RandomAccessIterator<CxxVector<Vec<i8>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            {
                let mut __tmp_77 = {
                    (match (
                        temporary!(__tmp_79, {
                            let __it = (temporary!(
                                __tmp_80 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            ))
                            .bind_parameter_object();
                            let __last = (temporary!(
                                __tmp_81 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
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
                                __tmp_79.as_pointer(),
                                (__best.as_pointer().bind_rvalue(),),
                            );
                        }),
                        ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                    ) {
                        (__tmp_78, __tmp_82) => {
                            let __r: Value<isize> = Rc::new(RefCell::new(0));
                            Subtraction::subtraction(
                                __r.as_pointer(),
                                ((__tmp_78).clone()).bind_lvalue_const(),
                                ((__tmp_82).clone()).bind_lvalue_const(),
                            );
                            __r.as_pointer().read()
                        }
                    }) as i64
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_77));
                libcc2rs::cout()
            },
            {
                (match (
                    temporary!(__tmp_85, {
                        temporary!(
                            __tmp_86 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                        );
                        temporary!(__tmp_87 = Rc::new(RefCell::new((*v.upgrade().deref()).end())));
                        min_element_56(
                            __tmp_85.as_pointer(),
                            ParameterObject::bind(__tmp_86.as_pointer()),
                            ParameterObject::bind(__tmp_87.as_pointer()),
                        )
                    }),
                    ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                ) {
                    (__tmp_84, __tmp_88) => {
                        let __r: Value<isize> = Rc::new(RefCell::new(0));
                        Subtraction::subtraction(
                            __r.as_pointer(),
                            ((__tmp_84).clone()).bind_lvalue_const(),
                            ((__tmp_88).clone()).bind_lvalue_const(),
                        );
                        __r.as_pointer().read()
                    }
                }) as i64
            },
        ) {
            (__tmp_76, mut __tmp_83) => {
                __tmp_76.with_mut(|__v: &mut Stream| __v.put(__tmp_83));
            }
        }
    };
    match (
        match (
            match (
                {
                    let mut __tmp_92 = {
                        is_lt(CxxVector::compare_three_way(
                            ({ (*v.upgrade().deref()).element(0_usize) }).bind_lvalue_const(),
                            ({ (*v.upgrade().deref()).element(1_usize) }).bind_lvalue_const(),
                        ))
                    };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_92));
                    libcc2rs::cout()
                },
                {
                    Cpp17EqualityComparable::is_equal(
                        ({ (*v.upgrade().deref()).element(0_usize) }).bind_lvalue_const(),
                        ({ (*v.upgrade().deref()).element(2_usize) }).bind_lvalue_const(),
                    )
                },
            ) {
                (__tmp_91, mut __tmp_93) => {
                    __tmp_91.with_mut(|__v: &mut Stream| __v.put(__tmp_93));
                    (__tmp_91).clone()
                }
            },
            {
                is_gteq(CxxVector::compare_three_way(
                    ({ (*v.upgrade().deref()).element(1_usize) }).bind_lvalue_const(),
                    ({ (*v.upgrade().deref()).element(2_usize) }).bind_lvalue_const(),
                ))
            },
        ) {
            (__tmp_90, mut __tmp_94) => {
                __tmp_90.with_mut(|__v: &mut Stream| __v.put(__tmp_94));
                (__tmp_90).clone()
            }
        },
        {
            Cpp17EqualityComparable::is_equal(
                ((libcc2rs::min(
                    ({ (*v.upgrade().deref()).element(0_usize) }).bind_lvalue_const(),
                    ({ (*v.upgrade().deref()).element(1_usize) }).bind_lvalue_const(),
                ))
                .const_cast())
                .bind_lvalue_const(),
                ({ (*v.upgrade().deref()).element(0_usize) }).bind_lvalue_const(),
            )
        },
    ) {
        (__tmp_89, mut __tmp_95) => {
            __tmp_89.with_mut(|__v: &mut Stream| __v.put(__tmp_95));
        }
    };
    {
        temporary!(__tmp_96: Value<RandomAccessIterator<CxxVector<Vec<i8>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_97: Value<RandomAccessIterator<CxxVector<Vec<i8>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first =
                (temporary!(__tmp_96 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))))
                    .bind_parameter_object();
            let __last =
                (temporary!(__tmp_97 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))))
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
        temporary!(__tmp_100: Value<RandomAccessIterator<CxxVector<Vec<i8>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_101: Value<RandomAccessIterator<CxxVector<Vec<i8>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_99: Value<RandomAccessIterator<CxxVector<Vec<i8>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_98: Value<RandomAccessIterator<CxxVector<Vec<i8>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_102: Value<RandomAccessIterator<CxxVector<Vec<i8>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::erase_range(
            ((v).clone()).bind_lvalue(),
            (temporary!(
                __tmp_98,
                Constructor::construct(
                    __tmp_98.as_pointer(),
                    ((temporary!(__tmp_99, {
                        let __it = (temporary!(
                            __tmp_100 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                        ))
                        .bind_parameter_object();
                        let __last = (temporary!(
                            __tmp_101 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                        ))
                        .bind_parameter_object();
                        if Cpp17EqualityComparable::is_equal(
                            __it.as_pointer().bind_lvalue_const(),
                            __last.as_pointer().bind_lvalue_const(),
                        ) {
                            Constructor::construct(
                                __tmp_99.as_pointer(),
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
                                    MoveAssignable::move_assign(
                                        Indirection::indirection(
                                            __write.as_pointer().bind_lvalue_const(),
                                        ),
                                        Indirection::indirection(
                                            __it.as_pointer().bind_lvalue_const(),
                                        )
                                        .as_pointer()
                                        .bind_rvalue(),
                                    );
                                }
                                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                            }
                            PrefixIncrement::prefix_increment(__write.as_pointer().bind_lvalue());
                            Constructor::construct(
                                __tmp_99.as_pointer(),
                                (__write.as_pointer().bind_rvalue(),),
                            );
                        }
                    }))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_102,
                Constructor::construct(
                    __tmp_102.as_pointer(),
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
        temporary!(__tmp_107: Value<RandomAccessIterator<CxxVector<Vec<i8>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_108: Value<RandomAccessIterator<CxxVector<Vec<i8>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                match (
                    {
                        let mut __tmp_105 = { ((*v.upgrade().deref()).size()) as u64 };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_105));
                        libcc2rs::cout()
                    },
                    {
                        {
                            temporary!(
                                __tmp_107 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            );
                            temporary!(
                                __tmp_108 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            );
                            binary_search_57(
                                ParameterObject::bind(__tmp_107.as_pointer()),
                                ParameterObject::bind(__tmp_108.as_pointer()),
                                LvalueRef::bind(x.as_pointer()),
                            )
                        }
                    },
                ) {
                    (__tmp_104, mut __tmp_106) => {
                        __tmp_104.with_mut(|__v: &mut Stream| __v.put(__tmp_106));
                        (__tmp_104).clone()
                    }
                },
                {
                    Cpp17EqualityComparable::is_equal(
                        ((libcc2rs::max(
                            ({ (*v.upgrade().deref()).element(0_usize) }).bind_lvalue_const(),
                            ({ (*v.upgrade().deref()).element(1_usize) }).bind_lvalue_const(),
                        ))
                        .const_cast())
                        .bind_lvalue_const(),
                        ({ (*v.upgrade().deref()).element(1_usize) }).bind_lvalue_const(),
                    )
                },
            ) {
                (__tmp_103, mut __tmp_109) => {
                    __tmp_103.with_mut(|__v: &mut Stream| __v.put(__tmp_109));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
}
pub fn run_58(v: ParameterObject<CxxVector<(Value<Vec<i8>>, Value<i32>)>>) {
    let v = v.as_pointer();
    object!(x, (Value<Vec<i8>>, Value<i32>), |x| Constructor::construct(
        x.clone(),
        (({ (*v.upgrade().deref()).element(1_usize) }).bind_lvalue_const(),)
    ));
    {
        temporary!(__tmp_114: Value<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_115: Value<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_113: Value<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_118: Value<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_119: Value<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            {
                let mut __tmp_111 = {
                    (match (
                        temporary!(__tmp_113, {
                            let __it = (temporary!(
                                __tmp_114 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            ))
                            .bind_parameter_object();
                            let __last = (temporary!(
                                __tmp_115 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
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
                                __tmp_113.as_pointer(),
                                (__it.as_pointer().bind_rvalue(),),
                            );
                        }),
                        ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                    ) {
                        (__tmp_112, __tmp_116) => {
                            let __r: Value<isize> = Rc::new(RefCell::new(0));
                            Subtraction::subtraction(
                                __r.as_pointer(),
                                ((__tmp_112).clone()).bind_lvalue_const(),
                                ((__tmp_116).clone()).bind_lvalue_const(),
                            );
                            __r.as_pointer().read()
                        }
                    }) as i64
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_111));
                libcc2rs::cout()
            },
            {
                ({
                    temporary!(__tmp_118 = Rc::new(RefCell::new((*v.upgrade().deref()).begin())));
                    temporary!(__tmp_119 = Rc::new(RefCell::new((*v.upgrade().deref()).end())));
                    count_59(
                        ParameterObject::bind(__tmp_118.as_pointer()),
                        ParameterObject::bind(__tmp_119.as_pointer()),
                        LvalueRef::bind(x.as_pointer()),
                    )
                }) as i64
            },
        ) {
            (__tmp_110, mut __tmp_117) => {
                __tmp_110.with_mut(|__v: &mut Stream| __v.put(__tmp_117));
            }
        }
    };
    {
        temporary!(__tmp_124: Value<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_125: Value<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_123: Value<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_130: Value<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_131: Value<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_129: Value<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            {
                let mut __tmp_121 = {
                    (match (
                        temporary!(__tmp_123, {
                            let __it = (temporary!(
                                __tmp_124 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            ))
                            .bind_parameter_object();
                            let __last = (temporary!(
                                __tmp_125 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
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
                                __tmp_123.as_pointer(),
                                (__best.as_pointer().bind_rvalue(),),
                            );
                        }),
                        ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                    ) {
                        (__tmp_122, __tmp_126) => {
                            let __r: Value<isize> = Rc::new(RefCell::new(0));
                            Subtraction::subtraction(
                                __r.as_pointer(),
                                ((__tmp_122).clone()).bind_lvalue_const(),
                                ((__tmp_126).clone()).bind_lvalue_const(),
                            );
                            __r.as_pointer().read()
                        }
                    }) as i64
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_121));
                libcc2rs::cout()
            },
            {
                (match (
                    temporary!(__tmp_129, {
                        temporary!(
                            __tmp_130 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                        );
                        temporary!(__tmp_131 = Rc::new(RefCell::new((*v.upgrade().deref()).end())));
                        min_element_60(
                            __tmp_129.as_pointer(),
                            ParameterObject::bind(__tmp_130.as_pointer()),
                            ParameterObject::bind(__tmp_131.as_pointer()),
                        )
                    }),
                    ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                ) {
                    (__tmp_128, __tmp_132) => {
                        let __r: Value<isize> = Rc::new(RefCell::new(0));
                        Subtraction::subtraction(
                            __r.as_pointer(),
                            ((__tmp_128).clone()).bind_lvalue_const(),
                            ((__tmp_132).clone()).bind_lvalue_const(),
                        );
                        __r.as_pointer().read()
                    }
                }) as i64
            },
        ) {
            (__tmp_120, mut __tmp_127) => {
                __tmp_120.with_mut(|__v: &mut Stream| __v.put(__tmp_127));
            }
        }
    };
    match (
        match (
            match (
                {
                    let mut __tmp_136 = {
                        LessThanComparable::is_less(
                            ({ (*v.upgrade().deref()).element(0_usize) }).bind_lvalue_const(),
                            ({ (*v.upgrade().deref()).element(1_usize) }).bind_lvalue_const(),
                        )
                    };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_136));
                    libcc2rs::cout()
                },
                {
                    Cpp17EqualityComparable::is_equal(
                        ({ (*v.upgrade().deref()).element(0_usize) }).bind_lvalue_const(),
                        ({ (*v.upgrade().deref()).element(2_usize) }).bind_lvalue_const(),
                    )
                },
            ) {
                (__tmp_135, mut __tmp_137) => {
                    __tmp_135.with_mut(|__v: &mut Stream| __v.put(__tmp_137));
                    (__tmp_135).clone()
                }
            },
            {
                !LessThanComparable::is_less(
                    ({ (*v.upgrade().deref()).element(1_usize) }).bind_lvalue_const(),
                    ({ (*v.upgrade().deref()).element(2_usize) }).bind_lvalue_const(),
                )
            },
        ) {
            (__tmp_134, mut __tmp_138) => {
                __tmp_134.with_mut(|__v: &mut Stream| __v.put(__tmp_138));
                (__tmp_134).clone()
            }
        },
        {
            Cpp17EqualityComparable::is_equal(
                ((libcc2rs::min(
                    ({ (*v.upgrade().deref()).element(0_usize) }).bind_lvalue_const(),
                    ({ (*v.upgrade().deref()).element(1_usize) }).bind_lvalue_const(),
                ))
                .const_cast())
                .bind_lvalue_const(),
                ({ (*v.upgrade().deref()).element(0_usize) }).bind_lvalue_const(),
            )
        },
    ) {
        (__tmp_133, mut __tmp_139) => {
            __tmp_133.with_mut(|__v: &mut Stream| __v.put(__tmp_139));
        }
    };
    {
        temporary!(__tmp_140: Value<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_141: Value<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first =
                (temporary!(__tmp_140 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))))
                    .bind_parameter_object();
            let __last =
                (temporary!(__tmp_141 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))))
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
        temporary!(__tmp_144: Value<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_145: Value<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_143: Value<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_142: Value<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_146: Value<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::erase_range(
            ((v).clone()).bind_lvalue(),
            (temporary!(
                __tmp_142,
                Constructor::construct(
                    __tmp_142.as_pointer(),
                    ((temporary!(__tmp_143, {
                        let __it = (temporary!(
                            __tmp_144 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                        ))
                        .bind_parameter_object();
                        let __last = (temporary!(
                            __tmp_145 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                        ))
                        .bind_parameter_object();
                        if Cpp17EqualityComparable::is_equal(
                            __it.as_pointer().bind_lvalue_const(),
                            __last.as_pointer().bind_lvalue_const(),
                        ) {
                            Constructor::construct(
                                __tmp_143.as_pointer(),
                                (__last.as_pointer().bind_rvalue(),),
                            );
                        } else {
                            object!(
                                __write,
                                RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)>,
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
                                    MoveAssignable::move_assign(
                                        Indirection::indirection(
                                            __write.as_pointer().bind_lvalue_const(),
                                        ),
                                        Indirection::indirection(
                                            __it.as_pointer().bind_lvalue_const(),
                                        )
                                        .as_pointer()
                                        .bind_rvalue(),
                                    );
                                }
                                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                            }
                            PrefixIncrement::prefix_increment(__write.as_pointer().bind_lvalue());
                            Constructor::construct(
                                __tmp_143.as_pointer(),
                                (__write.as_pointer().bind_rvalue(),),
                            );
                        }
                    }))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_146,
                Constructor::construct(
                    __tmp_146.as_pointer(),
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
        temporary!(__tmp_151: Value<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_152: Value<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                match (
                    {
                        let mut __tmp_149 = { ((*v.upgrade().deref()).size()) as u64 };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_149));
                        libcc2rs::cout()
                    },
                    {
                        {
                            temporary!(
                                __tmp_151 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            );
                            temporary!(
                                __tmp_152 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            );
                            binary_search_61(
                                ParameterObject::bind(__tmp_151.as_pointer()),
                                ParameterObject::bind(__tmp_152.as_pointer()),
                                LvalueRef::bind(x.as_pointer()),
                            )
                        }
                    },
                ) {
                    (__tmp_148, mut __tmp_150) => {
                        __tmp_148.with_mut(|__v: &mut Stream| __v.put(__tmp_150));
                        (__tmp_148).clone()
                    }
                },
                {
                    Cpp17EqualityComparable::is_equal(
                        ((libcc2rs::max(
                            ({ (*v.upgrade().deref()).element(0_usize) }).bind_lvalue_const(),
                            ({ (*v.upgrade().deref()).element(1_usize) }).bind_lvalue_const(),
                        ))
                        .const_cast())
                        .bind_lvalue_const(),
                        ({ (*v.upgrade().deref()).element(1_usize) }).bind_lvalue_const(),
                    )
                },
            ) {
                (__tmp_147, mut __tmp_153) => {
                    __tmp_147.with_mut(|__v: &mut Stream| __v.put(__tmp_153));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
}
pub fn run_62(v: ParameterObject<CxxVector<(Value<i32>, Value<Vec<i8>>)>>) {
    let v = v.as_pointer();
    object!(x, (Value<i32>, Value<Vec<i8>>), |x| Constructor::construct(
        x.clone(),
        (({ (*v.upgrade().deref()).element(1_usize) }).bind_lvalue_const(),)
    ));
    {
        temporary!(__tmp_158: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_159: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_157: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_162: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_163: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            {
                let mut __tmp_155 = {
                    (match (
                        temporary!(__tmp_157, {
                            let __it = (temporary!(
                                __tmp_158 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            ))
                            .bind_parameter_object();
                            let __last = (temporary!(
                                __tmp_159 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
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
                                __tmp_157.as_pointer(),
                                (__it.as_pointer().bind_rvalue(),),
                            );
                        }),
                        ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                    ) {
                        (__tmp_156, __tmp_160) => {
                            let __r: Value<isize> = Rc::new(RefCell::new(0));
                            Subtraction::subtraction(
                                __r.as_pointer(),
                                ((__tmp_156).clone()).bind_lvalue_const(),
                                ((__tmp_160).clone()).bind_lvalue_const(),
                            );
                            __r.as_pointer().read()
                        }
                    }) as i64
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_155));
                libcc2rs::cout()
            },
            {
                ({
                    temporary!(__tmp_162 = Rc::new(RefCell::new((*v.upgrade().deref()).begin())));
                    temporary!(__tmp_163 = Rc::new(RefCell::new((*v.upgrade().deref()).end())));
                    count_63(
                        ParameterObject::bind(__tmp_162.as_pointer()),
                        ParameterObject::bind(__tmp_163.as_pointer()),
                        LvalueRef::bind(x.as_pointer()),
                    )
                }) as i64
            },
        ) {
            (__tmp_154, mut __tmp_161) => {
                __tmp_154.with_mut(|__v: &mut Stream| __v.put(__tmp_161));
            }
        }
    };
    {
        temporary!(__tmp_168: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_169: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_167: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_174: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_175: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_173: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            {
                let mut __tmp_165 = {
                    (match (
                        temporary!(__tmp_167, {
                            let __it = (temporary!(
                                __tmp_168 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            ))
                            .bind_parameter_object();
                            let __last = (temporary!(
                                __tmp_169 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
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
                                __tmp_167.as_pointer(),
                                (__best.as_pointer().bind_rvalue(),),
                            );
                        }),
                        ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                    ) {
                        (__tmp_166, __tmp_170) => {
                            let __r: Value<isize> = Rc::new(RefCell::new(0));
                            Subtraction::subtraction(
                                __r.as_pointer(),
                                ((__tmp_166).clone()).bind_lvalue_const(),
                                ((__tmp_170).clone()).bind_lvalue_const(),
                            );
                            __r.as_pointer().read()
                        }
                    }) as i64
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_165));
                libcc2rs::cout()
            },
            {
                (match (
                    temporary!(__tmp_173, {
                        temporary!(
                            __tmp_174 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                        );
                        temporary!(__tmp_175 = Rc::new(RefCell::new((*v.upgrade().deref()).end())));
                        min_element_64(
                            __tmp_173.as_pointer(),
                            ParameterObject::bind(__tmp_174.as_pointer()),
                            ParameterObject::bind(__tmp_175.as_pointer()),
                        )
                    }),
                    ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                ) {
                    (__tmp_172, __tmp_176) => {
                        let __r: Value<isize> = Rc::new(RefCell::new(0));
                        Subtraction::subtraction(
                            __r.as_pointer(),
                            ((__tmp_172).clone()).bind_lvalue_const(),
                            ((__tmp_176).clone()).bind_lvalue_const(),
                        );
                        __r.as_pointer().read()
                    }
                }) as i64
            },
        ) {
            (__tmp_164, mut __tmp_171) => {
                __tmp_164.with_mut(|__v: &mut Stream| __v.put(__tmp_171));
            }
        }
    };
    match (
        match (
            match (
                {
                    let mut __tmp_180 = {
                        LessThanComparable::is_less(
                            ({ (*v.upgrade().deref()).element(0_usize) }).bind_lvalue_const(),
                            ({ (*v.upgrade().deref()).element(1_usize) }).bind_lvalue_const(),
                        )
                    };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_180));
                    libcc2rs::cout()
                },
                {
                    Cpp17EqualityComparable::is_equal(
                        ({ (*v.upgrade().deref()).element(0_usize) }).bind_lvalue_const(),
                        ({ (*v.upgrade().deref()).element(2_usize) }).bind_lvalue_const(),
                    )
                },
            ) {
                (__tmp_179, mut __tmp_181) => {
                    __tmp_179.with_mut(|__v: &mut Stream| __v.put(__tmp_181));
                    (__tmp_179).clone()
                }
            },
            {
                !LessThanComparable::is_less(
                    ({ (*v.upgrade().deref()).element(1_usize) }).bind_lvalue_const(),
                    ({ (*v.upgrade().deref()).element(2_usize) }).bind_lvalue_const(),
                )
            },
        ) {
            (__tmp_178, mut __tmp_182) => {
                __tmp_178.with_mut(|__v: &mut Stream| __v.put(__tmp_182));
                (__tmp_178).clone()
            }
        },
        {
            Cpp17EqualityComparable::is_equal(
                ((libcc2rs::min(
                    ({ (*v.upgrade().deref()).element(0_usize) }).bind_lvalue_const(),
                    ({ (*v.upgrade().deref()).element(1_usize) }).bind_lvalue_const(),
                ))
                .const_cast())
                .bind_lvalue_const(),
                ({ (*v.upgrade().deref()).element(0_usize) }).bind_lvalue_const(),
            )
        },
    ) {
        (__tmp_177, mut __tmp_183) => {
            __tmp_177.with_mut(|__v: &mut Stream| __v.put(__tmp_183));
        }
    };
    {
        temporary!(__tmp_184: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_185: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first =
                (temporary!(__tmp_184 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))))
                    .bind_parameter_object();
            let __last =
                (temporary!(__tmp_185 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))))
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
        temporary!(__tmp_188: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_189: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_187: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_186: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_190: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::erase_range(
            ((v).clone()).bind_lvalue(),
            (temporary!(
                __tmp_186,
                Constructor::construct(
                    __tmp_186.as_pointer(),
                    ((temporary!(__tmp_187, {
                        let __it = (temporary!(
                            __tmp_188 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                        ))
                        .bind_parameter_object();
                        let __last = (temporary!(
                            __tmp_189 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                        ))
                        .bind_parameter_object();
                        if Cpp17EqualityComparable::is_equal(
                            __it.as_pointer().bind_lvalue_const(),
                            __last.as_pointer().bind_lvalue_const(),
                        ) {
                            Constructor::construct(
                                __tmp_187.as_pointer(),
                                (__last.as_pointer().bind_rvalue(),),
                            );
                        } else {
                            object!(
                                __write,
                                RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)>,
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
                                    MoveAssignable::move_assign(
                                        Indirection::indirection(
                                            __write.as_pointer().bind_lvalue_const(),
                                        ),
                                        Indirection::indirection(
                                            __it.as_pointer().bind_lvalue_const(),
                                        )
                                        .as_pointer()
                                        .bind_rvalue(),
                                    );
                                }
                                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                            }
                            PrefixIncrement::prefix_increment(__write.as_pointer().bind_lvalue());
                            Constructor::construct(
                                __tmp_187.as_pointer(),
                                (__write.as_pointer().bind_rvalue(),),
                            );
                        }
                    }))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_190,
                Constructor::construct(
                    __tmp_190.as_pointer(),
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
        temporary!(__tmp_195: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_196: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                match (
                    {
                        let mut __tmp_193 = { ((*v.upgrade().deref()).size()) as u64 };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_193));
                        libcc2rs::cout()
                    },
                    {
                        {
                            temporary!(
                                __tmp_195 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            );
                            temporary!(
                                __tmp_196 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            );
                            binary_search_65(
                                ParameterObject::bind(__tmp_195.as_pointer()),
                                ParameterObject::bind(__tmp_196.as_pointer()),
                                LvalueRef::bind(x.as_pointer()),
                            )
                        }
                    },
                ) {
                    (__tmp_192, mut __tmp_194) => {
                        __tmp_192.with_mut(|__v: &mut Stream| __v.put(__tmp_194));
                        (__tmp_192).clone()
                    }
                },
                {
                    Cpp17EqualityComparable::is_equal(
                        ((libcc2rs::max(
                            ({ (*v.upgrade().deref()).element(0_usize) }).bind_lvalue_const(),
                            ({ (*v.upgrade().deref()).element(1_usize) }).bind_lvalue_const(),
                        ))
                        .const_cast())
                        .bind_lvalue_const(),
                        ({ (*v.upgrade().deref()).element(1_usize) }).bind_lvalue_const(),
                    )
                },
            ) {
                (__tmp_191, mut __tmp_197) => {
                    __tmp_191.with_mut(|__v: &mut Stream| __v.put(__tmp_197));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
}
pub fn run_66(v: ParameterObject<CxxVector<Box<[Vec<i8>]>>>) {
    let v = v.as_pointer();
    object!(
        x,
        Box<[Vec<i8>]>,
        |x| match ({ (*v.upgrade().deref()).element(1_usize) },) {
            (__tmp_198,) => {
                {
                    (x.clone()).write((0..2).map(|_| ZeroInitialization::zero_init()).collect());
                    let __p: Ptr<Vec<i8>> = (x.clone()).decay();
                    for __i in 0..2 {
                        Constructor::construct(
                            __p.offset(__i),
                            ((__tmp_198.decay()).offset(__i).bind_lvalue_const(),),
                        );
                    }
                }
            }
        }
    );
    {
        temporary!(__tmp_203: Value<RandomAccessIterator<Box<[Vec<i8>]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_204: Value<RandomAccessIterator<Box<[Vec<i8>]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_202: Value<RandomAccessIterator<Box<[Vec<i8>]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_207: Value<RandomAccessIterator<Box<[Vec<i8>]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_208: Value<RandomAccessIterator<Box<[Vec<i8>]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            {
                let mut __tmp_200 = {
                    (match (
                        temporary!(__tmp_202, {
                            let __it = (temporary!(
                                __tmp_203 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            ))
                            .bind_parameter_object();
                            let __last = (temporary!(
                                __tmp_204 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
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
                                __tmp_202.as_pointer(),
                                (__it.as_pointer().bind_rvalue(),),
                            );
                        }),
                        ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                    ) {
                        (__tmp_201, __tmp_205) => {
                            let __r: Value<isize> = Rc::new(RefCell::new(0));
                            Subtraction::subtraction(
                                __r.as_pointer(),
                                ((__tmp_201).clone()).bind_lvalue_const(),
                                ((__tmp_205).clone()).bind_lvalue_const(),
                            );
                            __r.as_pointer().read()
                        }
                    }) as i64
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_200));
                libcc2rs::cout()
            },
            {
                ({
                    temporary!(__tmp_207 = Rc::new(RefCell::new((*v.upgrade().deref()).begin())));
                    temporary!(__tmp_208 = Rc::new(RefCell::new((*v.upgrade().deref()).end())));
                    count_67(
                        ParameterObject::bind(__tmp_207.as_pointer()),
                        ParameterObject::bind(__tmp_208.as_pointer()),
                        LvalueRef::bind(x.as_pointer()),
                    )
                }) as i64
            },
        ) {
            (__tmp_199, mut __tmp_206) => {
                __tmp_199.with_mut(|__v: &mut Stream| __v.put(__tmp_206));
            }
        }
    };
    {
        temporary!(__tmp_213: Value<RandomAccessIterator<Box<[Vec<i8>]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_214: Value<RandomAccessIterator<Box<[Vec<i8>]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_212: Value<RandomAccessIterator<Box<[Vec<i8>]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_219: Value<RandomAccessIterator<Box<[Vec<i8>]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_220: Value<RandomAccessIterator<Box<[Vec<i8>]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_218: Value<RandomAccessIterator<Box<[Vec<i8>]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            {
                let mut __tmp_210 = {
                    (match (
                        temporary!(__tmp_212, {
                            let __it = (temporary!(
                                __tmp_213 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            ))
                            .bind_parameter_object();
                            let __last = (temporary!(
                                __tmp_214 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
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
                                __tmp_212.as_pointer(),
                                (__best.as_pointer().bind_rvalue(),),
                            );
                        }),
                        ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                    ) {
                        (__tmp_211, __tmp_215) => {
                            let __r: Value<isize> = Rc::new(RefCell::new(0));
                            Subtraction::subtraction(
                                __r.as_pointer(),
                                ((__tmp_211).clone()).bind_lvalue_const(),
                                ((__tmp_215).clone()).bind_lvalue_const(),
                            );
                            __r.as_pointer().read()
                        }
                    }) as i64
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_210));
                libcc2rs::cout()
            },
            {
                (match (
                    temporary!(__tmp_218, {
                        temporary!(
                            __tmp_219 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                        );
                        temporary!(__tmp_220 = Rc::new(RefCell::new((*v.upgrade().deref()).end())));
                        min_element_68(
                            __tmp_218.as_pointer(),
                            ParameterObject::bind(__tmp_219.as_pointer()),
                            ParameterObject::bind(__tmp_220.as_pointer()),
                        )
                    }),
                    ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                ) {
                    (__tmp_217, __tmp_221) => {
                        let __r: Value<isize> = Rc::new(RefCell::new(0));
                        Subtraction::subtraction(
                            __r.as_pointer(),
                            ((__tmp_217).clone()).bind_lvalue_const(),
                            ((__tmp_221).clone()).bind_lvalue_const(),
                        );
                        __r.as_pointer().read()
                    }
                }) as i64
            },
        ) {
            (__tmp_209, mut __tmp_216) => {
                __tmp_209.with_mut(|__v: &mut Stream| __v.put(__tmp_216));
            }
        }
    };
    match (
        match (
            match (
                {
                    let mut __tmp_225 = {
                        is_lt(array_three_way(
                            ({ (*v.upgrade().deref()).element(0_usize) }).bind_lvalue_const(),
                            ({ (*v.upgrade().deref()).element(1_usize) }).bind_lvalue_const(),
                        ))
                    };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_225));
                    libcc2rs::cout()
                },
                {
                    Cpp17EqualityComparable::is_equal(
                        ({ (*v.upgrade().deref()).element(0_usize) }).bind_lvalue_const(),
                        ({ (*v.upgrade().deref()).element(2_usize) }).bind_lvalue_const(),
                    )
                },
            ) {
                (__tmp_224, mut __tmp_226) => {
                    __tmp_224.with_mut(|__v: &mut Stream| __v.put(__tmp_226));
                    (__tmp_224).clone()
                }
            },
            {
                is_gteq(array_three_way(
                    ({ (*v.upgrade().deref()).element(1_usize) }).bind_lvalue_const(),
                    ({ (*v.upgrade().deref()).element(2_usize) }).bind_lvalue_const(),
                ))
            },
        ) {
            (__tmp_223, mut __tmp_227) => {
                __tmp_223.with_mut(|__v: &mut Stream| __v.put(__tmp_227));
                (__tmp_223).clone()
            }
        },
        {
            Cpp17EqualityComparable::is_equal(
                ((libcc2rs::min(
                    ({ (*v.upgrade().deref()).element(0_usize) }).bind_lvalue_const(),
                    ({ (*v.upgrade().deref()).element(1_usize) }).bind_lvalue_const(),
                ))
                .const_cast())
                .bind_lvalue_const(),
                ({ (*v.upgrade().deref()).element(0_usize) }).bind_lvalue_const(),
            )
        },
    ) {
        (__tmp_222, mut __tmp_228) => {
            __tmp_222.with_mut(|__v: &mut Stream| __v.put(__tmp_228));
        }
    };
    {
        temporary!(__tmp_229: Value<RandomAccessIterator<Box<[Vec<i8>]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_230: Value<RandomAccessIterator<Box<[Vec<i8>]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first =
                (temporary!(__tmp_229 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))))
                    .bind_parameter_object();
            let __last =
                (temporary!(__tmp_230 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))))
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
        temporary!(__tmp_233: Value<RandomAccessIterator<Box<[Vec<i8>]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_234: Value<RandomAccessIterator<Box<[Vec<i8>]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_232: Value<RandomAccessIterator<Box<[Vec<i8>]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_231: Value<RandomAccessIterator<Box<[Vec<i8>]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_235: Value<RandomAccessIterator<Box<[Vec<i8>]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::erase_range(
            ((v).clone()).bind_lvalue(),
            (temporary!(
                __tmp_231,
                Constructor::construct(
                    __tmp_231.as_pointer(),
                    ((temporary!(__tmp_232, {
                        let __it = (temporary!(
                            __tmp_233 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                        ))
                        .bind_parameter_object();
                        let __last = (temporary!(
                            __tmp_234 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                        ))
                        .bind_parameter_object();
                        if Cpp17EqualityComparable::is_equal(
                            __it.as_pointer().bind_lvalue_const(),
                            __last.as_pointer().bind_lvalue_const(),
                        ) {
                            Constructor::construct(
                                __tmp_232.as_pointer(),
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
                                    MoveAssignable::move_assign(
                                        Indirection::indirection(
                                            __write.as_pointer().bind_lvalue_const(),
                                        ),
                                        Indirection::indirection(
                                            __it.as_pointer().bind_lvalue_const(),
                                        )
                                        .as_pointer()
                                        .bind_rvalue(),
                                    );
                                }
                                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                            }
                            PrefixIncrement::prefix_increment(__write.as_pointer().bind_lvalue());
                            Constructor::construct(
                                __tmp_232.as_pointer(),
                                (__write.as_pointer().bind_rvalue(),),
                            );
                        }
                    }))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_235,
                Constructor::construct(
                    __tmp_235.as_pointer(),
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
        temporary!(__tmp_240: Value<RandomAccessIterator<Box<[Vec<i8>]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_241: Value<RandomAccessIterator<Box<[Vec<i8>]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                match (
                    {
                        let mut __tmp_238 = { ((*v.upgrade().deref()).size()) as u64 };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_238));
                        libcc2rs::cout()
                    },
                    {
                        {
                            temporary!(
                                __tmp_240 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            );
                            temporary!(
                                __tmp_241 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            );
                            binary_search_69(
                                ParameterObject::bind(__tmp_240.as_pointer()),
                                ParameterObject::bind(__tmp_241.as_pointer()),
                                LvalueRef::bind(x.as_pointer()),
                            )
                        }
                    },
                ) {
                    (__tmp_237, mut __tmp_239) => {
                        __tmp_237.with_mut(|__v: &mut Stream| __v.put(__tmp_239));
                        (__tmp_237).clone()
                    }
                },
                {
                    Cpp17EqualityComparable::is_equal(
                        ((libcc2rs::max(
                            ({ (*v.upgrade().deref()).element(0_usize) }).bind_lvalue_const(),
                            ({ (*v.upgrade().deref()).element(1_usize) }).bind_lvalue_const(),
                        ))
                        .const_cast())
                        .bind_lvalue_const(),
                        ({ (*v.upgrade().deref()).element(1_usize) }).bind_lvalue_const(),
                    )
                },
            ) {
                (__tmp_236, mut __tmp_242) => {
                    __tmp_236.with_mut(|__v: &mut Stream| __v.put(__tmp_242));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
}
pub fn run_70(v: ParameterObject<CxxVector<Box<[i32]>>>) {
    let v = v.as_pointer();
    object!(
        x,
        Box<[i32]>,
        |x| match ({ (*v.upgrade().deref()).element(1_usize) },) {
            (__tmp_243,) => {
                {
                    (x.clone()).write((0..2).map(|_| ZeroInitialization::zero_init()).collect());
                    let __p: Ptr<i32> = (x.clone()).decay();
                    for __i in 0..2 {
                        Constructor::construct(
                            __p.offset(__i),
                            ((__tmp_243.decay()).offset(__i).bind_lvalue_const(),),
                        );
                    }
                }
            }
        }
    );
    {
        temporary!(__tmp_248: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_249: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_247: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_252: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_253: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            {
                let mut __tmp_245 = {
                    (match (
                        temporary!(__tmp_247, {
                            let __it = (temporary!(
                                __tmp_248 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            ))
                            .bind_parameter_object();
                            let __last = (temporary!(
                                __tmp_249 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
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
                                __tmp_247.as_pointer(),
                                (__it.as_pointer().bind_rvalue(),),
                            );
                        }),
                        ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                    ) {
                        (__tmp_246, __tmp_250) => {
                            let __r: Value<isize> = Rc::new(RefCell::new(0));
                            Subtraction::subtraction(
                                __r.as_pointer(),
                                ((__tmp_246).clone()).bind_lvalue_const(),
                                ((__tmp_250).clone()).bind_lvalue_const(),
                            );
                            __r.as_pointer().read()
                        }
                    }) as i64
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_245));
                libcc2rs::cout()
            },
            {
                ({
                    temporary!(__tmp_252 = Rc::new(RefCell::new((*v.upgrade().deref()).begin())));
                    temporary!(__tmp_253 = Rc::new(RefCell::new((*v.upgrade().deref()).end())));
                    count_71(
                        ParameterObject::bind(__tmp_252.as_pointer()),
                        ParameterObject::bind(__tmp_253.as_pointer()),
                        LvalueRef::bind(x.as_pointer()),
                    )
                }) as i64
            },
        ) {
            (__tmp_244, mut __tmp_251) => {
                __tmp_244.with_mut(|__v: &mut Stream| __v.put(__tmp_251));
            }
        }
    };
    {
        temporary!(__tmp_258: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_259: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_257: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_264: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_265: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_263: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            {
                let mut __tmp_255 = {
                    (match (
                        temporary!(__tmp_257, {
                            let __it = (temporary!(
                                __tmp_258 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            ))
                            .bind_parameter_object();
                            let __last = (temporary!(
                                __tmp_259 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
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
                                __tmp_257.as_pointer(),
                                (__best.as_pointer().bind_rvalue(),),
                            );
                        }),
                        ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                    ) {
                        (__tmp_256, __tmp_260) => {
                            let __r: Value<isize> = Rc::new(RefCell::new(0));
                            Subtraction::subtraction(
                                __r.as_pointer(),
                                ((__tmp_256).clone()).bind_lvalue_const(),
                                ((__tmp_260).clone()).bind_lvalue_const(),
                            );
                            __r.as_pointer().read()
                        }
                    }) as i64
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_255));
                libcc2rs::cout()
            },
            {
                (match (
                    temporary!(__tmp_263, {
                        temporary!(
                            __tmp_264 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                        );
                        temporary!(__tmp_265 = Rc::new(RefCell::new((*v.upgrade().deref()).end())));
                        min_element_72(
                            __tmp_263.as_pointer(),
                            ParameterObject::bind(__tmp_264.as_pointer()),
                            ParameterObject::bind(__tmp_265.as_pointer()),
                        )
                    }),
                    ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                ) {
                    (__tmp_262, __tmp_266) => {
                        let __r: Value<isize> = Rc::new(RefCell::new(0));
                        Subtraction::subtraction(
                            __r.as_pointer(),
                            ((__tmp_262).clone()).bind_lvalue_const(),
                            ((__tmp_266).clone()).bind_lvalue_const(),
                        );
                        __r.as_pointer().read()
                    }
                }) as i64
            },
        ) {
            (__tmp_254, mut __tmp_261) => {
                __tmp_254.with_mut(|__v: &mut Stream| __v.put(__tmp_261));
            }
        }
    };
    match (
        match (
            match (
                {
                    let mut __tmp_270 = {
                        is_lt(array_three_way(
                            ({ (*v.upgrade().deref()).element(0_usize) }).bind_lvalue_const(),
                            ({ (*v.upgrade().deref()).element(1_usize) }).bind_lvalue_const(),
                        ))
                    };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_270));
                    libcc2rs::cout()
                },
                {
                    Cpp17EqualityComparable::is_equal(
                        ({ (*v.upgrade().deref()).element(0_usize) }).bind_lvalue_const(),
                        ({ (*v.upgrade().deref()).element(2_usize) }).bind_lvalue_const(),
                    )
                },
            ) {
                (__tmp_269, mut __tmp_271) => {
                    __tmp_269.with_mut(|__v: &mut Stream| __v.put(__tmp_271));
                    (__tmp_269).clone()
                }
            },
            {
                is_gteq(array_three_way(
                    ({ (*v.upgrade().deref()).element(1_usize) }).bind_lvalue_const(),
                    ({ (*v.upgrade().deref()).element(2_usize) }).bind_lvalue_const(),
                ))
            },
        ) {
            (__tmp_268, mut __tmp_272) => {
                __tmp_268.with_mut(|__v: &mut Stream| __v.put(__tmp_272));
                (__tmp_268).clone()
            }
        },
        {
            Cpp17EqualityComparable::is_equal(
                ((libcc2rs::min(
                    ({ (*v.upgrade().deref()).element(0_usize) }).bind_lvalue_const(),
                    ({ (*v.upgrade().deref()).element(1_usize) }).bind_lvalue_const(),
                ))
                .const_cast())
                .bind_lvalue_const(),
                ({ (*v.upgrade().deref()).element(0_usize) }).bind_lvalue_const(),
            )
        },
    ) {
        (__tmp_267, mut __tmp_273) => {
            __tmp_267.with_mut(|__v: &mut Stream| __v.put(__tmp_273));
        }
    };
    {
        temporary!(__tmp_274: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_275: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first =
                (temporary!(__tmp_274 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))))
                    .bind_parameter_object();
            let __last =
                (temporary!(__tmp_275 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))))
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
        temporary!(__tmp_278: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_279: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_277: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_276: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_280: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::erase_range(
            ((v).clone()).bind_lvalue(),
            (temporary!(
                __tmp_276,
                Constructor::construct(
                    __tmp_276.as_pointer(),
                    ((temporary!(__tmp_277, {
                        let __it = (temporary!(
                            __tmp_278 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                        ))
                        .bind_parameter_object();
                        let __last = (temporary!(
                            __tmp_279 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                        ))
                        .bind_parameter_object();
                        if Cpp17EqualityComparable::is_equal(
                            __it.as_pointer().bind_lvalue_const(),
                            __last.as_pointer().bind_lvalue_const(),
                        ) {
                            Constructor::construct(
                                __tmp_277.as_pointer(),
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
                                    MoveAssignable::move_assign(
                                        Indirection::indirection(
                                            __write.as_pointer().bind_lvalue_const(),
                                        ),
                                        Indirection::indirection(
                                            __it.as_pointer().bind_lvalue_const(),
                                        )
                                        .as_pointer()
                                        .bind_rvalue(),
                                    );
                                }
                                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                            }
                            PrefixIncrement::prefix_increment(__write.as_pointer().bind_lvalue());
                            Constructor::construct(
                                __tmp_277.as_pointer(),
                                (__write.as_pointer().bind_rvalue(),),
                            );
                        }
                    }))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_280,
                Constructor::construct(
                    __tmp_280.as_pointer(),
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
        temporary!(__tmp_285: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_286: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                match (
                    {
                        let mut __tmp_283 = { ((*v.upgrade().deref()).size()) as u64 };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_283));
                        libcc2rs::cout()
                    },
                    {
                        {
                            temporary!(
                                __tmp_285 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            );
                            temporary!(
                                __tmp_286 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            );
                            binary_search_73(
                                ParameterObject::bind(__tmp_285.as_pointer()),
                                ParameterObject::bind(__tmp_286.as_pointer()),
                                LvalueRef::bind(x.as_pointer()),
                            )
                        }
                    },
                ) {
                    (__tmp_282, mut __tmp_284) => {
                        __tmp_282.with_mut(|__v: &mut Stream| __v.put(__tmp_284));
                        (__tmp_282).clone()
                    }
                },
                {
                    Cpp17EqualityComparable::is_equal(
                        ((libcc2rs::max(
                            ({ (*v.upgrade().deref()).element(0_usize) }).bind_lvalue_const(),
                            ({ (*v.upgrade().deref()).element(1_usize) }).bind_lvalue_const(),
                        ))
                        .const_cast())
                        .bind_lvalue_const(),
                        ({ (*v.upgrade().deref()).element(1_usize) }).bind_lvalue_const(),
                    )
                },
            ) {
                (__tmp_281, mut __tmp_287) => {
                    __tmp_281.with_mut(|__v: &mut Stream| __v.put(__tmp_287));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
}
pub fn run_74(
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
        (*({ (*v.upgrade().deref()).element(1_usize) })
            .upgrade()
            .deref())
        .clone(),
    ));
    let _dtor_x = DestroyGuard::new(&x);
    {
        temporary!(__tmp_292: Value<RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_293: Value<RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_291: Value<RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_296: Value<RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_297: Value<RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            {
                let mut __tmp_289 = {
                    (match (
                        temporary!(__tmp_291, {
                            let __it = (temporary!(
                                __tmp_292 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            ))
                            .bind_parameter_object();
                            let __last = (temporary!(
                                __tmp_293 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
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
                                __tmp_291.as_pointer(),
                                (__it.as_pointer().bind_rvalue(),),
                            );
                        }),
                        ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                    ) {
                        (__tmp_290, __tmp_294) => {
                            let __r: Value<isize> = Rc::new(RefCell::new(0));
                            Subtraction::subtraction(
                                __r.as_pointer(),
                                ((__tmp_290).clone()).bind_lvalue_const(),
                                ((__tmp_294).clone()).bind_lvalue_const(),
                            );
                            __r.as_pointer().read()
                        }
                    }) as i64
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_289));
                libcc2rs::cout()
            },
            {
                ({
                    temporary!(__tmp_296 = Rc::new(RefCell::new((*v.upgrade().deref()).begin())));
                    temporary!(__tmp_297 = Rc::new(RefCell::new((*v.upgrade().deref()).end())));
                    count_75(
                        ParameterObject::bind(__tmp_296.as_pointer()),
                        ParameterObject::bind(__tmp_297.as_pointer()),
                        LvalueRef::bind(x.as_pointer()),
                    )
                }) as i64
            },
        ) {
            (__tmp_288, mut __tmp_295) => {
                __tmp_288.with_mut(|__v: &mut Stream| __v.put(__tmp_295));
            }
        }
    };
    {
        temporary!(__tmp_302: Value<RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_303: Value<RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_301: Value<RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_308: Value<RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_309: Value<RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_307: Value<RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            {
                let mut __tmp_299 = {
                    (match (
                        temporary!(__tmp_301, {
                            let __it = (temporary!(
                                __tmp_302 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            ))
                            .bind_parameter_object();
                            let __last = (temporary!(
                                __tmp_303 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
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
                                __tmp_301.as_pointer(),
                                (__best.as_pointer().bind_rvalue(),),
                            );
                        }),
                        ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                    ) {
                        (__tmp_300, __tmp_304) => {
                            let __r: Value<isize> = Rc::new(RefCell::new(0));
                            Subtraction::subtraction(
                                __r.as_pointer(),
                                ((__tmp_300).clone()).bind_lvalue_const(),
                                ((__tmp_304).clone()).bind_lvalue_const(),
                            );
                            __r.as_pointer().read()
                        }
                    }) as i64
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_299));
                libcc2rs::cout()
            },
            {
                (match (
                    temporary!(__tmp_307, {
                        temporary!(
                            __tmp_308 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                        );
                        temporary!(__tmp_309 = Rc::new(RefCell::new((*v.upgrade().deref()).end())));
                        min_element_76(
                            __tmp_307.as_pointer(),
                            ParameterObject::bind(__tmp_308.as_pointer()),
                            ParameterObject::bind(__tmp_309.as_pointer()),
                        )
                    }),
                    ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                ) {
                    (__tmp_306, __tmp_310) => {
                        let __r: Value<isize> = Rc::new(RefCell::new(0));
                        Subtraction::subtraction(
                            __r.as_pointer(),
                            ((__tmp_306).clone()).bind_lvalue_const(),
                            ((__tmp_310).clone()).bind_lvalue_const(),
                        );
                        __r.as_pointer().read()
                    }
                }) as i64
            },
        ) {
            (__tmp_298, mut __tmp_305) => {
                __tmp_298.with_mut(|__v: &mut Stream| __v.put(__tmp_305));
            }
        }
    };
    match (
        match (
            match (
                {
                    let mut __tmp_314 = {
                        libcc2rs::is_lt({
                            operator_cmp_17(
                                LvalueRef::bind({ (*v.upgrade().deref()).element(0_usize) }),
                                LvalueRef::bind({ (*v.upgrade().deref()).element(1_usize) }),
                            )
                        })
                    };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_314));
                    libcc2rs::cout()
                },
                {
                    {
                        operator_eq_11(
                            LvalueRef::bind({ (*v.upgrade().deref()).element(0_usize) }),
                            LvalueRef::bind({ (*v.upgrade().deref()).element(2_usize) }),
                        )
                    }
                },
            ) {
                (__tmp_313, mut __tmp_315) => {
                    __tmp_313.with_mut(|__v: &mut Stream| __v.put(__tmp_315));
                    (__tmp_313).clone()
                }
            },
            {
                libcc2rs::is_gteq({
                    operator_cmp_17(
                        LvalueRef::bind({ (*v.upgrade().deref()).element(1_usize) }),
                        LvalueRef::bind({ (*v.upgrade().deref()).element(2_usize) }),
                    )
                })
            },
        ) {
            (__tmp_312, mut __tmp_316) => {
                __tmp_312.with_mut(|__v: &mut Stream| __v.put(__tmp_316));
                (__tmp_312).clone()
            }
        },
        {
            {
                operator_eq_11(
                    LvalueRef::bind(
                        (libcc2rs::min(
                            ({ (*v.upgrade().deref()).element(0_usize) }).bind_lvalue_const(),
                            ({ (*v.upgrade().deref()).element(1_usize) }).bind_lvalue_const(),
                        ))
                        .const_cast(),
                    ),
                    LvalueRef::bind({ (*v.upgrade().deref()).element(0_usize) }),
                )
            }
        },
    ) {
        (__tmp_311, mut __tmp_317) => {
            __tmp_311.with_mut(|__v: &mut Stream| __v.put(__tmp_317));
        }
    };
    {
        temporary!(__tmp_318: Value<RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_319: Value<RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first =
                (temporary!(__tmp_318 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))))
                    .bind_parameter_object();
            let __last =
                (temporary!(__tmp_319 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))))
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
        temporary!(__tmp_322: Value<RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_323: Value<RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_321: Value<RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_320: Value<RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_324: Value<RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::erase_range(((v ).clone()).bind_lvalue(), (temporary!(__tmp_320, Constructor::construct( __tmp_320.as_pointer() , ((temporary!(__tmp_321, {let __it = (temporary!(__tmp_322 = Rc::new(RefCell::new(( *v.upgrade().deref()  ).begin() )))).bind_parameter_object(); let __last = (temporary!(__tmp_323 = Rc::new(RefCell::new(( *v.upgrade().deref()  ).end() )))).bind_parameter_object(); if Cpp17EqualityComparable::is_equal( __it.as_pointer().bind_lvalue_const(), __last.as_pointer().bind_lvalue_const(), ) { Constructor::construct( __tmp_321.as_pointer() , (__last.as_pointer().bind_rvalue(),)); } else { object!(__write, RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> , |__this| Constructor::construct( __this, (__it.as_pointer().bind_lvalue_const(),) )); PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue()); while NotEqualComparable::is_not_equal( __it.as_pointer().bind_lvalue_const(), __last.as_pointer().bind_lvalue_const(), ) { if !Cpp17EqualityComparable::is_equal( Indirection::indirection(__write.as_pointer().bind_lvalue_const()), Indirection::indirection(__it.as_pointer().bind_lvalue_const()), ) { PrefixIncrement::prefix_increment(__write.as_pointer().bind_lvalue()); MoveAssignable::move_assign( Indirection::indirection(__write.as_pointer().bind_lvalue_const()), Indirection::indirection(__it.as_pointer().bind_lvalue_const()).as_pointer().bind_rvalue(), ); } PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue()); } PrefixIncrement::prefix_increment(__write.as_pointer().bind_lvalue()); Constructor::construct( __tmp_321.as_pointer() , (__write.as_pointer().bind_rvalue(),)); }} )).bind_lvalue_const(),)) )).bind_parameter_object(), (temporary!(__tmp_324, Constructor::construct( __tmp_324.as_pointer() , ((({ Rc::new(RefCell::new(( *v.upgrade().deref()  ).end() )) }).as_pointer()).bind_lvalue_const(),)) )).bind_parameter_object())
    };
    {
        temporary!(__tmp_329: Value<RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_330: Value<RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                match (
                    {
                        let mut __tmp_327 = { ((*v.upgrade().deref()).size()) as u64 };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_327));
                        libcc2rs::cout()
                    },
                    {
                        {
                            temporary!(
                                __tmp_329 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            );
                            temporary!(
                                __tmp_330 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            );
                            binary_search_77(
                                ParameterObject::bind(__tmp_329.as_pointer()),
                                ParameterObject::bind(__tmp_330.as_pointer()),
                                LvalueRef::bind(x.as_pointer()),
                            )
                        }
                    },
                ) {
                    (__tmp_326, mut __tmp_328) => {
                        __tmp_326.with_mut(|__v: &mut Stream| __v.put(__tmp_328));
                        (__tmp_326).clone()
                    }
                },
                {
                    {
                        operator_eq_11(
                            LvalueRef::bind(
                                (libcc2rs::max(
                                    ({ (*v.upgrade().deref()).element(0_usize) })
                                        .bind_lvalue_const(),
                                    ({ (*v.upgrade().deref()).element(1_usize) })
                                        .bind_lvalue_const(),
                                ))
                                .const_cast(),
                            ),
                            LvalueRef::bind({ (*v.upgrade().deref()).element(1_usize) }),
                        )
                    }
                },
            ) {
                (__tmp_325, mut __tmp_331) => {
                    __tmp_325.with_mut(|__v: &mut Stream| __v.put(__tmp_331));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
}
pub fn run_78(
    v : ParameterObject<CxxVector<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
) {
    let v = v.as_pointer();
    object!(x, std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_7(LvalueRef::bind( { ( *v.upgrade().deref()  ).element( 1_usize  ) }  )));
    {
        temporary!(__tmp_336: Value<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_337: Value<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_335: Value<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_340: Value<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_341: Value<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            {
                let mut __tmp_333 = {
                    (match (
                        temporary!(__tmp_335, {
                            let __it = (temporary!(
                                __tmp_336 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            ))
                            .bind_parameter_object();
                            let __last = (temporary!(
                                __tmp_337 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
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
                                __tmp_335.as_pointer(),
                                (__it.as_pointer().bind_rvalue(),),
                            );
                        }),
                        ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                    ) {
                        (__tmp_334, __tmp_338) => {
                            let __r: Value<isize> = Rc::new(RefCell::new(0));
                            Subtraction::subtraction(
                                __r.as_pointer(),
                                ((__tmp_334).clone()).bind_lvalue_const(),
                                ((__tmp_338).clone()).bind_lvalue_const(),
                            );
                            __r.as_pointer().read()
                        }
                    }) as i64
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_333));
                libcc2rs::cout()
            },
            {
                ({
                    temporary!(__tmp_340 = Rc::new(RefCell::new((*v.upgrade().deref()).begin())));
                    temporary!(__tmp_341 = Rc::new(RefCell::new((*v.upgrade().deref()).end())));
                    count_79(
                        ParameterObject::bind(__tmp_340.as_pointer()),
                        ParameterObject::bind(__tmp_341.as_pointer()),
                        LvalueRef::bind(x.as_pointer()),
                    )
                }) as i64
            },
        ) {
            (__tmp_332, mut __tmp_339) => {
                __tmp_332.with_mut(|__v: &mut Stream| __v.put(__tmp_339));
            }
        }
    };
    {
        temporary!(__tmp_346: Value<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_347: Value<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_345: Value<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_352: Value<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_353: Value<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_351: Value<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            {
                let mut __tmp_343 = {
                    (match (
                        temporary!(__tmp_345, {
                            let __it = (temporary!(
                                __tmp_346 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            ))
                            .bind_parameter_object();
                            let __last = (temporary!(
                                __tmp_347 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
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
                                __tmp_345.as_pointer(),
                                (__best.as_pointer().bind_rvalue(),),
                            );
                        }),
                        ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                    ) {
                        (__tmp_344, __tmp_348) => {
                            let __r: Value<isize> = Rc::new(RefCell::new(0));
                            Subtraction::subtraction(
                                __r.as_pointer(),
                                ((__tmp_344).clone()).bind_lvalue_const(),
                                ((__tmp_348).clone()).bind_lvalue_const(),
                            );
                            __r.as_pointer().read()
                        }
                    }) as i64
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_343));
                libcc2rs::cout()
            },
            {
                (match (
                    temporary!(__tmp_351, {
                        temporary!(
                            __tmp_352 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                        );
                        temporary!(__tmp_353 = Rc::new(RefCell::new((*v.upgrade().deref()).end())));
                        min_element_80(
                            __tmp_351.as_pointer(),
                            ParameterObject::bind(__tmp_352.as_pointer()),
                            ParameterObject::bind(__tmp_353.as_pointer()),
                        )
                    }),
                    ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                ) {
                    (__tmp_350, __tmp_354) => {
                        let __r: Value<isize> = Rc::new(RefCell::new(0));
                        Subtraction::subtraction(
                            __r.as_pointer(),
                            ((__tmp_350).clone()).bind_lvalue_const(),
                            ((__tmp_354).clone()).bind_lvalue_const(),
                        );
                        __r.as_pointer().read()
                    }
                }) as i64
            },
        ) {
            (__tmp_342, mut __tmp_349) => {
                __tmp_342.with_mut(|__v: &mut Stream| __v.put(__tmp_349));
            }
        }
    };
    match (
        match (
            match (
                {
                    let mut __tmp_358 = {
                        libcc2rs::is_lt({
                            operator_cmp_46(
                                LvalueRef::bind({ (*v.upgrade().deref()).element(0_usize) }),
                                LvalueRef::bind({ (*v.upgrade().deref()).element(1_usize) }),
                            )
                        })
                    };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_358));
                    libcc2rs::cout()
                },
                {
                    {
                        operator_eq_45(
                            LvalueRef::bind({ (*v.upgrade().deref()).element(0_usize) }),
                            LvalueRef::bind({ (*v.upgrade().deref()).element(2_usize) }),
                        )
                    }
                },
            ) {
                (__tmp_357, mut __tmp_359) => {
                    __tmp_357.with_mut(|__v: &mut Stream| __v.put(__tmp_359));
                    (__tmp_357).clone()
                }
            },
            {
                libcc2rs::is_gteq({
                    operator_cmp_46(
                        LvalueRef::bind({ (*v.upgrade().deref()).element(1_usize) }),
                        LvalueRef::bind({ (*v.upgrade().deref()).element(2_usize) }),
                    )
                })
            },
        ) {
            (__tmp_356, mut __tmp_360) => {
                __tmp_356.with_mut(|__v: &mut Stream| __v.put(__tmp_360));
                (__tmp_356).clone()
            }
        },
        {
            {
                operator_eq_45(
                    LvalueRef::bind(
                        (libcc2rs::min(
                            ({ (*v.upgrade().deref()).element(0_usize) }).bind_lvalue_const(),
                            ({ (*v.upgrade().deref()).element(1_usize) }).bind_lvalue_const(),
                        ))
                        .const_cast(),
                    ),
                    LvalueRef::bind({ (*v.upgrade().deref()).element(0_usize) }),
                )
            }
        },
    ) {
        (__tmp_355, mut __tmp_361) => {
            __tmp_355.with_mut(|__v: &mut Stream| __v.put(__tmp_361));
        }
    };
    {
        temporary!(__tmp_362: Value<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_363: Value<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first =
                (temporary!(__tmp_362 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))))
                    .bind_parameter_object();
            let __last =
                (temporary!(__tmp_363 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))))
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
        temporary!(__tmp_366: Value<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_367: Value<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_365: Value<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_364: Value<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_368: Value<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::erase_range(((v ).clone()).bind_lvalue(), (temporary!(__tmp_364, Constructor::construct( __tmp_364.as_pointer() , ((temporary!(__tmp_365, {let __it = (temporary!(__tmp_366 = Rc::new(RefCell::new(( *v.upgrade().deref()  ).begin() )))).bind_parameter_object(); let __last = (temporary!(__tmp_367 = Rc::new(RefCell::new(( *v.upgrade().deref()  ).end() )))).bind_parameter_object(); if Cpp17EqualityComparable::is_equal( __it.as_pointer().bind_lvalue_const(), __last.as_pointer().bind_lvalue_const(), ) { Constructor::construct( __tmp_365.as_pointer() , (__last.as_pointer().bind_rvalue(),)); } else { object!(__write, RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> , |__this| Constructor::construct( __this, (__it.as_pointer().bind_lvalue_const(),) )); PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue()); while NotEqualComparable::is_not_equal( __it.as_pointer().bind_lvalue_const(), __last.as_pointer().bind_lvalue_const(), ) { if !Cpp17EqualityComparable::is_equal( Indirection::indirection(__write.as_pointer().bind_lvalue_const()), Indirection::indirection(__it.as_pointer().bind_lvalue_const()), ) { PrefixIncrement::prefix_increment(__write.as_pointer().bind_lvalue()); MoveAssignable::move_assign( Indirection::indirection(__write.as_pointer().bind_lvalue_const()), Indirection::indirection(__it.as_pointer().bind_lvalue_const()).as_pointer().bind_rvalue(), ); } PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue()); } PrefixIncrement::prefix_increment(__write.as_pointer().bind_lvalue()); Constructor::construct( __tmp_365.as_pointer() , (__write.as_pointer().bind_rvalue(),)); }} )).bind_lvalue_const(),)) )).bind_parameter_object(), (temporary!(__tmp_368, Constructor::construct( __tmp_368.as_pointer() , ((({ Rc::new(RefCell::new(( *v.upgrade().deref()  ).end() )) }).as_pointer()).bind_lvalue_const(),)) )).bind_parameter_object())
    };
    {
        temporary!(__tmp_373: Value<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_374: Value<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                match (
                    {
                        let mut __tmp_371 = { ((*v.upgrade().deref()).size()) as u64 };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_371));
                        libcc2rs::cout()
                    },
                    {
                        {
                            temporary!(
                                __tmp_373 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            );
                            temporary!(
                                __tmp_374 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            );
                            binary_search_81(
                                ParameterObject::bind(__tmp_373.as_pointer()),
                                ParameterObject::bind(__tmp_374.as_pointer()),
                                LvalueRef::bind(x.as_pointer()),
                            )
                        }
                    },
                ) {
                    (__tmp_370, mut __tmp_372) => {
                        __tmp_370.with_mut(|__v: &mut Stream| __v.put(__tmp_372));
                        (__tmp_370).clone()
                    }
                },
                {
                    {
                        operator_eq_45(
                            LvalueRef::bind(
                                (libcc2rs::max(
                                    ({ (*v.upgrade().deref()).element(0_usize) })
                                        .bind_lvalue_const(),
                                    ({ (*v.upgrade().deref()).element(1_usize) })
                                        .bind_lvalue_const(),
                                ))
                                .const_cast(),
                            ),
                            LvalueRef::bind({ (*v.upgrade().deref()).element(1_usize) }),
                        )
                    }
                },
            ) {
                (__tmp_369, mut __tmp_375) => {
                    __tmp_369.with_mut(|__v: &mut Stream| __v.put(__tmp_375));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
}
pub fn run_82(v: ParameterObject<CxxVector<std_list_int__std_allocator_int__>>) {
    let v = v.as_pointer();
    object!(
        x,
        std_list_int__std_allocator_int__::constructor_7(LvalueRef::bind({
            (*v.upgrade().deref()).element(1_usize)
        }))
    );
    {
        temporary!(__tmp_380: Value<RandomAccessIterator<std_list_int__std_allocator_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_381: Value<RandomAccessIterator<std_list_int__std_allocator_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_379: Value<RandomAccessIterator<std_list_int__std_allocator_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_384: Value<RandomAccessIterator<std_list_int__std_allocator_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_385: Value<RandomAccessIterator<std_list_int__std_allocator_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            {
                let mut __tmp_377 = {
                    (match (
                        temporary!(__tmp_379, {
                            let __it = (temporary!(
                                __tmp_380 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            ))
                            .bind_parameter_object();
                            let __last = (temporary!(
                                __tmp_381 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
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
                                __tmp_379.as_pointer(),
                                (__it.as_pointer().bind_rvalue(),),
                            );
                        }),
                        ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                    ) {
                        (__tmp_378, __tmp_382) => {
                            let __r: Value<isize> = Rc::new(RefCell::new(0));
                            Subtraction::subtraction(
                                __r.as_pointer(),
                                ((__tmp_378).clone()).bind_lvalue_const(),
                                ((__tmp_382).clone()).bind_lvalue_const(),
                            );
                            __r.as_pointer().read()
                        }
                    }) as i64
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_377));
                libcc2rs::cout()
            },
            {
                ({
                    temporary!(__tmp_384 = Rc::new(RefCell::new((*v.upgrade().deref()).begin())));
                    temporary!(__tmp_385 = Rc::new(RefCell::new((*v.upgrade().deref()).end())));
                    count_83(
                        ParameterObject::bind(__tmp_384.as_pointer()),
                        ParameterObject::bind(__tmp_385.as_pointer()),
                        LvalueRef::bind(x.as_pointer()),
                    )
                }) as i64
            },
        ) {
            (__tmp_376, mut __tmp_383) => {
                __tmp_376.with_mut(|__v: &mut Stream| __v.put(__tmp_383));
            }
        }
    };
    {
        temporary!(__tmp_390: Value<RandomAccessIterator<std_list_int__std_allocator_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_391: Value<RandomAccessIterator<std_list_int__std_allocator_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_389: Value<RandomAccessIterator<std_list_int__std_allocator_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_396: Value<RandomAccessIterator<std_list_int__std_allocator_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_397: Value<RandomAccessIterator<std_list_int__std_allocator_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_395: Value<RandomAccessIterator<std_list_int__std_allocator_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            {
                let mut __tmp_387 = {
                    (match (
                        temporary!(__tmp_389, {
                            let __it = (temporary!(
                                __tmp_390 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            ))
                            .bind_parameter_object();
                            let __last = (temporary!(
                                __tmp_391 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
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
                                __tmp_389.as_pointer(),
                                (__best.as_pointer().bind_rvalue(),),
                            );
                        }),
                        ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                    ) {
                        (__tmp_388, __tmp_392) => {
                            let __r: Value<isize> = Rc::new(RefCell::new(0));
                            Subtraction::subtraction(
                                __r.as_pointer(),
                                ((__tmp_388).clone()).bind_lvalue_const(),
                                ((__tmp_392).clone()).bind_lvalue_const(),
                            );
                            __r.as_pointer().read()
                        }
                    }) as i64
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_387));
                libcc2rs::cout()
            },
            {
                (match (
                    temporary!(__tmp_395, {
                        temporary!(
                            __tmp_396 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                        );
                        temporary!(__tmp_397 = Rc::new(RefCell::new((*v.upgrade().deref()).end())));
                        min_element_84(
                            __tmp_395.as_pointer(),
                            ParameterObject::bind(__tmp_396.as_pointer()),
                            ParameterObject::bind(__tmp_397.as_pointer()),
                        )
                    }),
                    ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                ) {
                    (__tmp_394, __tmp_398) => {
                        let __r: Value<isize> = Rc::new(RefCell::new(0));
                        Subtraction::subtraction(
                            __r.as_pointer(),
                            ((__tmp_394).clone()).bind_lvalue_const(),
                            ((__tmp_398).clone()).bind_lvalue_const(),
                        );
                        __r.as_pointer().read()
                    }
                }) as i64
            },
        ) {
            (__tmp_386, mut __tmp_393) => {
                __tmp_386.with_mut(|__v: &mut Stream| __v.put(__tmp_393));
            }
        }
    };
    match (
        match (
            match (
                {
                    let mut __tmp_402 = {
                        libcc2rs::is_lt({
                            operator_cmp_49(
                                LvalueRef::bind({ (*v.upgrade().deref()).element(0_usize) }),
                                LvalueRef::bind({ (*v.upgrade().deref()).element(1_usize) }),
                            )
                        })
                    };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_402));
                    libcc2rs::cout()
                },
                {
                    {
                        operator_eq_48(
                            LvalueRef::bind({ (*v.upgrade().deref()).element(0_usize) }),
                            LvalueRef::bind({ (*v.upgrade().deref()).element(2_usize) }),
                        )
                    }
                },
            ) {
                (__tmp_401, mut __tmp_403) => {
                    __tmp_401.with_mut(|__v: &mut Stream| __v.put(__tmp_403));
                    (__tmp_401).clone()
                }
            },
            {
                libcc2rs::is_gteq({
                    operator_cmp_49(
                        LvalueRef::bind({ (*v.upgrade().deref()).element(1_usize) }),
                        LvalueRef::bind({ (*v.upgrade().deref()).element(2_usize) }),
                    )
                })
            },
        ) {
            (__tmp_400, mut __tmp_404) => {
                __tmp_400.with_mut(|__v: &mut Stream| __v.put(__tmp_404));
                (__tmp_400).clone()
            }
        },
        {
            {
                operator_eq_48(
                    LvalueRef::bind(
                        (libcc2rs::min(
                            ({ (*v.upgrade().deref()).element(0_usize) }).bind_lvalue_const(),
                            ({ (*v.upgrade().deref()).element(1_usize) }).bind_lvalue_const(),
                        ))
                        .const_cast(),
                    ),
                    LvalueRef::bind({ (*v.upgrade().deref()).element(0_usize) }),
                )
            }
        },
    ) {
        (__tmp_399, mut __tmp_405) => {
            __tmp_399.with_mut(|__v: &mut Stream| __v.put(__tmp_405));
        }
    };
    {
        temporary!(__tmp_406: Value<RandomAccessIterator<std_list_int__std_allocator_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_407: Value<RandomAccessIterator<std_list_int__std_allocator_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first =
                (temporary!(__tmp_406 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))))
                    .bind_parameter_object();
            let __last =
                (temporary!(__tmp_407 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))))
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
        temporary!(__tmp_410: Value<RandomAccessIterator<std_list_int__std_allocator_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_411: Value<RandomAccessIterator<std_list_int__std_allocator_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_409: Value<RandomAccessIterator<std_list_int__std_allocator_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_408: Value<RandomAccessIterator<std_list_int__std_allocator_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_412: Value<RandomAccessIterator<std_list_int__std_allocator_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::erase_range(
            ((v).clone()).bind_lvalue(),
            (temporary!(
                __tmp_408,
                Constructor::construct(
                    __tmp_408.as_pointer(),
                    ((temporary!(__tmp_409, {
                        let __it = (temporary!(
                            __tmp_410 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                        ))
                        .bind_parameter_object();
                        let __last = (temporary!(
                            __tmp_411 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                        ))
                        .bind_parameter_object();
                        if Cpp17EqualityComparable::is_equal(
                            __it.as_pointer().bind_lvalue_const(),
                            __last.as_pointer().bind_lvalue_const(),
                        ) {
                            Constructor::construct(
                                __tmp_409.as_pointer(),
                                (__last.as_pointer().bind_rvalue(),),
                            );
                        } else {
                            object!(
                                __write,
                                RandomAccessIterator<std_list_int__std_allocator_int__>,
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
                                    MoveAssignable::move_assign(
                                        Indirection::indirection(
                                            __write.as_pointer().bind_lvalue_const(),
                                        ),
                                        Indirection::indirection(
                                            __it.as_pointer().bind_lvalue_const(),
                                        )
                                        .as_pointer()
                                        .bind_rvalue(),
                                    );
                                }
                                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                            }
                            PrefixIncrement::prefix_increment(__write.as_pointer().bind_lvalue());
                            Constructor::construct(
                                __tmp_409.as_pointer(),
                                (__write.as_pointer().bind_rvalue(),),
                            );
                        }
                    }))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_412,
                Constructor::construct(
                    __tmp_412.as_pointer(),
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
        temporary!(__tmp_417: Value<RandomAccessIterator<std_list_int__std_allocator_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_418: Value<RandomAccessIterator<std_list_int__std_allocator_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                match (
                    {
                        let mut __tmp_415 = { ((*v.upgrade().deref()).size()) as u64 };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_415));
                        libcc2rs::cout()
                    },
                    {
                        {
                            temporary!(
                                __tmp_417 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            );
                            temporary!(
                                __tmp_418 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            );
                            binary_search_85(
                                ParameterObject::bind(__tmp_417.as_pointer()),
                                ParameterObject::bind(__tmp_418.as_pointer()),
                                LvalueRef::bind(x.as_pointer()),
                            )
                        }
                    },
                ) {
                    (__tmp_414, mut __tmp_416) => {
                        __tmp_414.with_mut(|__v: &mut Stream| __v.put(__tmp_416));
                        (__tmp_414).clone()
                    }
                },
                {
                    {
                        operator_eq_48(
                            LvalueRef::bind(
                                (libcc2rs::max(
                                    ({ (*v.upgrade().deref()).element(0_usize) })
                                        .bind_lvalue_const(),
                                    ({ (*v.upgrade().deref()).element(1_usize) })
                                        .bind_lvalue_const(),
                                ))
                                .const_cast(),
                            ),
                            LvalueRef::bind({ (*v.upgrade().deref()).element(1_usize) }),
                        )
                    }
                },
            ) {
                (__tmp_413, mut __tmp_419) => {
                    __tmp_413.with_mut(|__v: &mut Stream| __v.put(__tmp_419));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
}
pub fn run_86(v: ParameterObject<CxxVector<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>>>) {
    let v = v.as_pointer();
    object!(x, CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>, |x| {
        CxxVector::construct(
            x.clone(),
            (({ (*v.upgrade().deref()).element(1_usize) }).bind_lvalue_const(),),
        )
    });
    {
        temporary!(__tmp_424: Value<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_425: Value<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_423: Value<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_428: Value<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_429: Value<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            {
                let mut __tmp_421 = {
                    (match (
                        temporary!(__tmp_423, {
                            let __it = (temporary!(
                                __tmp_424 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            ))
                            .bind_parameter_object();
                            let __last = (temporary!(
                                __tmp_425 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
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
                                __tmp_423.as_pointer(),
                                (__it.as_pointer().bind_rvalue(),),
                            );
                        }),
                        ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                    ) {
                        (__tmp_422, __tmp_426) => {
                            let __r: Value<isize> = Rc::new(RefCell::new(0));
                            Subtraction::subtraction(
                                __r.as_pointer(),
                                ((__tmp_422).clone()).bind_lvalue_const(),
                                ((__tmp_426).clone()).bind_lvalue_const(),
                            );
                            __r.as_pointer().read()
                        }
                    }) as i64
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_421));
                libcc2rs::cout()
            },
            {
                ({
                    temporary!(__tmp_428 = Rc::new(RefCell::new((*v.upgrade().deref()).begin())));
                    temporary!(__tmp_429 = Rc::new(RefCell::new((*v.upgrade().deref()).end())));
                    count_87(
                        ParameterObject::bind(__tmp_428.as_pointer()),
                        ParameterObject::bind(__tmp_429.as_pointer()),
                        LvalueRef::bind(x.as_pointer()),
                    )
                }) as i64
            },
        ) {
            (__tmp_420, mut __tmp_427) => {
                __tmp_420.with_mut(|__v: &mut Stream| __v.put(__tmp_427));
            }
        }
    };
    {
        temporary!(__tmp_434: Value<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_435: Value<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_433: Value<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_440: Value<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_441: Value<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_439: Value<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            {
                let mut __tmp_431 = {
                    (match (
                        temporary!(__tmp_433, {
                            let __it = (temporary!(
                                __tmp_434 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            ))
                            .bind_parameter_object();
                            let __last = (temporary!(
                                __tmp_435 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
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
                                __tmp_433.as_pointer(),
                                (__best.as_pointer().bind_rvalue(),),
                            );
                        }),
                        ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                    ) {
                        (__tmp_432, __tmp_436) => {
                            let __r: Value<isize> = Rc::new(RefCell::new(0));
                            Subtraction::subtraction(
                                __r.as_pointer(),
                                ((__tmp_432).clone()).bind_lvalue_const(),
                                ((__tmp_436).clone()).bind_lvalue_const(),
                            );
                            __r.as_pointer().read()
                        }
                    }) as i64
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_431));
                libcc2rs::cout()
            },
            {
                (match (
                    temporary!(__tmp_439, {
                        temporary!(
                            __tmp_440 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                        );
                        temporary!(__tmp_441 = Rc::new(RefCell::new((*v.upgrade().deref()).end())));
                        min_element_88(
                            __tmp_439.as_pointer(),
                            ParameterObject::bind(__tmp_440.as_pointer()),
                            ParameterObject::bind(__tmp_441.as_pointer()),
                        )
                    }),
                    ({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer(),
                ) {
                    (__tmp_438, __tmp_442) => {
                        let __r: Value<isize> = Rc::new(RefCell::new(0));
                        Subtraction::subtraction(
                            __r.as_pointer(),
                            ((__tmp_438).clone()).bind_lvalue_const(),
                            ((__tmp_442).clone()).bind_lvalue_const(),
                        );
                        __r.as_pointer().read()
                    }
                }) as i64
            },
        ) {
            (__tmp_430, mut __tmp_437) => {
                __tmp_430.with_mut(|__v: &mut Stream| __v.put(__tmp_437));
            }
        }
    };
    match (
        match (
            match (
                {
                    let mut __tmp_446 = {
                        is_lt(CxxVector::compare_three_way(
                            ({ (*v.upgrade().deref()).element(0_usize) }).bind_lvalue_const(),
                            ({ (*v.upgrade().deref()).element(1_usize) }).bind_lvalue_const(),
                        ))
                    };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_446));
                    libcc2rs::cout()
                },
                {
                    Cpp17EqualityComparable::is_equal(
                        ({ (*v.upgrade().deref()).element(0_usize) }).bind_lvalue_const(),
                        ({ (*v.upgrade().deref()).element(2_usize) }).bind_lvalue_const(),
                    )
                },
            ) {
                (__tmp_445, mut __tmp_447) => {
                    __tmp_445.with_mut(|__v: &mut Stream| __v.put(__tmp_447));
                    (__tmp_445).clone()
                }
            },
            {
                is_gteq(CxxVector::compare_three_way(
                    ({ (*v.upgrade().deref()).element(1_usize) }).bind_lvalue_const(),
                    ({ (*v.upgrade().deref()).element(2_usize) }).bind_lvalue_const(),
                ))
            },
        ) {
            (__tmp_444, mut __tmp_448) => {
                __tmp_444.with_mut(|__v: &mut Stream| __v.put(__tmp_448));
                (__tmp_444).clone()
            }
        },
        {
            Cpp17EqualityComparable::is_equal(
                ((libcc2rs::min(
                    ({ (*v.upgrade().deref()).element(0_usize) }).bind_lvalue_const(),
                    ({ (*v.upgrade().deref()).element(1_usize) }).bind_lvalue_const(),
                ))
                .const_cast())
                .bind_lvalue_const(),
                ({ (*v.upgrade().deref()).element(0_usize) }).bind_lvalue_const(),
            )
        },
    ) {
        (__tmp_443, mut __tmp_449) => {
            __tmp_443.with_mut(|__v: &mut Stream| __v.put(__tmp_449));
        }
    };
    {
        temporary!(__tmp_450: Value<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_451: Value<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first =
                (temporary!(__tmp_450 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))))
                    .bind_parameter_object();
            let __last =
                (temporary!(__tmp_451 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))))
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
        temporary!(__tmp_454: Value<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_455: Value<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_453: Value<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_452: Value<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_456: Value<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::erase_range(
            ((v).clone()).bind_lvalue(),
            (temporary!(
                __tmp_452,
                Constructor::construct(
                    __tmp_452.as_pointer(),
                    ((temporary!(__tmp_453, {
                        let __it = (temporary!(
                            __tmp_454 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                        ))
                        .bind_parameter_object();
                        let __last = (temporary!(
                            __tmp_455 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                        ))
                        .bind_parameter_object();
                        if Cpp17EqualityComparable::is_equal(
                            __it.as_pointer().bind_lvalue_const(),
                            __last.as_pointer().bind_lvalue_const(),
                        ) {
                            Constructor::construct(
                                __tmp_453.as_pointer(),
                                (__last.as_pointer().bind_rvalue(),),
                            );
                        } else {
                            object!(
                                __write,
                                RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>>,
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
                                    MoveAssignable::move_assign(
                                        Indirection::indirection(
                                            __write.as_pointer().bind_lvalue_const(),
                                        ),
                                        Indirection::indirection(
                                            __it.as_pointer().bind_lvalue_const(),
                                        )
                                        .as_pointer()
                                        .bind_rvalue(),
                                    );
                                }
                                PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                            }
                            PrefixIncrement::prefix_increment(__write.as_pointer().bind_lvalue());
                            Constructor::construct(
                                __tmp_453.as_pointer(),
                                (__write.as_pointer().bind_rvalue(),),
                            );
                        }
                    }))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_456,
                Constructor::construct(
                    __tmp_456.as_pointer(),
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
        temporary!(__tmp_461: Value<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_462: Value<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                match (
                    {
                        let mut __tmp_459 = { ((*v.upgrade().deref()).size()) as u64 };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_459));
                        libcc2rs::cout()
                    },
                    {
                        {
                            temporary!(
                                __tmp_461 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            );
                            temporary!(
                                __tmp_462 = Rc::new(RefCell::new((*v.upgrade().deref()).end()))
                            );
                            binary_search_89(
                                ParameterObject::bind(__tmp_461.as_pointer()),
                                ParameterObject::bind(__tmp_462.as_pointer()),
                                LvalueRef::bind(x.as_pointer()),
                            )
                        }
                    },
                ) {
                    (__tmp_458, mut __tmp_460) => {
                        __tmp_458.with_mut(|__v: &mut Stream| __v.put(__tmp_460));
                        (__tmp_458).clone()
                    }
                },
                {
                    Cpp17EqualityComparable::is_equal(
                        ((libcc2rs::max(
                            ({ (*v.upgrade().deref()).element(0_usize) }).bind_lvalue_const(),
                            ({ (*v.upgrade().deref()).element(1_usize) }).bind_lvalue_const(),
                        ))
                        .const_cast())
                        .bind_lvalue_const(),
                        ({ (*v.upgrade().deref()).element(1_usize) }).bind_lvalue_const(),
                    )
                },
            ) {
                (__tmp_457, mut __tmp_463) => {
                    __tmp_457.with_mut(|__v: &mut Stream| __v.put(__tmp_463));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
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
        temporary!(__tmp_465: Value<Box<[ CxxVector<i32> ]> > = Rc::new(RefCell::new((0..4).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_464: Value<CxxVector<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_464,
                CxxVector::construct(
                    __tmp_464.as_pointer(),
                    (((Rc::new(RefCell::new(CxxInitializerList::new(
                        temporary!(__tmp_465, {
                            CxxVector::construct(
                                __tmp_465.as_pointer().decay().offset(0),
                                (((Rc::new(RefCell::new(CxxInitializerList::new(
                                    (Rc::new(RefCell::new(Box::<[_]>::from([3, 1])))).decay(),
                                    2,
                                ))))
                                .as_pointer())
                                .bind_parameter_object(),),
                            );
                            CxxVector::construct(
                                __tmp_465.as_pointer().decay().offset(1),
                                (((Rc::new(RefCell::new(CxxInitializerList::new(
                                    (Rc::new(RefCell::new(Box::<[_]>::from([2])))).decay(),
                                    1,
                                ))))
                                .as_pointer())
                                .bind_parameter_object(),),
                            );
                            CxxVector::construct(
                                __tmp_465.as_pointer().decay().offset(2),
                                (((Rc::new(RefCell::new(CxxInitializerList::new(
                                    (Rc::new(RefCell::new(Box::<[_]>::from([3, 1])))).decay(),
                                    2,
                                ))))
                                .as_pointer())
                                .bind_parameter_object(),),
                            );
                            CxxVector::construct(__tmp_465.as_pointer().decay().offset(3), ());
                        })
                        .decay(),
                        4
                    ))))
                    .as_pointer())
                    .bind_parameter_object(),)
                )
            );
            run_50(ParameterObject::bind(__tmp_464.as_pointer()))
        }
    };
    {
        temporary!(__tmp_468: Value<Box<[ Vec<i8> ]> > = Rc::new(RefCell::new((0..1).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_469: Value<Box<[ Vec<i8> ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_470: Value<Box<[ Vec<i8> ]> > = Rc::new(RefCell::new((0..1).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_471: Value<Box<[ Vec<i8> ]> > = Rc::new(RefCell::new((0..1).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_467: Value<Box<[ CxxVector<Vec<i8>> ]> > = Rc::new(RefCell::new((0..4).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_466: Value<CxxVector<CxxVector<Vec<i8>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_466,
                CxxVector::construct(
                    __tmp_466.as_pointer(),
                    (((Rc::new(RefCell::new(CxxInitializerList::new(
                        temporary!(__tmp_467, {
                            CxxVector::construct(
                                __tmp_467.as_pointer().decay().offset(0),
                                (((Rc::new(RefCell::new(CxxInitializerList::new(
                                    temporary!(
                                        __tmp_468 = Rc::new(RefCell::new(Box::<[_]>::from([{
                                            let mut __bytes =
                                                (Ptr::<i8>::from_string_literal(b"b")).to_c_bytes();
                                            __bytes.push(0);
                                            __bytes
                                        },])))
                                    )
                                    .decay(),
                                    1,
                                ))))
                                .as_pointer())
                                .bind_parameter_object(),),
                            );
                            CxxVector::construct(
                                __tmp_467.as_pointer().decay().offset(1),
                                (((Rc::new(RefCell::new(CxxInitializerList::new(
                                    temporary!(
                                        __tmp_469 = Rc::new(RefCell::new(Box::<[_]>::from([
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
                                    .decay(),
                                    2,
                                ))))
                                .as_pointer())
                                .bind_parameter_object(),),
                            );
                            CxxVector::construct(
                                __tmp_467.as_pointer().decay().offset(2),
                                (((Rc::new(RefCell::new(CxxInitializerList::new(
                                    temporary!(
                                        __tmp_470 = Rc::new(RefCell::new(Box::<[_]>::from([{
                                            let mut __bytes =
                                                (Ptr::<i8>::from_string_literal(b"b")).to_c_bytes();
                                            __bytes.push(0);
                                            __bytes
                                        },])))
                                    )
                                    .decay(),
                                    1,
                                ))))
                                .as_pointer())
                                .bind_parameter_object(),),
                            );
                            CxxVector::construct(
                                __tmp_467.as_pointer().decay().offset(3),
                                (((Rc::new(RefCell::new(CxxInitializerList::new(
                                    temporary!(
                                        __tmp_471 = Rc::new(RefCell::new(Box::<[_]>::from([{
                                            let mut __bytes =
                                                (Ptr::<i8>::from_string_literal(b"a")).to_c_bytes();
                                            __bytes.push(0);
                                            __bytes
                                        },])))
                                    )
                                    .decay(),
                                    1,
                                ))))
                                .as_pointer())
                                .bind_parameter_object(),),
                            );
                        })
                        .decay(),
                        4
                    ))))
                    .as_pointer())
                    .bind_parameter_object(),)
                )
            );
            run_54(ParameterObject::bind(__tmp_466.as_pointer()))
        }
    };
    {
        temporary!(__tmp_473: Value<Box<[ (Value<Vec<i8>>, Value<i32>) ]> > = Rc::new(RefCell::new((0..4).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_472: Value<CxxVector<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_472,
                CxxVector::construct(
                    __tmp_472.as_pointer(),
                    (((Rc::new(RefCell::new(CxxInitializerList::new(
                        temporary!(
                            __tmp_473 = Rc::new(RefCell::new(Box::<[_]>::from([
                                (
                                    Rc::new(RefCell::new({
                                        let mut __bytes =
                                            (Ptr::<i8>::from_string_literal(b"b")).to_c_bytes();
                                        __bytes.push(0);
                                        __bytes
                                    })),
                                    Rc::new(RefCell::new(1))
                                ),
                                (
                                    Rc::new(RefCell::new({
                                        let mut __bytes =
                                            (Ptr::<i8>::from_string_literal(b"a")).to_c_bytes();
                                        __bytes.push(0);
                                        __bytes
                                    })),
                                    Rc::new(RefCell::new(9))
                                ),
                                (
                                    Rc::new(RefCell::new({
                                        let mut __bytes =
                                            (Ptr::<i8>::from_string_literal(b"b")).to_c_bytes();
                                        __bytes.push(0);
                                        __bytes
                                    })),
                                    Rc::new(RefCell::new(1))
                                ),
                                (
                                    Rc::new(RefCell::new({
                                        let mut __bytes =
                                            (Ptr::<i8>::from_string_literal(b"a")).to_c_bytes();
                                        __bytes.push(0);
                                        __bytes
                                    })),
                                    Rc::new(RefCell::new(2))
                                ),
                            ])))
                        )
                        .decay(),
                        4
                    ))))
                    .as_pointer())
                    .bind_parameter_object(),)
                )
            );
            run_58(ParameterObject::bind(__tmp_472.as_pointer()))
        }
    };
    {
        temporary!(__tmp_475: Value<Box<[ (Value<i32>, Value<Vec<i8>>) ]> > = Rc::new(RefCell::new((0..4).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_474: Value<CxxVector<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_474,
                CxxVector::construct(
                    __tmp_474.as_pointer(),
                    (((Rc::new(RefCell::new(CxxInitializerList::new(
                        temporary!(
                            __tmp_475 = Rc::new(RefCell::new(Box::<[_]>::from([
                                (
                                    Rc::new(RefCell::new(2)),
                                    Rc::new(RefCell::new({
                                        let mut __bytes =
                                            (Ptr::<i8>::from_string_literal(b"x")).to_c_bytes();
                                        __bytes.push(0);
                                        __bytes
                                    }))
                                ),
                                (
                                    Rc::new(RefCell::new(1)),
                                    Rc::new(RefCell::new({
                                        let mut __bytes =
                                            (Ptr::<i8>::from_string_literal(b"z")).to_c_bytes();
                                        __bytes.push(0);
                                        __bytes
                                    }))
                                ),
                                (
                                    Rc::new(RefCell::new(2)),
                                    Rc::new(RefCell::new({
                                        let mut __bytes =
                                            (Ptr::<i8>::from_string_literal(b"x")).to_c_bytes();
                                        __bytes.push(0);
                                        __bytes
                                    }))
                                ),
                                (
                                    Rc::new(RefCell::new(1)),
                                    Rc::new(RefCell::new({
                                        let mut __bytes =
                                            (Ptr::<i8>::from_string_literal(b"y")).to_c_bytes();
                                        __bytes.push(0);
                                        __bytes
                                    }))
                                ),
                            ])))
                        )
                        .decay(),
                        4
                    ))))
                    .as_pointer())
                    .bind_parameter_object(),)
                )
            );
            run_62(ParameterObject::bind(__tmp_474.as_pointer()))
        }
    };
    {
        temporary!(__tmp_477: Value<Box<[ Box<[Vec<i8>]> ]> > = Rc::new(RefCell::new((0..4).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_476: Value<CxxVector<Box<[Vec<i8>]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_476,
                CxxVector::construct(
                    __tmp_476.as_pointer(),
                    (((Rc::new(RefCell::new(CxxInitializerList::new(
                        temporary!(
                            __tmp_477 = Rc::new(RefCell::new(Box::<[_]>::from([
                                Box::<[Vec<i8>]>::from([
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
                                ]),
                                Box::<[Vec<i8>]>::from([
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
                                ]),
                                Box::<[Vec<i8>]>::from([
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
                                ]),
                                Box::<[Vec<i8>]>::from([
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
                                ]),
                            ])))
                        )
                        .decay(),
                        4
                    ))))
                    .as_pointer())
                    .bind_parameter_object(),)
                )
            );
            run_66(ParameterObject::bind(__tmp_476.as_pointer()))
        }
    };
    {
        temporary!(__tmp_478: Value<CxxVector<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_478,
                CxxVector::construct(
                    __tmp_478.as_pointer(),
                    (((Rc::new(RefCell::new(CxxInitializerList::new(
                        (Rc::new(RefCell::new(Box::<[_]>::from([
                            Box::<[i32]>::from([2, 1,]),
                            Box::<[i32]>::from([1, 2,]),
                            Box::<[i32]>::from([2, 1,]),
                            Box::<[i32]>::from([0, 5,]),
                        ]))))
                        .decay(),
                        4
                    ))))
                    .as_pointer())
                    .bind_parameter_object(),)
                )
            );
            run_70(ParameterObject::bind(__tmp_478.as_pointer()))
        }
    };
    {
        temporary!(__tmp_481: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_482: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_483: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_484: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_480: Value<Box<[ std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ ]> > = Rc::new(RefCell::new((0..4).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_479: Value<CxxVector<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_479, CxxVector::construct( __tmp_479.as_pointer() , (((Rc::new(RefCell::new(CxxInitializerList::new( temporary!(__tmp_480, { std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::constructor_3_1(__tmp_480.as_pointer().decay().offset(0), Ptr::<i8 >::from_string_literal(b"b" ) , RvalueRef::bind(temporary!(__tmp_481 = Rc::new(RefCell::new(1 ))) )) ;
std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::constructor_3_1(__tmp_480.as_pointer().decay().offset(1), Ptr::<i8 >::from_string_literal(b"a" ) , RvalueRef::bind(temporary!(__tmp_482 = Rc::new(RefCell::new(9 ))) )) ;
std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::constructor_3_1(__tmp_480.as_pointer().decay().offset(2), Ptr::<i8 >::from_string_literal(b"b" ) , RvalueRef::bind(temporary!(__tmp_483 = Rc::new(RefCell::new(1 ))) )) ;
std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::constructor_3_1(__tmp_480.as_pointer().decay().offset(3), Ptr::<i8 >::from_string_literal(b"a" ) , RvalueRef::bind(temporary!(__tmp_484 = Rc::new(RefCell::new(2 ))) )) ;
} ).decay()  , 4) ))).as_pointer()).bind_parameter_object(),)) );
            run_74(ParameterObject::bind(__tmp_479.as_pointer()))
        }
    };
    {
        temporary!(__tmp_488: Value<Box<[ Vec<i8> ]> > = Rc::new(RefCell::new((0..1).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_487: Value<CxxInitializerList<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_489: Value<CxxAllocator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_491: Value<Box<[ Vec<i8> ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_490: Value<CxxInitializerList<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_492: Value<CxxAllocator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_494: Value<Box<[ Vec<i8> ]> > = Rc::new(RefCell::new((0..1).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_493: Value<CxxInitializerList<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_495: Value<CxxAllocator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_497: Value<Box<[ Vec<i8> ]> > = Rc::new(RefCell::new((0..1).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_496: Value<CxxInitializerList<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_498: Value<CxxAllocator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_486: Value<Box<[ std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ ]> > = Rc::new(RefCell::new((0..4).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_485: Value<CxxVector<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_485, CxxVector::construct( __tmp_485.as_pointer() , (((Rc::new(RefCell::new(CxxInitializerList::new( temporary!(__tmp_486, { std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_6(__tmp_486.as_pointer().decay().offset(0), ParameterObject::bind(temporary!(__tmp_487 = Rc::new(RefCell::new(CxxInitializerList::new( temporary!(__tmp_488 = Rc::new(RefCell::new(Box::<[_]>::from( [ {let mut __bytes = (Ptr::<i8 >::from_string_literal(b"b" ) ).to_c_bytes(); __bytes.push(0); __bytes} , ] ) ))).decay()  , 1) )))) , LvalueRef::bind(temporary!(__tmp_489 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) )) ;
std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_6(__tmp_486.as_pointer().decay().offset(1), ParameterObject::bind(temporary!(__tmp_490 = Rc::new(RefCell::new(CxxInitializerList::new( temporary!(__tmp_491 = Rc::new(RefCell::new(Box::<[_]>::from( [ {let mut __bytes = (Ptr::<i8 >::from_string_literal(b"a" ) ).to_c_bytes(); __bytes.push(0); __bytes} , {let mut __bytes = (Ptr::<i8 >::from_string_literal(b"c" ) ).to_c_bytes(); __bytes.push(0); __bytes} , ] ) ))).decay()  , 2) )))) , LvalueRef::bind(temporary!(__tmp_492 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) )) ;
std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_6(__tmp_486.as_pointer().decay().offset(2), ParameterObject::bind(temporary!(__tmp_493 = Rc::new(RefCell::new(CxxInitializerList::new( temporary!(__tmp_494 = Rc::new(RefCell::new(Box::<[_]>::from( [ {let mut __bytes = (Ptr::<i8 >::from_string_literal(b"b" ) ).to_c_bytes(); __bytes.push(0); __bytes} , ] ) ))).decay()  , 1) )))) , LvalueRef::bind(temporary!(__tmp_495 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) )) ;
std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_6(__tmp_486.as_pointer().decay().offset(3), ParameterObject::bind(temporary!(__tmp_496 = Rc::new(RefCell::new(CxxInitializerList::new( temporary!(__tmp_497 = Rc::new(RefCell::new(Box::<[_]>::from( [ {let mut __bytes = (Ptr::<i8 >::from_string_literal(b"a" ) ).to_c_bytes(); __bytes.push(0); __bytes} , ] ) ))).decay()  , 1) )))) , LvalueRef::bind(temporary!(__tmp_498 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) )) ;
} ).decay()  , 4) ))).as_pointer()).bind_parameter_object(),)) );
            run_78(ParameterObject::bind(__tmp_485.as_pointer()))
        }
    };
    {
        temporary!(__tmp_502: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_501: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_503: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_505: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..1).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_504: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_506: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_508: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_507: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_509: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_500: Value<Box<[ std_list_int__std_allocator_int__ ]> > = Rc::new(RefCell::new((0..4).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_499: Value<CxxVector<std_list_int__std_allocator_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_499,
                CxxVector::construct(
                    __tmp_499.as_pointer(),
                    (((Rc::new(RefCell::new(CxxInitializerList::new(
                        temporary!(__tmp_500, {
                            std_list_int__std_allocator_int__::constructor_6(
                                __tmp_500.as_pointer().decay().offset(0),
                                ParameterObject::bind(temporary!(
                                    __tmp_501 = Rc::new(RefCell::new(CxxInitializerList::new(
                                        temporary!(
                                            __tmp_502 =
                                                Rc::new(RefCell::new(Box::<[_]>::from([3, 1,])))
                                        )
                                        .decay(),
                                        2
                                    )))
                                )),
                                LvalueRef::bind(temporary!(
                                    __tmp_503 = Rc::new(RefCell::new(CxxAllocator::zero_init()))
                                )),
                            );
                            std_list_int__std_allocator_int__::constructor_6(
                                __tmp_500.as_pointer().decay().offset(1),
                                ParameterObject::bind(temporary!(
                                    __tmp_504 = Rc::new(RefCell::new(CxxInitializerList::new(
                                        temporary!(
                                            __tmp_505 =
                                                Rc::new(RefCell::new(Box::<[_]>::from([2,])))
                                        )
                                        .decay(),
                                        1
                                    )))
                                )),
                                LvalueRef::bind(temporary!(
                                    __tmp_506 = Rc::new(RefCell::new(CxxAllocator::zero_init()))
                                )),
                            );
                            std_list_int__std_allocator_int__::constructor_6(
                                __tmp_500.as_pointer().decay().offset(2),
                                ParameterObject::bind(temporary!(
                                    __tmp_507 = Rc::new(RefCell::new(CxxInitializerList::new(
                                        temporary!(
                                            __tmp_508 =
                                                Rc::new(RefCell::new(Box::<[_]>::from([3, 1,])))
                                        )
                                        .decay(),
                                        2
                                    )))
                                )),
                                LvalueRef::bind(temporary!(
                                    __tmp_509 = Rc::new(RefCell::new(CxxAllocator::zero_init()))
                                )),
                            );
                            std_list_int__std_allocator_int__::constructor_1(
                                __tmp_500.as_pointer().decay().offset(3),
                            );
                        })
                        .decay(),
                        4
                    ))))
                    .as_pointer())
                    .bind_parameter_object(),)
                )
            );
            run_82(ParameterObject::bind(__tmp_499.as_pointer()))
        }
    };
    {
        temporary!(__tmp_512: Value<Box<[ (Value<Vec<i8>>, Value<Vec<i8>>) ]> > = Rc::new(RefCell::new((0..1).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_513: Value<Box<[ (Value<Vec<i8>>, Value<Vec<i8>>) ]> > = Rc::new(RefCell::new((0..1).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_514: Value<Box<[ (Value<Vec<i8>>, Value<Vec<i8>>) ]> > = Rc::new(RefCell::new((0..1).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_511: Value<Box<[ CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)> ]> > = Rc::new(RefCell::new((0..4).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_510: Value<CxxVector<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_510,
                CxxVector::construct(
                    __tmp_510.as_pointer(),
                    (((Rc::new(RefCell::new(CxxInitializerList::new(
                        temporary!(__tmp_511, {
                            CxxVector::construct(
                                __tmp_511.as_pointer().decay().offset(0),
                                (((Rc::new(RefCell::new(CxxInitializerList::new(
                                    temporary!(
                                        __tmp_512 = Rc::new(RefCell::new(Box::<[_]>::from([(
                                            Rc::new(RefCell::new({
                                                let mut __bytes =
                                                    (Ptr::<i8>::from_string_literal(b"b"))
                                                        .to_c_bytes();
                                                __bytes.push(0);
                                                __bytes
                                            })),
                                            Rc::new(RefCell::new({
                                                let mut __bytes =
                                                    (Ptr::<i8>::from_string_literal(b"c"))
                                                        .to_c_bytes();
                                                __bytes.push(0);
                                                __bytes
                                            }))
                                        ),])))
                                    )
                                    .decay(),
                                    1,
                                ))))
                                .as_pointer())
                                .bind_parameter_object(),),
                            );
                            CxxVector::construct(
                                __tmp_511.as_pointer().decay().offset(1),
                                (((Rc::new(RefCell::new(CxxInitializerList::new(
                                    temporary!(
                                        __tmp_513 = Rc::new(RefCell::new(Box::<[_]>::from([(
                                            Rc::new(RefCell::new({
                                                let mut __bytes =
                                                    (Ptr::<i8>::from_string_literal(b"a"))
                                                        .to_c_bytes();
                                                __bytes.push(0);
                                                __bytes
                                            })),
                                            Rc::new(RefCell::new({
                                                let mut __bytes =
                                                    (Ptr::<i8>::from_string_literal(b"c"))
                                                        .to_c_bytes();
                                                __bytes.push(0);
                                                __bytes
                                            }))
                                        ),])))
                                    )
                                    .decay(),
                                    1,
                                ))))
                                .as_pointer())
                                .bind_parameter_object(),),
                            );
                            CxxVector::construct(
                                __tmp_511.as_pointer().decay().offset(2),
                                (((Rc::new(RefCell::new(CxxInitializerList::new(
                                    temporary!(
                                        __tmp_514 = Rc::new(RefCell::new(Box::<[_]>::from([(
                                            Rc::new(RefCell::new({
                                                let mut __bytes =
                                                    (Ptr::<i8>::from_string_literal(b"b"))
                                                        .to_c_bytes();
                                                __bytes.push(0);
                                                __bytes
                                            })),
                                            Rc::new(RefCell::new({
                                                let mut __bytes =
                                                    (Ptr::<i8>::from_string_literal(b"c"))
                                                        .to_c_bytes();
                                                __bytes.push(0);
                                                __bytes
                                            }))
                                        ),])))
                                    )
                                    .decay(),
                                    1,
                                ))))
                                .as_pointer())
                                .bind_parameter_object(),),
                            );
                            CxxVector::construct(__tmp_511.as_pointer().decay().offset(3), ());
                        })
                        .decay(),
                        4
                    ))))
                    .as_pointer())
                    .bind_parameter_object(),)
                )
            );
            run_86(ParameterObject::bind(__tmp_510.as_pointer()))
        }
    };
    0
}
pub fn advance_by_90(
    it: LvalueRef<RandomAccessIterator<CxxVector<i32>>>,
    mut n: i64,
    _a2: RandomAccessIteratorTag,
) {
    let it = it.as_pointer();
    let _a2: Value<RandomAccessIteratorTag> = Rc::new(RefCell::new(_a2));
    {
        let __n: Value<isize> = Rc::new(RefCell::new(n as isize));
        AdditionAssignment::addition_assignment(
            ((it).clone()).bind_lvalue(),
            __n.as_pointer().bind_lvalue_const(),
        )
        .as_pointer()
    };
}
pub fn advance_by_91(
    it: LvalueRef<RandomAccessIterator<CxxVector<Vec<i8>>>>,
    mut n: i64,
    _a2: RandomAccessIteratorTag,
) {
    let it = it.as_pointer();
    let _a2: Value<RandomAccessIteratorTag> = Rc::new(RefCell::new(_a2));
    {
        let __n: Value<isize> = Rc::new(RefCell::new(n as isize));
        AdditionAssignment::addition_assignment(
            ((it).clone()).bind_lvalue(),
            __n.as_pointer().bind_lvalue_const(),
        )
        .as_pointer()
    };
}
pub fn advance_by_92(
    it: LvalueRef<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)>>,
    mut n: i64,
    _a2: RandomAccessIteratorTag,
) {
    let it = it.as_pointer();
    let _a2: Value<RandomAccessIteratorTag> = Rc::new(RefCell::new(_a2));
    {
        let __n: Value<isize> = Rc::new(RefCell::new(n as isize));
        AdditionAssignment::addition_assignment(
            ((it).clone()).bind_lvalue(),
            __n.as_pointer().bind_lvalue_const(),
        )
        .as_pointer()
    };
}
pub fn advance_by_93(
    it: LvalueRef<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)>>,
    mut n: i64,
    _a2: RandomAccessIteratorTag,
) {
    let it = it.as_pointer();
    let _a2: Value<RandomAccessIteratorTag> = Rc::new(RefCell::new(_a2));
    {
        let __n: Value<isize> = Rc::new(RefCell::new(n as isize));
        AdditionAssignment::addition_assignment(
            ((it).clone()).bind_lvalue(),
            __n.as_pointer().bind_lvalue_const(),
        )
        .as_pointer()
    };
}
pub fn advance_by_94(
    it: LvalueRef<RandomAccessIterator<Box<[Vec<i8>]>>>,
    mut n: i64,
    _a2: RandomAccessIteratorTag,
) {
    let it = it.as_pointer();
    let _a2: Value<RandomAccessIteratorTag> = Rc::new(RefCell::new(_a2));
    {
        let __n: Value<isize> = Rc::new(RefCell::new(n as isize));
        AdditionAssignment::addition_assignment(
            ((it).clone()).bind_lvalue(),
            __n.as_pointer().bind_lvalue_const(),
        )
        .as_pointer()
    };
}
pub fn advance_by_95(
    it: LvalueRef<RandomAccessIterator<Box<[i32]>>>,
    mut n: i64,
    _a2: RandomAccessIteratorTag,
) {
    let it = it.as_pointer();
    let _a2: Value<RandomAccessIteratorTag> = Rc::new(RefCell::new(_a2));
    {
        let __n: Value<isize> = Rc::new(RefCell::new(n as isize));
        AdditionAssignment::addition_assignment(
            ((it).clone()).bind_lvalue(),
            __n.as_pointer().bind_lvalue_const(),
        )
        .as_pointer()
    };
}
pub fn advance_by_96(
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
        let __n: Value<isize> = Rc::new(RefCell::new(n as isize));
        AdditionAssignment::addition_assignment(
            ((it).clone()).bind_lvalue(),
            __n.as_pointer().bind_lvalue_const(),
        )
        .as_pointer()
    };
}
pub fn advance_by_97(
    it: LvalueRef<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
    mut n: i64,
    _a2: RandomAccessIteratorTag,
) {
    let it = it.as_pointer();
    let _a2: Value<RandomAccessIteratorTag> = Rc::new(RefCell::new(_a2));
    {
        let __n: Value<isize> = Rc::new(RefCell::new(n as isize));
        AdditionAssignment::addition_assignment(
            ((it).clone()).bind_lvalue(),
            __n.as_pointer().bind_lvalue_const(),
        )
        .as_pointer()
    };
}
pub fn advance_by_98(
    it: LvalueRef<RandomAccessIterator<std_list_int__std_allocator_int__>>,
    mut n: i64,
    _a2: RandomAccessIteratorTag,
) {
    let it = it.as_pointer();
    let _a2: Value<RandomAccessIteratorTag> = Rc::new(RefCell::new(_a2));
    {
        let __n: Value<isize> = Rc::new(RefCell::new(n as isize));
        AdditionAssignment::addition_assignment(
            ((it).clone()).bind_lvalue(),
            __n.as_pointer().bind_lvalue_const(),
        )
        .as_pointer()
    };
}
pub fn advance_by_99(
    it: LvalueRef<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>>>,
    mut n: i64,
    _a2: RandomAccessIteratorTag,
) {
    let it = it.as_pointer();
    let _a2: Value<RandomAccessIteratorTag> = Rc::new(RefCell::new(_a2));
    {
        let __n: Value<isize> = Rc::new(RefCell::new(n as isize));
        AdditionAssignment::addition_assignment(
            ((it).clone()).bind_lvalue(),
            __n.as_pointer().bind_lvalue_const(),
        )
        .as_pointer()
    };
}
pub fn advance_100(it: LvalueRef<RandomAccessIterator<CxxVector<i32>>>, mut n: i64) {
    let it = it.as_pointer();
    {
        advance_by_90(LvalueRef::bind((it).clone()), n, RandomAccessIteratorTag)
    };
}
pub fn advance_101(it: LvalueRef<RandomAccessIterator<CxxVector<Vec<i8>>>>, mut n: i64) {
    let it = it.as_pointer();
    {
        advance_by_91(LvalueRef::bind((it).clone()), n, RandomAccessIteratorTag)
    };
}
pub fn advance_102(it: LvalueRef<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)>>, mut n: i64) {
    let it = it.as_pointer();
    {
        advance_by_92(LvalueRef::bind((it).clone()), n, RandomAccessIteratorTag)
    };
}
pub fn advance_103(it: LvalueRef<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)>>, mut n: i64) {
    let it = it.as_pointer();
    {
        advance_by_93(LvalueRef::bind((it).clone()), n, RandomAccessIteratorTag)
    };
}
pub fn advance_104(it: LvalueRef<RandomAccessIterator<Box<[Vec<i8>]>>>, mut n: i64) {
    let it = it.as_pointer();
    {
        advance_by_94(LvalueRef::bind((it).clone()), n, RandomAccessIteratorTag)
    };
}
pub fn advance_105(it: LvalueRef<RandomAccessIterator<Box<[i32]>>>, mut n: i64) {
    let it = it.as_pointer();
    {
        advance_by_95(LvalueRef::bind((it).clone()), n, RandomAccessIteratorTag)
    };
}
pub fn advance_106(
    it: LvalueRef<
        RandomAccessIterator<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >,
    >,
    mut n: i64,
) {
    let it = it.as_pointer();
    {
        advance_by_96(LvalueRef::bind((it).clone()), n, RandomAccessIteratorTag)
    };
}
pub fn advance_107(
    it: LvalueRef<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
    mut n: i64,
) {
    let it = it.as_pointer();
    {
        advance_by_97(LvalueRef::bind((it).clone()), n, RandomAccessIteratorTag)
    };
}
pub fn advance_108(
    it: LvalueRef<RandomAccessIterator<std_list_int__std_allocator_int__>>,
    mut n: i64,
) {
    let it = it.as_pointer();
    {
        advance_by_98(LvalueRef::bind((it).clone()), n, RandomAccessIteratorTag)
    };
}
pub fn advance_109(
    it: LvalueRef<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>>>,
    mut n: i64,
) {
    let it = it.as_pointer();
    {
        advance_by_99(LvalueRef::bind((it).clone()), n, RandomAccessIteratorTag)
    };
}
pub fn distance_between_110(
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
pub fn distance_between_111(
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
pub fn distance_between_112(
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
pub fn distance_between_113(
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
pub fn distance_between_114(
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
pub fn distance_between_115(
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
pub fn distance_between_116(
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
pub fn distance_between_117(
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
pub fn distance_between_118(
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
pub fn distance_between_119(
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
pub fn distance_120(
    first: ParameterObject<RandomAccessIterator<CxxVector<i32>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<i32>>>,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    {
        temporary!(__tmp_515: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_516: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return {
            temporary!(
                __tmp_515,
                Constructor::construct(
                    __tmp_515.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_516,
                Constructor::construct(
                    __tmp_516.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            distance_between_110(
                ParameterObject::bind(__tmp_515.as_pointer()),
                ParameterObject::bind(__tmp_516.as_pointer()),
                RandomAccessIteratorTag,
            )
        };
    };
}
pub fn distance_121(
    first: ParameterObject<RandomAccessIterator<CxxVector<Vec<i8>>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<Vec<i8>>>>,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    {
        temporary!(__tmp_517: Value<RandomAccessIterator<CxxVector<Vec<i8>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_518: Value<RandomAccessIterator<CxxVector<Vec<i8>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return {
            temporary!(
                __tmp_517,
                Constructor::construct(
                    __tmp_517.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_518,
                Constructor::construct(
                    __tmp_518.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            distance_between_111(
                ParameterObject::bind(__tmp_517.as_pointer()),
                ParameterObject::bind(__tmp_518.as_pointer()),
                RandomAccessIteratorTag,
            )
        };
    };
}
pub fn distance_122(
    first: ParameterObject<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)>>,
    last: ParameterObject<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)>>,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    {
        temporary!(__tmp_519: Value<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_520: Value<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return {
            temporary!(
                __tmp_519,
                Constructor::construct(
                    __tmp_519.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_520,
                Constructor::construct(
                    __tmp_520.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            distance_between_112(
                ParameterObject::bind(__tmp_519.as_pointer()),
                ParameterObject::bind(__tmp_520.as_pointer()),
                RandomAccessIteratorTag,
            )
        };
    };
}
pub fn distance_123(
    first: ParameterObject<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)>>,
    last: ParameterObject<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)>>,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    {
        temporary!(__tmp_521: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_522: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return {
            temporary!(
                __tmp_521,
                Constructor::construct(
                    __tmp_521.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_522,
                Constructor::construct(
                    __tmp_522.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            distance_between_113(
                ParameterObject::bind(__tmp_521.as_pointer()),
                ParameterObject::bind(__tmp_522.as_pointer()),
                RandomAccessIteratorTag,
            )
        };
    };
}
pub fn distance_124(
    first: ParameterObject<RandomAccessIterator<Box<[Vec<i8>]>>>,
    last: ParameterObject<RandomAccessIterator<Box<[Vec<i8>]>>>,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    {
        temporary!(__tmp_523: Value<RandomAccessIterator<Box<[Vec<i8>]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_524: Value<RandomAccessIterator<Box<[Vec<i8>]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return {
            temporary!(
                __tmp_523,
                Constructor::construct(
                    __tmp_523.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_524,
                Constructor::construct(
                    __tmp_524.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            distance_between_114(
                ParameterObject::bind(__tmp_523.as_pointer()),
                ParameterObject::bind(__tmp_524.as_pointer()),
                RandomAccessIteratorTag,
            )
        };
    };
}
pub fn distance_125(
    first: ParameterObject<RandomAccessIterator<Box<[i32]>>>,
    last: ParameterObject<RandomAccessIterator<Box<[i32]>>>,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    {
        temporary!(__tmp_525: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_526: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return {
            temporary!(
                __tmp_525,
                Constructor::construct(
                    __tmp_525.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_526,
                Constructor::construct(
                    __tmp_526.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            distance_between_115(
                ParameterObject::bind(__tmp_525.as_pointer()),
                ParameterObject::bind(__tmp_526.as_pointer()),
                RandomAccessIteratorTag,
            )
        };
    };
}
pub fn distance_126(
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
        temporary!(__tmp_527: Value<RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_528: Value<RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return {
            temporary!(
                __tmp_527,
                Constructor::construct(
                    __tmp_527.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_528,
                Constructor::construct(
                    __tmp_528.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            distance_between_116(
                ParameterObject::bind(__tmp_527.as_pointer()),
                ParameterObject::bind(__tmp_528.as_pointer()),
                RandomAccessIteratorTag,
            )
        };
    };
}
pub fn distance_127(
    first : ParameterObject<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
    last : ParameterObject<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    {
        temporary!(__tmp_529: Value<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_530: Value<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return {
            temporary!(
                __tmp_529,
                Constructor::construct(
                    __tmp_529.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_530,
                Constructor::construct(
                    __tmp_530.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            distance_between_117(
                ParameterObject::bind(__tmp_529.as_pointer()),
                ParameterObject::bind(__tmp_530.as_pointer()),
                RandomAccessIteratorTag,
            )
        };
    };
}
pub fn distance_128(
    first: ParameterObject<RandomAccessIterator<std_list_int__std_allocator_int__>>,
    last: ParameterObject<RandomAccessIterator<std_list_int__std_allocator_int__>>,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    {
        temporary!(__tmp_531: Value<RandomAccessIterator<std_list_int__std_allocator_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_532: Value<RandomAccessIterator<std_list_int__std_allocator_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return {
            temporary!(
                __tmp_531,
                Constructor::construct(
                    __tmp_531.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_532,
                Constructor::construct(
                    __tmp_532.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            distance_between_118(
                ParameterObject::bind(__tmp_531.as_pointer()),
                ParameterObject::bind(__tmp_532.as_pointer()),
                RandomAccessIteratorTag,
            )
        };
    };
}
pub fn distance_129(
    first: ParameterObject<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>>>,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    {
        temporary!(__tmp_533: Value<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_534: Value<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return {
            temporary!(
                __tmp_533,
                Constructor::construct(
                    __tmp_533.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_534,
                Constructor::construct(
                    __tmp_534.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            distance_between_119(
                ParameterObject::bind(__tmp_533.as_pointer()),
                ParameterObject::bind(__tmp_534.as_pointer()),
                RandomAccessIteratorTag,
            )
        };
    };
}
pub fn count_51(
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
pub fn count_55(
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
pub fn count_59(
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
pub fn count_63(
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
pub fn count_67(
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
pub fn count_71(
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
pub fn count_75(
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
            if {
                operator_eq_11(
                    LvalueRef::bind(
                        (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                            .as_pointer(),
                    ),
                    LvalueRef::bind((value).clone()),
                )
            } {
                n.prefix_inc();
            }
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    return n;
}
pub fn count_79(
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
            if {
                operator_eq_45(
                    LvalueRef::bind(
                        (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                            .as_pointer(),
                    ),
                    LvalueRef::bind((value).clone()),
                )
            } {
                n.prefix_inc();
            }
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    return n;
}
pub fn count_83(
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
            if {
                operator_eq_48(
                    LvalueRef::bind(
                        (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                            .as_pointer(),
                    ),
                    LvalueRef::bind((value).clone()),
                )
            } {
                n.prefix_inc();
            }
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    return n;
}
pub fn count_87(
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
pub fn lower_bound_130(
    __return: Ptr<RandomAccessIterator<CxxVector<i32>>>,
    first: ParameterObject<RandomAccessIterator<CxxVector<i32>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<i32>>>,
    value: LvalueRef<Const<CxxVector<i32>>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    let mut n: isize = {
        temporary!(__tmp_535: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_536: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_535,
                Constructor::construct(
                    __tmp_535.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_536,
                Constructor::construct(
                    __tmp_536.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            distance_120(
                ParameterObject::bind(__tmp_535.as_pointer()),
                ParameterObject::bind(__tmp_536.as_pointer()),
            )
        }
    };
    'loop_: while n > 0_isize {
        let mut half: isize = n / 2_isize;
        object!(middle, RandomAccessIterator<CxxVector<i32>>, |middle| {
            Constructor::construct(middle.clone(), (((first).clone()).bind_lvalue_const(),))
        });
        {
            advance_100(LvalueRef::bind(middle.as_pointer()), half as i64)
        };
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
            n -= half + 1_isize;
        } else {
            n = half;
        }
    }
    Constructor::construct(__return.clone(), (((first).clone()).bind_rvalue(),));
    return;
}
pub fn lower_bound_131(
    __return: Ptr<RandomAccessIterator<CxxVector<Vec<i8>>>>,
    first: ParameterObject<RandomAccessIterator<CxxVector<Vec<i8>>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<Vec<i8>>>>,
    value: LvalueRef<Const<CxxVector<Vec<i8>>>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    let mut n: isize = {
        temporary!(__tmp_537: Value<RandomAccessIterator<CxxVector<Vec<i8>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_538: Value<RandomAccessIterator<CxxVector<Vec<i8>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_537,
                Constructor::construct(
                    __tmp_537.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_538,
                Constructor::construct(
                    __tmp_538.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            distance_121(
                ParameterObject::bind(__tmp_537.as_pointer()),
                ParameterObject::bind(__tmp_538.as_pointer()),
            )
        }
    };
    'loop_: while n > 0_isize {
        let mut half: isize = n / 2_isize;
        object!(middle, RandomAccessIterator<CxxVector<Vec<i8>>>, |middle| {
            Constructor::construct(middle.clone(), (((first).clone()).bind_lvalue_const(),))
        });
        {
            advance_101(LvalueRef::bind(middle.as_pointer()), half as i64)
        };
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
            n -= half + 1_isize;
        } else {
            n = half;
        }
    }
    Constructor::construct(__return.clone(), (((first).clone()).bind_rvalue(),));
    return;
}
pub fn lower_bound_132(
    __return: Ptr<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)>>,
    first: ParameterObject<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)>>,
    last: ParameterObject<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)>>,
    value: LvalueRef<Const<(Value<Vec<i8>>, Value<i32>)>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    let mut n: isize = {
        temporary!(__tmp_539: Value<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_540: Value<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_539,
                Constructor::construct(
                    __tmp_539.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_540,
                Constructor::construct(
                    __tmp_540.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            distance_122(
                ParameterObject::bind(__tmp_539.as_pointer()),
                ParameterObject::bind(__tmp_540.as_pointer()),
            )
        }
    };
    'loop_: while n > 0_isize {
        let mut half: isize = n / 2_isize;
        object!(
            middle,
            RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)>,
            |middle| Constructor::construct(
                middle.clone(),
                (((first).clone()).bind_lvalue_const(),)
            )
        );
        {
            advance_102(LvalueRef::bind(middle.as_pointer()), half as i64)
        };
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
            n -= half + 1_isize;
        } else {
            n = half;
        }
    }
    Constructor::construct(__return.clone(), (((first).clone()).bind_rvalue(),));
    return;
}
pub fn lower_bound_133(
    __return: Ptr<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)>>,
    first: ParameterObject<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)>>,
    last: ParameterObject<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)>>,
    value: LvalueRef<Const<(Value<i32>, Value<Vec<i8>>)>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    let mut n: isize = {
        temporary!(__tmp_541: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_542: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_541,
                Constructor::construct(
                    __tmp_541.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_542,
                Constructor::construct(
                    __tmp_542.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            distance_123(
                ParameterObject::bind(__tmp_541.as_pointer()),
                ParameterObject::bind(__tmp_542.as_pointer()),
            )
        }
    };
    'loop_: while n > 0_isize {
        let mut half: isize = n / 2_isize;
        object!(
            middle,
            RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)>,
            |middle| Constructor::construct(
                middle.clone(),
                (((first).clone()).bind_lvalue_const(),)
            )
        );
        {
            advance_103(LvalueRef::bind(middle.as_pointer()), half as i64)
        };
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
            n -= half + 1_isize;
        } else {
            n = half;
        }
    }
    Constructor::construct(__return.clone(), (((first).clone()).bind_rvalue(),));
    return;
}
pub fn lower_bound_134(
    __return: Ptr<RandomAccessIterator<Box<[Vec<i8>]>>>,
    first: ParameterObject<RandomAccessIterator<Box<[Vec<i8>]>>>,
    last: ParameterObject<RandomAccessIterator<Box<[Vec<i8>]>>>,
    value: LvalueRef<Const<Box<[Vec<i8>]>>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    let mut n: isize = {
        temporary!(__tmp_543: Value<RandomAccessIterator<Box<[Vec<i8>]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_544: Value<RandomAccessIterator<Box<[Vec<i8>]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_543,
                Constructor::construct(
                    __tmp_543.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_544,
                Constructor::construct(
                    __tmp_544.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            distance_124(
                ParameterObject::bind(__tmp_543.as_pointer()),
                ParameterObject::bind(__tmp_544.as_pointer()),
            )
        }
    };
    'loop_: while n > 0_isize {
        let mut half: isize = n / 2_isize;
        object!(middle, RandomAccessIterator<Box<[Vec<i8>]>>, |middle| {
            Constructor::construct(middle.clone(), (((first).clone()).bind_lvalue_const(),))
        });
        {
            advance_104(LvalueRef::bind(middle.as_pointer()), half as i64)
        };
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
            n -= half + 1_isize;
        } else {
            n = half;
        }
    }
    Constructor::construct(__return.clone(), (((first).clone()).bind_rvalue(),));
    return;
}
pub fn lower_bound_135(
    __return: Ptr<RandomAccessIterator<Box<[i32]>>>,
    first: ParameterObject<RandomAccessIterator<Box<[i32]>>>,
    last: ParameterObject<RandomAccessIterator<Box<[i32]>>>,
    value: LvalueRef<Const<Box<[i32]>>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    let mut n: isize = {
        temporary!(__tmp_545: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_546: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_545,
                Constructor::construct(
                    __tmp_545.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_546,
                Constructor::construct(
                    __tmp_546.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            distance_125(
                ParameterObject::bind(__tmp_545.as_pointer()),
                ParameterObject::bind(__tmp_546.as_pointer()),
            )
        }
    };
    'loop_: while n > 0_isize {
        let mut half: isize = n / 2_isize;
        object!(middle, RandomAccessIterator<Box<[i32]>>, |middle| {
            Constructor::construct(middle.clone(), (((first).clone()).bind_lvalue_const(),))
        });
        {
            advance_105(LvalueRef::bind(middle.as_pointer()), half as i64)
        };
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
            n -= half + 1_isize;
        } else {
            n = half;
        }
    }
    Constructor::construct(__return.clone(), (((first).clone()).bind_rvalue(),));
    return;
}
pub fn lower_bound_136(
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
        temporary!(__tmp_547: Value<RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_548: Value<RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_547,
                Constructor::construct(
                    __tmp_547.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_548,
                Constructor::construct(
                    __tmp_548.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            distance_126(
                ParameterObject::bind(__tmp_547.as_pointer()),
                ParameterObject::bind(__tmp_548.as_pointer()),
            )
        }
    };
    'loop_: while n > 0_isize {
        let mut half: isize = n / 2_isize;
        object!(
            middle,
            RandomAccessIterator<
                std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
            >,
            |middle| Constructor::construct(
                middle.clone(),
                (((first).clone()).bind_lvalue_const(),)
            )
        );
        {
            advance_106(LvalueRef::bind(middle.as_pointer()), half as i64)
        };
        if libcc2rs::is_lt({
            operator_cmp_17(
                LvalueRef::bind(
                    (Indirection::indirection((middle.as_pointer()).bind_lvalue_const()))
                        .as_pointer(),
                ),
                LvalueRef::bind((value).clone()),
            )
        }) {
            PrefixIncrement::prefix_increment((middle.as_pointer()).bind_lvalue()).as_pointer();
            CopyAssignable::copy_assign(
                ((first).clone()).bind_lvalue(),
                (middle.as_pointer()).bind_lvalue_const(),
            )
            .as_pointer();
            n -= half + 1_isize;
        } else {
            n = half;
        }
    }
    Constructor::construct(__return.clone(), (((first).clone()).bind_rvalue(),));
    return;
}
pub fn lower_bound_137(
    __return: Ptr< RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
    first : ParameterObject<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
    last : ParameterObject<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
    value: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    let mut n: isize = {
        temporary!(__tmp_549: Value<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_550: Value<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_549,
                Constructor::construct(
                    __tmp_549.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_550,
                Constructor::construct(
                    __tmp_550.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            distance_127(
                ParameterObject::bind(__tmp_549.as_pointer()),
                ParameterObject::bind(__tmp_550.as_pointer()),
            )
        }
    };
    'loop_: while n > 0_isize {
        let mut half: isize = n / 2_isize;
        object!(middle,  RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____>  , |middle| Constructor::construct( middle.clone() , (((first ).clone()).bind_lvalue_const(),)) );
        {
            advance_107(LvalueRef::bind(middle.as_pointer()), half as i64)
        };
        if libcc2rs::is_lt({
            operator_cmp_46(
                LvalueRef::bind(
                    (Indirection::indirection((middle.as_pointer()).bind_lvalue_const()))
                        .as_pointer(),
                ),
                LvalueRef::bind((value).clone()),
            )
        }) {
            PrefixIncrement::prefix_increment((middle.as_pointer()).bind_lvalue()).as_pointer();
            CopyAssignable::copy_assign(
                ((first).clone()).bind_lvalue(),
                (middle.as_pointer()).bind_lvalue_const(),
            )
            .as_pointer();
            n -= half + 1_isize;
        } else {
            n = half;
        }
    }
    Constructor::construct(__return.clone(), (((first).clone()).bind_rvalue(),));
    return;
}
pub fn lower_bound_138(
    __return: Ptr<RandomAccessIterator<std_list_int__std_allocator_int__>>,
    first: ParameterObject<RandomAccessIterator<std_list_int__std_allocator_int__>>,
    last: ParameterObject<RandomAccessIterator<std_list_int__std_allocator_int__>>,
    value: LvalueRef<Const<std_list_int__std_allocator_int__>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    let mut n: isize = {
        temporary!(__tmp_551: Value<RandomAccessIterator<std_list_int__std_allocator_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_552: Value<RandomAccessIterator<std_list_int__std_allocator_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_551,
                Constructor::construct(
                    __tmp_551.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_552,
                Constructor::construct(
                    __tmp_552.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            distance_128(
                ParameterObject::bind(__tmp_551.as_pointer()),
                ParameterObject::bind(__tmp_552.as_pointer()),
            )
        }
    };
    'loop_: while n > 0_isize {
        let mut half: isize = n / 2_isize;
        object!(
            middle,
            RandomAccessIterator<std_list_int__std_allocator_int__>,
            |middle| Constructor::construct(
                middle.clone(),
                (((first).clone()).bind_lvalue_const(),)
            )
        );
        {
            advance_108(LvalueRef::bind(middle.as_pointer()), half as i64)
        };
        if libcc2rs::is_lt({
            operator_cmp_49(
                LvalueRef::bind(
                    (Indirection::indirection((middle.as_pointer()).bind_lvalue_const()))
                        .as_pointer(),
                ),
                LvalueRef::bind((value).clone()),
            )
        }) {
            PrefixIncrement::prefix_increment((middle.as_pointer()).bind_lvalue()).as_pointer();
            CopyAssignable::copy_assign(
                ((first).clone()).bind_lvalue(),
                (middle.as_pointer()).bind_lvalue_const(),
            )
            .as_pointer();
            n -= half + 1_isize;
        } else {
            n = half;
        }
    }
    Constructor::construct(__return.clone(), (((first).clone()).bind_rvalue(),));
    return;
}
pub fn lower_bound_139(
    __return: Ptr<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>>>,
    first: ParameterObject<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>>>,
    value: LvalueRef<Const<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    let mut n: isize = {
        temporary!(__tmp_553: Value<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_554: Value<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_553,
                Constructor::construct(
                    __tmp_553.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_554,
                Constructor::construct(
                    __tmp_554.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            distance_129(
                ParameterObject::bind(__tmp_553.as_pointer()),
                ParameterObject::bind(__tmp_554.as_pointer()),
            )
        }
    };
    'loop_: while n > 0_isize {
        let mut half: isize = n / 2_isize;
        object!(
            middle,
            RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>>,
            |middle| Constructor::construct(
                middle.clone(),
                (((first).clone()).bind_lvalue_const(),)
            )
        );
        {
            advance_109(LvalueRef::bind(middle.as_pointer()), half as i64)
        };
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
            n -= half + 1_isize;
        } else {
            n = half;
        }
    }
    Constructor::construct(__return.clone(), (((first).clone()).bind_rvalue(),));
    return;
}
pub fn binary_search_53(
    first: ParameterObject<RandomAccessIterator<CxxVector<i32>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<i32>>>,
    value: LvalueRef<Const<CxxVector<i32>>>,
) -> bool {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    object!(it, RandomAccessIterator<CxxVector<i32>>, |it| {
        temporary!(__tmp_555: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_556: Value<RandomAccessIterator<CxxVector<i32>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_555,
                Constructor::construct(
                    __tmp_555.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_556,
                Constructor::construct(
                    __tmp_556.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            lower_bound_130(
                it.clone(),
                ParameterObject::bind(__tmp_555.as_pointer()),
                ParameterObject::bind(__tmp_556.as_pointer()),
                LvalueRef::bind((value).clone()),
            )
        }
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
pub fn binary_search_57(
    first: ParameterObject<RandomAccessIterator<CxxVector<Vec<i8>>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<Vec<i8>>>>,
    value: LvalueRef<Const<CxxVector<Vec<i8>>>>,
) -> bool {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    object!(it, RandomAccessIterator<CxxVector<Vec<i8>>>, |it| {
        temporary!(__tmp_557: Value<RandomAccessIterator<CxxVector<Vec<i8>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_558: Value<RandomAccessIterator<CxxVector<Vec<i8>>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_557,
                Constructor::construct(
                    __tmp_557.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_558,
                Constructor::construct(
                    __tmp_558.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            lower_bound_131(
                it.clone(),
                ParameterObject::bind(__tmp_557.as_pointer()),
                ParameterObject::bind(__tmp_558.as_pointer()),
                LvalueRef::bind((value).clone()),
            )
        }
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
pub fn binary_search_61(
    first: ParameterObject<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)>>,
    last: ParameterObject<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)>>,
    value: LvalueRef<Const<(Value<Vec<i8>>, Value<i32>)>>,
) -> bool {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    object!(
        it,
        RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)>,
        |it| {
            temporary!(__tmp_559: Value<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_560: Value<RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_559,
                    Constructor::construct(
                        __tmp_559.as_pointer(),
                        (((first).clone()).bind_lvalue_const(),)
                    )
                );
                temporary!(
                    __tmp_560,
                    Constructor::construct(
                        __tmp_560.as_pointer(),
                        (((last).clone()).bind_lvalue_const(),)
                    )
                );
                lower_bound_132(
                    it.clone(),
                    ParameterObject::bind(__tmp_559.as_pointer()),
                    ParameterObject::bind(__tmp_560.as_pointer()),
                    LvalueRef::bind((value).clone()),
                )
            }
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
pub fn binary_search_65(
    first: ParameterObject<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)>>,
    last: ParameterObject<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)>>,
    value: LvalueRef<Const<(Value<i32>, Value<Vec<i8>>)>>,
) -> bool {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    object!(
        it,
        RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)>,
        |it| {
            temporary!(__tmp_561: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_562: Value<RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_561,
                    Constructor::construct(
                        __tmp_561.as_pointer(),
                        (((first).clone()).bind_lvalue_const(),)
                    )
                );
                temporary!(
                    __tmp_562,
                    Constructor::construct(
                        __tmp_562.as_pointer(),
                        (((last).clone()).bind_lvalue_const(),)
                    )
                );
                lower_bound_133(
                    it.clone(),
                    ParameterObject::bind(__tmp_561.as_pointer()),
                    ParameterObject::bind(__tmp_562.as_pointer()),
                    LvalueRef::bind((value).clone()),
                )
            }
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
pub fn binary_search_69(
    first: ParameterObject<RandomAccessIterator<Box<[Vec<i8>]>>>,
    last: ParameterObject<RandomAccessIterator<Box<[Vec<i8>]>>>,
    value: LvalueRef<Const<Box<[Vec<i8>]>>>,
) -> bool {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    object!(it, RandomAccessIterator<Box<[Vec<i8>]>>, |it| {
        temporary!(__tmp_563: Value<RandomAccessIterator<Box<[Vec<i8>]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_564: Value<RandomAccessIterator<Box<[Vec<i8>]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_563,
                Constructor::construct(
                    __tmp_563.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_564,
                Constructor::construct(
                    __tmp_564.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            lower_bound_134(
                it.clone(),
                ParameterObject::bind(__tmp_563.as_pointer()),
                ParameterObject::bind(__tmp_564.as_pointer()),
                LvalueRef::bind((value).clone()),
            )
        }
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
pub fn binary_search_73(
    first: ParameterObject<RandomAccessIterator<Box<[i32]>>>,
    last: ParameterObject<RandomAccessIterator<Box<[i32]>>>,
    value: LvalueRef<Const<Box<[i32]>>>,
) -> bool {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    object!(it, RandomAccessIterator<Box<[i32]>>, |it| {
        temporary!(__tmp_565: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_566: Value<RandomAccessIterator<Box<[i32]>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_565,
                Constructor::construct(
                    __tmp_565.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_566,
                Constructor::construct(
                    __tmp_566.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            lower_bound_135(
                it.clone(),
                ParameterObject::bind(__tmp_565.as_pointer()),
                ParameterObject::bind(__tmp_566.as_pointer()),
                LvalueRef::bind((value).clone()),
            )
        }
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
pub fn binary_search_77(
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
        RandomAccessIterator<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >,
        |it| {
            temporary!(__tmp_567: Value<RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_568: Value<RandomAccessIterator<std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_567,
                    Constructor::construct(
                        __tmp_567.as_pointer(),
                        (((first).clone()).bind_lvalue_const(),)
                    )
                );
                temporary!(
                    __tmp_568,
                    Constructor::construct(
                        __tmp_568.as_pointer(),
                        (((last).clone()).bind_lvalue_const(),)
                    )
                );
                lower_bound_136(
                    it.clone(),
                    ParameterObject::bind(__tmp_567.as_pointer()),
                    ParameterObject::bind(__tmp_568.as_pointer()),
                    LvalueRef::bind((value).clone()),
                )
            }
        }
    );
    return (NotEqualComparable::is_not_equal(
        (it.as_pointer()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    )) && (!(libcc2rs::is_lt({
        operator_cmp_17(
            LvalueRef::bind((value).clone()),
            LvalueRef::bind(
                (Indirection::indirection((it.as_pointer()).bind_lvalue_const())).as_pointer(),
            ),
        )
    })));
}
pub fn binary_search_81(
    first : ParameterObject<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
    last : ParameterObject<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> >,
    value: LvalueRef<Const<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >>,
) -> bool {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    object!(it,  RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____>  , |it| { temporary!(__tmp_569: Value<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_570: Value<RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_569, Constructor::construct( __tmp_569.as_pointer() , (((first ).clone()).bind_lvalue_const(),)) ); temporary!(__tmp_570, Constructor::construct( __tmp_570.as_pointer() , (((last ).clone()).bind_lvalue_const(),)) ); lower_bound_137 ( it.clone() , ParameterObject::bind(__tmp_569.as_pointer()) , ParameterObject::bind(__tmp_570.as_pointer()) , LvalueRef ::bind ( (value ).clone() ) , ) }    });
    return (NotEqualComparable::is_not_equal(
        (it.as_pointer()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    )) && (!(libcc2rs::is_lt({
        operator_cmp_46(
            LvalueRef::bind((value).clone()),
            LvalueRef::bind(
                (Indirection::indirection((it.as_pointer()).bind_lvalue_const())).as_pointer(),
            ),
        )
    })));
}
pub fn binary_search_85(
    first: ParameterObject<RandomAccessIterator<std_list_int__std_allocator_int__>>,
    last: ParameterObject<RandomAccessIterator<std_list_int__std_allocator_int__>>,
    value: LvalueRef<Const<std_list_int__std_allocator_int__>>,
) -> bool {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    object!(
        it,
        RandomAccessIterator<std_list_int__std_allocator_int__>,
        |it| {
            temporary!(__tmp_571: Value<RandomAccessIterator<std_list_int__std_allocator_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_572: Value<RandomAccessIterator<std_list_int__std_allocator_int__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_571,
                    Constructor::construct(
                        __tmp_571.as_pointer(),
                        (((first).clone()).bind_lvalue_const(),)
                    )
                );
                temporary!(
                    __tmp_572,
                    Constructor::construct(
                        __tmp_572.as_pointer(),
                        (((last).clone()).bind_lvalue_const(),)
                    )
                );
                lower_bound_138(
                    it.clone(),
                    ParameterObject::bind(__tmp_571.as_pointer()),
                    ParameterObject::bind(__tmp_572.as_pointer()),
                    LvalueRef::bind((value).clone()),
                )
            }
        }
    );
    return (NotEqualComparable::is_not_equal(
        (it.as_pointer()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    )) && (!(libcc2rs::is_lt({
        operator_cmp_49(
            LvalueRef::bind((value).clone()),
            LvalueRef::bind(
                (Indirection::indirection((it.as_pointer()).bind_lvalue_const())).as_pointer(),
            ),
        )
    })));
}
pub fn binary_search_89(
    first: ParameterObject<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>>>,
    last: ParameterObject<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>>>,
    value: LvalueRef<Const<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>>>,
) -> bool {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let value = value.const_cast();
    object!(
        it,
        RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>>,
        |it| {
            temporary!(__tmp_573: Value<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_574: Value<RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_573,
                    Constructor::construct(
                        __tmp_573.as_pointer(),
                        (((first).clone()).bind_lvalue_const(),)
                    )
                );
                temporary!(
                    __tmp_574,
                    Constructor::construct(
                        __tmp_574.as_pointer(),
                        (((last).clone()).bind_lvalue_const(),)
                    )
                );
                lower_bound_139(
                    it.clone(),
                    ParameterObject::bind(__tmp_573.as_pointer()),
                    ParameterObject::bind(__tmp_574.as_pointer()),
                    LvalueRef::bind((value).clone()),
                )
            }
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
pub fn min_element_52(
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
        Constructor::construct(__return.clone(), (((last).clone()).bind_rvalue(),));
        return;
    }
    object!(result, RandomAccessIterator<CxxVector<i32>>, |result| {
        Constructor::construct(result.clone(), (((first).clone()).bind_lvalue_const(),))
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
    Constructor::construct(__return.clone(), ((result.as_pointer()).bind_rvalue(),));
    return;
}
pub fn min_element_56(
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
        Constructor::construct(__return.clone(), (((last).clone()).bind_rvalue(),));
        return;
    }
    object!(result, RandomAccessIterator<CxxVector<Vec<i8>>>, |result| {
        Constructor::construct(result.clone(), (((first).clone()).bind_lvalue_const(),))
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
    Constructor::construct(__return.clone(), ((result.as_pointer()).bind_rvalue(),));
    return;
}
pub fn min_element_60(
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
        Constructor::construct(__return.clone(), (((last).clone()).bind_rvalue(),));
        return;
    }
    object!(
        result,
        RandomAccessIterator<(Value<Vec<i8>>, Value<i32>)>,
        |result| Constructor::construct(result.clone(), (((first).clone()).bind_lvalue_const(),))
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
    Constructor::construct(__return.clone(), ((result.as_pointer()).bind_rvalue(),));
    return;
}
pub fn min_element_64(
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
        Constructor::construct(__return.clone(), (((last).clone()).bind_rvalue(),));
        return;
    }
    object!(
        result,
        RandomAccessIterator<(Value<i32>, Value<Vec<i8>>)>,
        |result| Constructor::construct(result.clone(), (((first).clone()).bind_lvalue_const(),))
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
    Constructor::construct(__return.clone(), ((result.as_pointer()).bind_rvalue(),));
    return;
}
pub fn min_element_68(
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
        Constructor::construct(__return.clone(), (((last).clone()).bind_rvalue(),));
        return;
    }
    object!(result, RandomAccessIterator<Box<[Vec<i8>]>>, |result| {
        Constructor::construct(result.clone(), (((first).clone()).bind_lvalue_const(),))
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
    Constructor::construct(__return.clone(), ((result.as_pointer()).bind_rvalue(),));
    return;
}
pub fn min_element_72(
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
        Constructor::construct(__return.clone(), (((last).clone()).bind_rvalue(),));
        return;
    }
    object!(result, RandomAccessIterator<Box<[i32]>>, |result| {
        Constructor::construct(result.clone(), (((first).clone()).bind_lvalue_const(),))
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
    Constructor::construct(__return.clone(), ((result.as_pointer()).bind_rvalue(),));
    return;
}
pub fn min_element_76(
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
        Constructor::construct(__return.clone(), (((last).clone()).bind_rvalue(),));
        return;
    }
    object!(
        result,
        RandomAccessIterator<
            std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_,
        >,
        |result| Constructor::construct(result.clone(), (((first).clone()).bind_lvalue_const(),))
    );
    PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if libcc2rs::is_lt({
                operator_cmp_17(
                    LvalueRef::bind(
                        (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                            .as_pointer(),
                    ),
                    LvalueRef::bind(
                        (Indirection::indirection((result.as_pointer()).bind_lvalue_const()))
                            .as_pointer(),
                    ),
                )
            }) {
                CopyAssignable::copy_assign(
                    (result.as_pointer()).bind_lvalue(),
                    ((first).clone()).bind_lvalue_const(),
                )
                .as_pointer();
            }
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    Constructor::construct(__return.clone(), ((result.as_pointer()).bind_rvalue(),));
    return;
}
pub fn min_element_80(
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
        Constructor::construct(__return.clone(), (((last).clone()).bind_rvalue(),));
        return;
    }
    object!(result,  RandomAccessIterator<std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____>  , |result| Constructor::construct( result.clone() , (((first ).clone()).bind_lvalue_const(),)) );
    PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if libcc2rs::is_lt({
                operator_cmp_46(
                    LvalueRef::bind(
                        (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                            .as_pointer(),
                    ),
                    LvalueRef::bind(
                        (Indirection::indirection((result.as_pointer()).bind_lvalue_const()))
                            .as_pointer(),
                    ),
                )
            }) {
                CopyAssignable::copy_assign(
                    (result.as_pointer()).bind_lvalue(),
                    ((first).clone()).bind_lvalue_const(),
                )
                .as_pointer();
            }
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    Constructor::construct(__return.clone(), ((result.as_pointer()).bind_rvalue(),));
    return;
}
pub fn min_element_84(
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
        Constructor::construct(__return.clone(), (((last).clone()).bind_rvalue(),));
        return;
    }
    object!(
        result,
        RandomAccessIterator<std_list_int__std_allocator_int__>,
        |result| Constructor::construct(result.clone(), (((first).clone()).bind_lvalue_const(),))
    );
    PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if libcc2rs::is_lt({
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
            }) {
                CopyAssignable::copy_assign(
                    (result.as_pointer()).bind_lvalue(),
                    ((first).clone()).bind_lvalue_const(),
                )
                .as_pointer();
            }
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    Constructor::construct(__return.clone(), ((result.as_pointer()).bind_rvalue(),));
    return;
}
pub fn min_element_88(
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
        Constructor::construct(__return.clone(), (((last).clone()).bind_rvalue(),));
        return;
    }
    object!(
        result,
        RandomAccessIterator<CxxVector<(Value<Vec<i8>>, Value<Vec<i8>>)>>,
        |result| Constructor::construct(result.clone(), (((first).clone()).bind_lvalue_const(),))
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
    Constructor::construct(__return.clone(), ((result.as_pointer()).bind_rvalue(),));
    return;
}
pub fn pair_compare_140(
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
pub fn pair_operator_Spaceship_141(
    a: LvalueRef<Const<(Value<Vec<i8>>, Value<Vec<i8>>)>>,
    b: LvalueRef<Const<(Value<Vec<i8>>, Value<Vec<i8>>)>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    let order: Value<libcc2rs::StrongOrdering> = Rc::new(RefCell::new({
        pair_compare_140(
            LvalueRef::bind({ (*a.upgrade().deref()).0.as_pointer() }),
            LvalueRef::bind({ (*b.upgrade().deref()).0.as_pointer() }),
        )
    }));
    return if !(libcc2rs::is_eq({ *order.borrow() })) {
        *order.borrow()
    } else {
        {
            pair_compare_140(
                LvalueRef::bind({ (*a.upgrade().deref()).1.as_pointer() }),
                LvalueRef::bind({ (*b.upgrade().deref()).1.as_pointer() }),
            )
        }
    };
}
impl Cpp17EqualityComparable<Self, LvalueRef<Self>, LvalueRef<Const<Self>>>
    for std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_
{
    type EqualResult = bool;
    fn equal(__return: Ptr<bool>, a: LvalueRef<Self>, b: LvalueRef<Const<Self>>) {
        let a = a.as_pointer();
        let b = b.const_cast();
        __return
            .write({ operator_eq_11(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) });
    }
}
impl LessThanComparable<Self, LvalueRef<Self>, LvalueRef<Self>>
    for std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_
{
    type Result = bool;
    fn less(__return: Ptr<bool>, a: LvalueRef<Self>, b: LvalueRef<Self>) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return.write(libcc2rs::is_lt({
            operator_cmp_17(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
        }));
    }
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_
{
    type Result = bool;
    fn less(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return.write(libcc2rs::is_lt({
            operator_cmp_17(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
        }));
    }
}
impl Cpp17EqualityComparable<Self, LvalueRef<Self>, LvalueRef<Self>>
    for std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_
{
    type EqualResult = bool;
    fn equal(__return: Ptr<bool>, a: LvalueRef<Self>, b: LvalueRef<Self>) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return
            .write({ operator_eq_11(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) });
    }
}
impl Cpp17EqualityComparable<Self , LvalueRef<Self >, LvalueRef<Const<Self >>> for std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { type EqualResult = bool ; fn equal ( __return: Ptr< bool > , a: LvalueRef<Self >, b: LvalueRef<Const<Self >>, ) { let a = a.as_pointer(); let b = b.const_cast(); __return .write (   { operator_eq_45 ( LvalueRef ::bind ( (a ).clone() ) , LvalueRef ::bind ( (b ).clone() ) , ) }   ) ;
} }
impl LessThanComparable<Self , LvalueRef<Self >, LvalueRef<Self >> for std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { type Result = bool ; fn less ( __return: Ptr< bool > , a: LvalueRef<Self >, b: LvalueRef<Self >, ) { let a = a.as_pointer(); let b = b.as_pointer(); __return .write ( libcc2rs::is_lt(   { operator_cmp_46 ( LvalueRef ::bind ( (a ).clone() ) , LvalueRef ::bind ( (b ).clone() ) , ) }    ) ) ;
} }
impl LessThanComparable<Self , LvalueRef<Const<Self >>, LvalueRef<Const<Self >>> for std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { type Result = bool ; fn less ( __return: Ptr< bool > , a: LvalueRef<Const<Self >>, b: LvalueRef<Const<Self >>, ) { let a = a.const_cast(); let b = b.const_cast(); __return .write ( libcc2rs::is_lt(   { operator_cmp_46 ( LvalueRef ::bind ( (a ).clone() ) , LvalueRef ::bind ( (b ).clone() ) , ) }    ) ) ;
} }
impl Cpp17EqualityComparable<Self , LvalueRef<Self >, LvalueRef<Self >> for std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { type EqualResult = bool ; fn equal ( __return: Ptr< bool > , a: LvalueRef<Self >, b: LvalueRef<Self >, ) { let a = a.as_pointer(); let b = b.as_pointer(); __return .write (   { operator_eq_45 ( LvalueRef ::bind ( (a ).clone() ) , LvalueRef ::bind ( (b ).clone() ) , ) }   ) ;
} }
impl Cpp17EqualityComparable<Self, LvalueRef<Self>, LvalueRef<Const<Self>>>
    for std_list_int__std_allocator_int__
{
    type EqualResult = bool;
    fn equal(__return: Ptr<bool>, a: LvalueRef<Self>, b: LvalueRef<Const<Self>>) {
        let a = a.as_pointer();
        let b = b.const_cast();
        __return
            .write({ operator_eq_48(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) });
    }
}
impl LessThanComparable<Self, LvalueRef<Self>, LvalueRef<Self>>
    for std_list_int__std_allocator_int__
{
    type Result = bool;
    fn less(__return: Ptr<bool>, a: LvalueRef<Self>, b: LvalueRef<Self>) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return.write(libcc2rs::is_lt({
            operator_cmp_49(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
        }));
    }
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std_list_int__std_allocator_int__
{
    type Result = bool;
    fn less(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return.write(libcc2rs::is_lt({
            operator_cmp_49(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
        }));
    }
}
impl Cpp17EqualityComparable<Self, LvalueRef<Self>, LvalueRef<Self>>
    for std_list_int__std_allocator_int__
{
    type EqualResult = bool;
    fn equal(__return: Ptr<bool>, a: LvalueRef<Self>, b: LvalueRef<Self>) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        __return
            .write({ operator_eq_48(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) });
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
impl CopyAssignable for std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("std_deque_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::copy_assign is never defined") } }
impl CopyAssignable for std_list_int__std_allocator_int__ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_list_int__std_allocator_int__::copy_assign is never defined")
    }
}
impl CopyAssignable
    for std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_
{
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_tuple_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::copy_assign is never defined"
        )
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = value_1.with(|_| ());
}
