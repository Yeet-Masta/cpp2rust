#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_back_insert_iterator_std_vector_int__std_allocator_int___ {
    container_: *mut CxxVector<i32>,
}
impl std_back_insert_iterator_std_vector_int__std_allocator_int___ {
    pub unsafe fn constructor_1(this: *mut Self, container: LvalueRef<CxxVector<i32>>) {
        let container = container.as_ptr() as *mut CxxVector<i32>;
        (&raw mut (*this).container_).write(container);
    }
    pub unsafe fn operator_assign_2(
        this: LvalueRef<Self>,
        value: LvalueRef<Const<i32>>,
    ) -> LvalueRef<std_back_insert_iterator_std_vector_int__std_allocator_int___> {
        let this =
            this.as_ptr() as *mut std_back_insert_iterator_std_vector_int__std_allocator_int___;
        let value = value.as_ptr() as *const i32;
        CxxVector::push_back(((*this).container_).bind_lvalue(), *value);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_assign_3(
        this: LvalueRef<Self>,
        value: RvalueRef<i32>,
    ) -> LvalueRef<std_back_insert_iterator_std_vector_int__std_allocator_int___> {
        let this =
            this.as_ptr() as *mut std_back_insert_iterator_std_vector_int__std_allocator_int___;
        let value = value.as_ptr() as *mut i32;
        CxxVector::push_back(((*this).container_).bind_lvalue(), *value);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_back_insert_iterator_std_vector_int__std_allocator_int___> {
        let this =
            this.as_ptr() as *mut std_back_insert_iterator_std_vector_int__std_allocator_int___;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_inc_5(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_back_insert_iterator_std_vector_int__std_allocator_int___> {
        let this =
            this.as_ptr() as *mut std_back_insert_iterator_std_vector_int__std_allocator_int___;
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std_back_insert_iterator_std_vector_int__std_allocator_int___ {
    type DifferenceType = ();
    type ValueType = ();
    type Pointer = ();
    type Reference = ();
    type IteratorCategory = OutputIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_back_insert_iterator_std_basic_string_char__ {
    container_: *mut Vec<libc::c_char>,
}
impl std_back_insert_iterator_std_basic_string_char__ {
    pub unsafe fn constructor_1(this: *mut Self, container: LvalueRef<Vec<libc::c_char>>) {
        let container = container.as_ptr() as *mut Vec<libc::c_char>;
        (&raw mut (*this).container_).write(container);
    }
    pub unsafe fn operator_assign_2(
        this: LvalueRef<Self>,
        value: LvalueRef<Const<libc::c_char>>,
    ) -> LvalueRef<std_back_insert_iterator_std_basic_string_char__> {
        let this = this.as_ptr() as *mut std_back_insert_iterator_std_basic_string_char__;
        let value = value.as_ptr() as *const libc::c_char;
        {
            let mut __tmp_0 = { (*this).container_ };
            let mut __tmp_1 = { *value };
            (*__tmp_0).pop();
            (*__tmp_0).push(__tmp_1);
            (*__tmp_0).push(0)
        };
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_back_insert_iterator_std_basic_string_char__> {
        let this = this.as_ptr() as *mut std_back_insert_iterator_std_basic_string_char__;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_inc_5(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_back_insert_iterator_std_basic_string_char__> {
        let this = this.as_ptr() as *mut std_back_insert_iterator_std_basic_string_char__;
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std_back_insert_iterator_std_basic_string_char__ {
    type DifferenceType = ();
    type ValueType = ();
    type Pointer = ();
    type Reference = ();
    type IteratorCategory = OutputIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_back_insert_iterator_std_deque_std_basic_string_char___std_allocator_std_basic_string_char____
{
    container_: *mut std_deque_std_basic_string_char___std_allocator_std_basic_string_char___,
}
impl std_back_insert_iterator_std_deque_std_basic_string_char___std_allocator_std_basic_string_char____ { pub unsafe fn constructor_1(this: *mut Self, container: LvalueRef<std_deque_std_basic_string_char___std_allocator_std_basic_string_char___ >, ) { let container =  container.as_ptr() as *mut std_deque_std_basic_string_char___std_allocator_std_basic_string_char___  ; (&raw mut (*this).container_).write(  container   ); } pub unsafe fn operator_assign_3 ( this: LvalueRef<Self> , value: RvalueRef<Vec<libc::c_char> >, ) -> LvalueRef<std_back_insert_iterator_std_deque_std_basic_string_char___std_allocator_std_basic_string_char____ > { let this =  this.as_ptr() as *mut std_back_insert_iterator_std_deque_std_basic_string_char___std_allocator_std_basic_string_char____  ; let value =  value.as_ptr() as *mut Vec<libc::c_char>  ; std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::push_back_46 ( LvalueRef::bind(&raw mut ( * ( * this ) . container_ ) ) , RvalueRef ::bind ( value ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_deref ( this: LvalueRef<Self> , ) -> LvalueRef<std_back_insert_iterator_std_deque_std_basic_string_char___std_allocator_std_basic_string_char____ > { let this =  this.as_ptr() as *mut std_back_insert_iterator_std_deque_std_basic_string_char___std_allocator_std_basic_string_char____  ; return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_post_inc_6 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std_back_insert_iterator_std_deque_std_basic_string_char___std_allocator_std_basic_string_char____ { let this =  this.as_ptr() as *mut std_back_insert_iterator_std_deque_std_basic_string_char___std_allocator_std_basic_string_char____  ; return   * this   ;
} }
impl IteratorTraits for std_back_insert_iterator_std_deque_std_basic_string_char___std_allocator_std_basic_string_char____ { type DifferenceType = () ; type ValueType = () ; type Pointer = () ; type Reference = () ; type IteratorCategory = OutputIteratorTag ; }
pub unsafe fn back_inserter_0(
    container: LvalueRef<CxxVector<i32>>,
) -> std_back_insert_iterator_std_vector_int__std_allocator_int___ {
    let container = container.as_ptr() as *mut CxxVector<i32>;
    return {
        let mut __v: std_back_insert_iterator_std_vector_int__std_allocator_int___ =
            ZeroInitialization::zero_init();
        std_back_insert_iterator_std_vector_int__std_allocator_int___::constructor_1(
            &raw mut __v,
            LvalueRef::bind(container),
        );
        __v
    };
}
pub unsafe fn back_inserter_1(
    container: LvalueRef<Vec<libc::c_char>>,
) -> std_back_insert_iterator_std_basic_string_char__ {
    let container = container.as_ptr() as *mut Vec<libc::c_char>;
    return {
        let mut __v: std_back_insert_iterator_std_basic_string_char__ =
            ZeroInitialization::zero_init();
        std_back_insert_iterator_std_basic_string_char__::constructor_1(
            &raw mut __v,
            LvalueRef::bind(container),
        );
        __v
    };
}pub unsafe fn back_inserter_2 ( container: LvalueRef<std_deque_std_basic_string_char___std_allocator_std_basic_string_char___ >, ) -> std_back_insert_iterator_std_deque_std_basic_string_char___std_allocator_std_basic_string_char____{
    let container = container.as_ptr()
        as *mut std_deque_std_basic_string_char___std_allocator_std_basic_string_char___;
    return {
        let mut __v: std_back_insert_iterator_std_deque_std_basic_string_char___std_allocator_std_basic_string_char____  = ZeroInitialization::zero_init();
        std_back_insert_iterator_std_deque_std_basic_string_char___std_allocator_std_basic_string_char____::constructor_1(&raw mut __v, LvalueRef::bind(container )) ;
        __v
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_front_insert_iterator_std_list_int__std_allocator_int___ {
    container_: *mut std_list_int__std_allocator_int__,
}
impl std_front_insert_iterator_std_list_int__std_allocator_int___ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        container: LvalueRef<std_list_int__std_allocator_int__>,
    ) {
        let container = container.as_ptr() as *mut std_list_int__std_allocator_int__;
        (&raw mut (*this).container_).write(container);
    }
    pub unsafe fn operator_assign_2(
        this: LvalueRef<Self>,
        value: LvalueRef<Const<i32>>,
    ) -> LvalueRef<std_front_insert_iterator_std_list_int__std_allocator_int___> {
        let this =
            this.as_ptr() as *mut std_front_insert_iterator_std_list_int__std_allocator_int___;
        let value = value.as_ptr() as *const i32;
        std_list_int__std_allocator_int__::push_front_40(
            LvalueRef::bind(&raw mut (*(*this).container_)),
            LvalueRef::bind(value),
        );
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_front_insert_iterator_std_list_int__std_allocator_int___> {
        let this =
            this.as_ptr() as *mut std_front_insert_iterator_std_list_int__std_allocator_int___;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_inc_5(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_front_insert_iterator_std_list_int__std_allocator_int___> {
        let this =
            this.as_ptr() as *mut std_front_insert_iterator_std_list_int__std_allocator_int___;
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std_front_insert_iterator_std_list_int__std_allocator_int___ {
    type DifferenceType = ();
    type ValueType = ();
    type Pointer = ();
    type Reference = ();
    type IteratorCategory = OutputIteratorTag;
}
pub unsafe fn front_inserter_3(
    container: LvalueRef<std_list_int__std_allocator_int__>,
) -> std_front_insert_iterator_std_list_int__std_allocator_int___ {
    let container = container.as_ptr() as *mut std_list_int__std_allocator_int__;
    return {
        let mut __v: std_front_insert_iterator_std_list_int__std_allocator_int___ =
            ZeroInitialization::zero_init();
        std_front_insert_iterator_std_list_int__std_allocator_int___::constructor_1(
            &raw mut __v,
            LvalueRef::bind(container),
        );
        __v
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_insert_iterator_std_set_int__std_less_int___std_allocator_int___ {
    container_: *mut std_set_int__std_less_int___std_allocator_int__,
    position_: std___cpp2rust_tree_iterator_int__true_,
}
impl std_insert_iterator_std_set_int__std_less_int___std_allocator_int___ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        container: LvalueRef<std_set_int__std_less_int___std_allocator_int__>,
        mut position: std___cpp2rust_tree_iterator_int__true_,
    ) {
        let container = container.as_ptr() as *mut std_set_int__std_less_int___std_allocator_int__;
        (&raw mut (*this).container_).write(container);
        (&raw mut (*this).position_).write(position);
    }
    pub unsafe fn operator_assign_2(
        this: LvalueRef<Self>,
        value: LvalueRef<Const<i32>>,
    ) -> LvalueRef<std_insert_iterator_std_set_int__std_less_int___std_allocator_int___> {
        let this = this.as_ptr()
            as *mut std_insert_iterator_std_set_int__std_less_int___std_allocator_int___;
        let value = value.as_ptr() as *const i32;
        MoveAssignable::move_assign((& mut ( * this ) . position_ ).bind_lvalue(), (& mut (  { let _hint: std___cpp2rust_tree_iterator_int__true_  = ( * this ) . position_ ; std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::insert_40 ( LvalueRef::bind(&raw mut ( * ( * this ) . container_ ) . __base ) , _hint , LvalueRef ::bind ( value ) , ) }   )).bind_rvalue()).as_ptr() ;
        std___cpp2rust_tree_iterator_int__true_::operator_inc_6(LvalueRef::bind(
            &raw mut (*this).position_,
        ));
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_insert_iterator_std_set_int__std_less_int___std_allocator_int___> {
        let this = this.as_ptr()
            as *mut std_insert_iterator_std_set_int__std_less_int___std_allocator_int___;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_inc_5(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_insert_iterator_std_set_int__std_less_int___std_allocator_int___> {
        let this = this.as_ptr()
            as *mut std_insert_iterator_std_set_int__std_less_int___std_allocator_int___;
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std_insert_iterator_std_set_int__std_less_int___std_allocator_int___ {
    type DifferenceType = ();
    type ValueType = ();
    type Pointer = ();
    type Reference = ();
    type IteratorCategory = OutputIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_insert_iterator_std_vector_int__std_allocator_int___ {
    container_: *mut CxxVector<i32>,
    position_: RandomAccessIterator<i32>,
}
impl std_insert_iterator_std_vector_int__std_allocator_int___ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        container: LvalueRef<CxxVector<i32>>,
        position: ParameterObject<RandomAccessIterator<i32>>,
    ) {
        let position = position.as_ptr() as *mut RandomAccessIterator<i32>;
        let container = container.as_ptr() as *mut CxxVector<i32>;
        (&raw mut (*this).container_).write(container);
        Constructor::construct(
            &raw mut (*this).position_,
            ((position).bind_lvalue_const(),),
        );
    }
    pub unsafe fn operator_assign_2(
        this: LvalueRef<Self>,
        value: LvalueRef<Const<i32>>,
    ) -> LvalueRef<std_insert_iterator_std_vector_int__std_allocator_int___> {
        let this = this.as_ptr() as *mut std_insert_iterator_std_vector_int__std_allocator_int___;
        let value = value.as_ptr() as *const i32;
        {
            temporary!(__tmp_2: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            MoveAssignable::move_assign(
                (&mut (*this).position_).bind_lvalue(),
                (&mut (CxxVector::insert(
                    ((*this).container_).bind_lvalue(),
                    (temporary!(
                        __tmp_2,
                        Constructor::construct(
                            &raw mut __tmp_2,
                            ((&mut (*this).position_).bind_lvalue_const(),)
                        )
                    ))
                    .bind_parameter_object(),
                    *value,
                )))
                    .bind_rvalue(),
            )
            .as_ptr()
        };
        PrefixIncrement::prefix_increment((&mut (*this).position_).bind_lvalue()).as_ptr();
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_insert_iterator_std_vector_int__std_allocator_int___> {
        let this = this.as_ptr() as *mut std_insert_iterator_std_vector_int__std_allocator_int___;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_inc_5(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_insert_iterator_std_vector_int__std_allocator_int___> {
        let this = this.as_ptr() as *mut std_insert_iterator_std_vector_int__std_allocator_int___;
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std_insert_iterator_std_vector_int__std_allocator_int___ {
    type DifferenceType = ();
    type ValueType = ();
    type Pointer = ();
    type Reference = ();
    type IteratorCategory = OutputIteratorTag;
}
pub unsafe fn inserter_4(
    container: LvalueRef<std_set_int__std_less_int___std_allocator_int__>,
    mut position: std___cpp2rust_tree_iterator_int__true_,
) -> std_insert_iterator_std_set_int__std_less_int___std_allocator_int___ {
    let container = container.as_ptr() as *mut std_set_int__std_less_int___std_allocator_int__;
    return {
        let mut __v: std_insert_iterator_std_set_int__std_less_int___std_allocator_int___ =
            ZeroInitialization::zero_init();
        std_insert_iterator_std_set_int__std_less_int___std_allocator_int___::constructor_1(
            &raw mut __v,
            LvalueRef::bind(container),
            position,
        );
        __v
    };
}
pub unsafe fn inserter_5(
    container: LvalueRef<CxxVector<i32>>,
    position: ParameterObject<RandomAccessIterator<i32>>,
) -> std_insert_iterator_std_vector_int__std_allocator_int___ {
    let position = position.as_ptr() as *mut RandomAccessIterator<i32>;
    let container = container.as_ptr() as *mut CxxVector<i32>;
    {
        temporary!(__tmp_3: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        return {
            let mut __v: std_insert_iterator_std_vector_int__std_allocator_int___ =
                ZeroInitialization::zero_init();
            std_insert_iterator_std_vector_int__std_allocator_int___::constructor_1(
                &raw mut __v,
                LvalueRef::bind(container),
                ParameterObject::bind(temporary!(
                    __tmp_3,
                    Constructor::construct(&raw mut __tmp_3, ((position).bind_lvalue_const(),))
                )),
            );
            __v
        };
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_int__false__ {
    base_: std___cpp2rust_list_iterator_int__false_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_int__false__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_list_iterator_int__false__ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *mut i32;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_int__true__ {
    base_: std___cpp2rust_list_iterator_int__true_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_int__true__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_list_iterator_int__true__ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *const i32;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__ {
    base_: std___cpp2rust_tree_iterator_int__true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_int__true__ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *const i32;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char___false__ {
    base_: std___cpp2rust_deque_iterator_std_basic_string_char___false_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char___false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char___false__
{
    type DifferenceType = isize;
    type ValueType = Vec<libc::c_char>;
    type Pointer = *mut Vec<libc::c_char>;
    type Reference = LvalueRef<Vec<libc::c_char>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char___true__ {
    base_: std___cpp2rust_deque_iterator_std_basic_string_char___true_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char___true__
{
    type DifferenceType = isize;
    type ValueType = Vec<libc::c_char>;
    type Pointer = *const Vec<libc::c_char>;
    type Reference = LvalueRef<Const<Vec<libc::c_char>>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_basic_string_char___true__ {
    base_: std___cpp2rust_tree_iterator_std_basic_string_char___true_,
}
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_basic_string_char___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_tree_iterator_std_basic_string_char___true__
{
    type DifferenceType = isize;
    type ValueType = Vec<libc::c_char>;
    type Pointer = *const Vec<libc::c_char>;
    type Reference = LvalueRef<Const<Vec<libc::c_char>>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_allocator_arg_t {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_mapped {
    __empty: EmptyObject,
}
pub unsafe fn __cpp2rust_new_node_6(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: LvalueRef<Const<i32>>,
) -> *mut std___cpp2rust_list_node_int_ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
    let args = args.as_ptr() as *const i32;
    {
        return {
            let __p: *mut std___cpp2rust_list_node_int_ =
                Box::leak(Box::new(<std___cpp2rust_list_node_int_>::zero_init()));
            std___cpp2rust_list_node_int_::constructor_1_1(__p, LvalueRef::bind(args));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_7(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: LvalueRef<Const<i32>>,
) -> *mut std___cpp2rust_tree_node_int_ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
    let args = args.as_ptr() as *const i32;
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_int_ =
                Box::leak(Box::new(<std___cpp2rust_tree_node_int_>::zero_init()));
            std___cpp2rust_tree_node_int_::constructor_1_1(__p, LvalueRef::bind(args));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_8(
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    args: RvalueRef<Vec<libc::c_char>>,
) -> *mut Vec<libc::c_char> {
    let allocator = allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    let args = args.as_ptr() as *mut Vec<libc::c_char>;
    {
        return Box::leak(Box::new(std::mem::replace(&mut (*args), vec![0])))
            as *mut Vec<libc::c_char>;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_9(
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    args: LvalueRef<Const<Vec<libc::c_char>>>,
) -> *mut std___cpp2rust_tree_node_std_basic_string_char__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    let args = args.as_ptr() as *const Vec<libc::c_char>;
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_basic_string_char__ = Box::leak(Box::new(
                <std___cpp2rust_tree_node_std_basic_string_char__>::zero_init(),
            ));
            std___cpp2rust_tree_node_std_basic_string_char__::constructor_1_1(
                __p,
                LvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_10(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: RvalueRef<i32>,
) -> *mut std___cpp2rust_tree_node_int_ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
    let args = args.as_ptr() as *mut i32;
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_int_ =
                Box::leak(Box::new(<std___cpp2rust_tree_node_int_>::zero_init()));
            std___cpp2rust_tree_node_int_::constructor_1_2(__p, RvalueRef::bind(args));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_11(
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    args: RvalueRef<Vec<libc::c_char>>,
) -> *mut std___cpp2rust_tree_node_std_basic_string_char__ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    let args = args.as_ptr() as *mut Vec<libc::c_char>;
    {
        return {
            let __p: *mut std___cpp2rust_tree_node_std_basic_string_char__ = Box::leak(Box::new(
                <std___cpp2rust_tree_node_std_basic_string_char__>::zero_init(),
            ));
            std___cpp2rust_tree_node_std_basic_string_char__::constructor_1_2(
                __p,
                RvalueRef::bind(args),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_element_12(
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    args: RvalueRef<Vec<libc::c_char>>,
) -> *mut Vec<libc::c_char> {
    let allocator = allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    let args = args.as_ptr() as *mut Vec<libc::c_char>;
    {
        return __cpp2rust_new_node_8(LvalueRef::bind(allocator), RvalueRef::bind(args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_13(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    mut object: *mut std___cpp2rust_list_node_int_,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
    {
        {
            let __p = object;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_delete_14(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    mut object: *mut std___cpp2rust_tree_node_int_,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
    {
        {
            let __p = object;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_delete_15(
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    mut object: *mut Vec<libc::c_char>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    {
        {
            let __p = object;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_delete_16(
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    mut object: *mut std___cpp2rust_tree_node_std_basic_string_char__,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    {
        {
            let __p = object;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_copied_17(
    __return: *mut CxxAllocator<i32>,
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copied_18(
    __return: *mut CxxAllocator<Vec<libc::c_char>>,
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_19(
    a: LvalueRef<Const<CxxAllocator<i32>>>,
    b: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<i32>;
    let b = b.as_ptr() as *const CxxAllocator<i32>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_20(
    a: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    b: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    let b = b.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_21(
    a: LvalueRef<Const<CxxAllocator<i32>>>,
    b: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<i32>;
    let b = b.as_ptr() as *const CxxAllocator<i32>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_22(
    a: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    b: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    let b = b.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_move_allocator_23(
    allocator: LvalueRef<CxxAllocator<i32>>,
    other: LvalueRef<CxxAllocator<i32>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<i32>;
    let other = other.as_ptr() as *mut CxxAllocator<i32>;
    {}
}
pub unsafe fn __cpp2rust_move_allocator_24(
    allocator: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    other: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    let other = other.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_25(
    allocator: LvalueRef<CxxAllocator<i32>>,
    other: LvalueRef<Const<CxxAllocator<i32>>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<i32>;
    let other = other.as_ptr() as *const CxxAllocator<i32>;
    {}
}
pub unsafe fn __cpp2rust_copy_allocator_26(
    allocator: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    other: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    let other = other.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    {}
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_int_ {
    __empty: EmptyObject,
}
impl std_less_int_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<Const<i32>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_less_int_;
        let a = a.as_ptr() as *const i32;
        let b = b.as_ptr() as *const i32;
        return (*a) < (*b);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_std_basic_string_char__ {
    __empty: EmptyObject,
}
impl std_less_std_basic_string_char__ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Vec<libc::c_char>>>,
        b: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_less_std_basic_string_char__;
        let a = a.as_ptr() as *const Vec<libc::c_char>;
        let b = b.as_ptr() as *const Vec<libc::c_char>;
        return (*a).compare_chars((*b).chars()).is_lt();
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_set_int_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_key_of_set_int_ {
    pub unsafe fn key(value: LvalueRef<Const<i32>>) -> LvalueRef<Const<i32>> {
        let value = value.as_ptr() as *const i32;
        return LvalueRef::bind(value);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_key_of_set_std_basic_string_char__ {
    __empty: EmptyObject,
}
impl std___cpp2rust_key_of_set_std_basic_string_char__ {
    pub unsafe fn key(
        value: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> LvalueRef<Const<Vec<libc::c_char>>> {
        let value = value.as_ptr() as *const Vec<libc::c_char>;
        return LvalueRef::bind(value);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__ {
    pub __node_: *mut std___cpp2rust_tree_node_int_,
    pub __allocator_: *mut CxxAllocator<i32>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        other: RvalueRef<
            std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__,
        >,
    ) {
        let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__  ;
        (&raw mut (*this).__node_).write((*other).__node_);
        (&raw mut (*this).__allocator_).write((*other).__allocator_);
        (*other).__node_ = std::ptr::null_mut();
        (*other).__allocator_ = std::ptr::null_mut();
    }
    pub unsafe fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<
            std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__,
        >,
    ) {
        let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__  ;
        let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__  ;
        let mut node: *mut std___cpp2rust_tree_node_int_ = (*this).__node_;
        (*this).__node_ = (*other).__node_;
        (*other).__node_ = node;
        let mut allocator: *mut CxxAllocator<i32> = (*this).__allocator_;
        (*this).__allocator_ = (*other).__allocator_;
        (*other).__allocator_ = allocator;
    }
}
impl MoveAssignable
    for std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__
{
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<
            std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__,
        >,
    ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__>
    {
        let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__  ;
        let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__  ;
        object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__::constructor_3(RvalueRef::bind(other )));
        if (this) != (other) {
            std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl Destructible
    for std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__
{
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__  ;
        if !(((*this).__node_).is_null()) {
            {
                let _allocator: *const CxxAllocator<i32> = &(*(*this).__allocator_);
                let _object: *mut std___cpp2rust_tree_node_int_ = (*this).__node_;
                __cpp2rust_delete_14(LvalueRef::bind(_allocator), _object)
            };
        }
        {
            let __p = (*this).__allocator_;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
impl Default
    for std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__
{
    fn default() -> Self {
        unsafe {
            std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__ {
                __node_: std::ptr::null_mut(),
                __allocator_: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___
{
    pub __node_: *mut std___cpp2rust_tree_node_std_basic_string_char__,
    pub __allocator_: *mut CxxAllocator<Vec<libc::c_char>>,
}
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___  ; (&raw mut (*this).__node_).write(( * other ) . __node_ ); (&raw mut (*this).__allocator_).write(( * other ) . __allocator_ ); ( * other ) . __node_ = std::ptr::null_mut() ;
( * other ) . __allocator_ = std::ptr::null_mut() ;
} pub unsafe fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___  ; let mut node : *mut std___cpp2rust_tree_node_std_basic_string_char__ = ( * this ) . __node_ ;
;
;
( * this ) . __node_ = ( * other ) . __node_ ;
( * other ) . __node_ = node ;
let mut allocator : *mut CxxAllocator<Vec<libc::c_char>> = ( * this ) . __allocator_ ;
;
;
( * this ) . __allocator_ = ( * other ) . __allocator_ ;
( * other ) . __allocator_ = allocator ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___ > { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___  ; let other =  other.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___  ; object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___::constructor_3(RvalueRef::bind(other ))); ;
;
if   ( this ) != (   other   )   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___::swap ( LvalueRef::bind(this ) , LvalueRef ::bind ( & mut taken ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___  ; if ! ( ( ( * this ) . __node_ ).is_null() ) {   { let _allocator: *const CxxAllocator<Vec<libc::c_char>>  = & ( * ( * this ) . __allocator_ ) ; let _object: *mut std___cpp2rust_tree_node_std_basic_string_char__  = ( * this ) . __node_ ; __cpp2rust_delete_16 ( LvalueRef ::bind ( _allocator ) , _object , ) }   ;
} { let __p = ( * this ) . __allocator_ ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p)) ;
::std::mem::drop(Box::from_raw(__p)) } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___ { fn default() -> Self { unsafe { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___ { __node_ : std::ptr::null_mut() , __allocator_ : std::ptr::null_mut() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int___
{
    pub position: std___cpp2rust_tree_iterator_int__true_,
    pub inserted: bool,
    pub node: std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__,
}
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int___ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int___ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int___  ; (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int___ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_int__true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int___ { position : <std___cpp2rust_tree_iterator_int__true_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_int___int__std_allocator_int__ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_basic_string_char___true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char____ { pub position : std___cpp2rust_tree_iterator_std_basic_string_char___true_ , pub inserted : bool , pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_basic_string_char___true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char____ { pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_basic_string_char___true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char____ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_basic_string_char___true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char____  ; (&raw mut (*this).position).write(( * _a0 ) . position ); (&raw mut (*this).inserted).write(( * _a0 ) . inserted ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___::constructor_3(&raw mut (*this).node, RvalueRef::bind(& mut ( * _a0 ) . node )) ;
} pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_basic_string_char___true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char____ { fn default() -> Self { unsafe { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_basic_string_char___true___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char____ { position : <std___cpp2rust_tree_iterator_std_basic_string_char___true_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_basic_string_char____std_basic_string_char___std_allocator_std_basic_string_char___ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_deque_iterator_std_basic_string_char___false_ {
    pub __slots_: *mut *mut Vec<libc::c_char>,
    pub __mask_: usize,
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_std_basic_string_char___false_ {}
impl IteratorTraits for std___cpp2rust_deque_iterator_std_basic_string_char___false_ {
    type DifferenceType = isize;
    type ValueType = Vec<libc::c_char>;
    type Pointer = *mut Vec<libc::c_char>;
    type Reference = LvalueRef<Vec<libc::c_char>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_deque_iterator_std_basic_string_char___true_ {
    pub __slots_: *mut *mut Vec<libc::c_char>,
    pub __mask_: usize,
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_std_basic_string_char___true_ {}
impl IteratorTraits for std___cpp2rust_deque_iterator_std_basic_string_char___true_ {
    type DifferenceType = isize;
    type ValueType = Vec<libc::c_char>;
    type Pointer = *const Vec<libc::c_char>;
    type Reference = LvalueRef<Const<Vec<libc::c_char>>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_deque_std_basic_string_char___std_allocator_std_basic_string_char___ {
    slots_: *mut *mut Vec<libc::c_char>,
    capacity_: usize,
    first_: usize,
    size_: usize,
    allocator_: CxxAllocator<Vec<libc::c_char>>,
}
impl std_deque_std_basic_string_char___std_allocator_std_basic_string_char___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).slots_).write(std::ptr::null_mut());
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).first_).write(0_usize);
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).allocator_).write(CxxAllocator::zero_init());
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr()
            as *const std_deque_std_basic_string_char___std_allocator_std_basic_string_char___;
        return (*this).size_;
    }
    pub unsafe fn operator_index_37(
        this: LvalueRef<Self>,
        mut i: usize,
    ) -> LvalueRef<Vec<libc::c_char>> {
        let this = this.as_ptr()
            as *mut std_deque_std_basic_string_char___std_allocator_std_basic_string_char___;
        return LvalueRef::bind(
            &mut (*(*(*this).slots_.offset(
                ((((*this).first_).wrapping_add(i)) & (((*this).capacity_).wrapping_sub(1_usize)))
                    as isize,
            ))),
        );
    }
    pub unsafe fn back_43(this: LvalueRef<Self>) -> LvalueRef<Vec<libc::c_char>> {
        let this = this.as_ptr()
            as *mut std_deque_std_basic_string_char___std_allocator_std_basic_string_char___;
        return LvalueRef ::bind ( & mut ( * ((  { let _i: usize  = ( ( * this ) . size_ ) . wrapping_sub ( 1_usize ) ; std_deque_std_basic_string_char___std_allocator_std_basic_string_char___ :: operator_index_37 ( LvalueRef::bind(&raw mut (   * this   ) ) , _i , ) }   ).as_ptr() as *mut Vec<libc::c_char> ) ) ) ;
    }
    pub unsafe fn push_back_46(this: LvalueRef<Self>, value: RvalueRef<Vec<libc::c_char>>) {
        let this = this.as_ptr()
            as *mut std_deque_std_basic_string_char___std_allocator_std_basic_string_char___;
        let value = value.as_ptr() as *mut Vec<libc::c_char>;
        {
            let __object = this;
            let _value: *mut Vec<libc::c_char>  = std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::__new_63_class_std_basic_string_char_ ( LvalueRef::bind(this ) , RvalueRef ::bind ( value ) , ) ;
            std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::__link_back(
                LvalueRef::bind(__object),
                _value,
            )
        };
    }
    pub unsafe fn pop_front(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std_deque_std_basic_string_char___std_allocator_std_basic_string_char___;
        {
            let _value: *mut Vec<libc::c_char> = *(*this)
                .slots_
                .offset((((*this).first_) & (((*this).capacity_).wrapping_sub(1_usize))) as isize);
            std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::__delete(
                LvalueRef::bind(this),
                _value,
            )
        };
        (*this).first_.prefix_inc();
        (*this).size_.prefix_dec();
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std_deque_std_basic_string_char___std_allocator_std_basic_string_char___;
        'loop_: while ((*this).size_) > (0_usize) {
            std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::pop_front(
                LvalueRef::bind(this),
            );
        }
    }
    unsafe fn __delete(this: LvalueRef<Self>, mut value: *mut Vec<libc::c_char>) {
        let this = this.as_ptr()
            as *mut std_deque_std_basic_string_char___std_allocator_std_basic_string_char___;
        __cpp2rust_delete_15(LvalueRef::bind(&(*this).allocator_), value);
    }
    unsafe fn __reserve_one(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std_deque_std_basic_string_char___std_allocator_std_basic_string_char___;
        if ((*this).size_) < ((*this).capacity_) {
            return;
        }
        let mut capacity: usize = if ((*this).capacity_) == (0_usize) {
            8_usize
        } else {
            ((*this).capacity_).wrapping_mul(2_usize)
        };
        let mut slots: *mut *mut Vec<libc::c_char> = Box::leak(
            (0..capacity)
                .map(|_| std::ptr::null_mut())
                .collect::<Box<[*mut Vec<libc::c_char>]>>(),
        )
        .as_mut_ptr();
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < ((*this).size_) {
                'for_body: {
                    (*slots.offset((i) as isize)) = *(*this).slots_.offset(
                        ((((*this).first_).wrapping_add(i))
                            & (((*this).capacity_).wrapping_sub(1_usize)))
                            as isize,
                    );
                }
                i.prefix_inc();
            }
        }
        {
            let __p = (*this).slots_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<*mut Vec<libc::c_char>>(),
                )))
            }
        };
        (*this).slots_ = slots;
        (*this).capacity_ = capacity;
        (*this).first_ = 0_usize;
    }
    unsafe fn __link_back(this: LvalueRef<Self>, mut value: *mut Vec<libc::c_char>) {
        let this = this.as_ptr()
            as *mut std_deque_std_basic_string_char___std_allocator_std_basic_string_char___;
        std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::__reserve_one(
            LvalueRef::bind(this),
        );
        (*(*this).slots_.offset(
            ((((*this).first_).wrapping_add((*this).size_))
                & (((*this).capacity_).wrapping_sub(1_usize))) as isize,
        )) = value;
        (*this).size_.prefix_inc();
    }
    unsafe fn __new_63_class_std_basic_string_char_(
        this: LvalueRef<Self>,
        args: RvalueRef<Vec<libc::c_char>>,
    ) -> *mut Vec<libc::c_char> {
        let this = this.as_ptr()
            as *mut std_deque_std_basic_string_char___std_allocator_std_basic_string_char___;
        let args = args.as_ptr() as *mut Vec<libc::c_char>;
        return __cpp2rust_new_element_12(
            LvalueRef::bind(&(*this).allocator_),
            RvalueRef::bind(args),
        );
    }
}
impl Destructible for std_deque_std_basic_string_char___std_allocator_std_basic_string_char___ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std_deque_std_basic_string_char___std_allocator_std_basic_string_char___;
        std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::clear(
            LvalueRef::bind(this),
        );
        {
            let __p = (*this).slots_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<*mut Vec<libc::c_char>>(),
                )))
            }
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_istream_iterator_int__char__std_char_traits_char___long_ {
    stream_: *mut Stream,
    value_: i32,
}
impl std_istream_iterator_int__char__std_char_traits_char___long_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, stream: LvalueRef<Stream>) {
        let stream = stream.as_ptr() as *mut Stream;
        (&raw mut (*this).stream_).write(stream);
        (&raw mut (*this).value_).write(0_i32);
        std_istream_iterator_int__char__std_char_traits_char___long_::__read(LvalueRef::bind(this));
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this =
            this.as_ptr() as *const std_istream_iterator_int__char__std_char_traits_char___long_;
        return LvalueRef::bind(&(*this).value_);
    }
    pub unsafe fn operator_inc_5(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_istream_iterator_int__char__std_char_traits_char___long_> {
        let this =
            this.as_ptr() as *mut std_istream_iterator_int__char__std_char_traits_char___long_;
        std_istream_iterator_int__char__std_char_traits_char___long_::__read(LvalueRef::bind(this));
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_6(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std_istream_iterator_int__char__std_char_traits_char___long_ {
        let this =
            this.as_ptr() as *mut std_istream_iterator_int__char__std_char_traits_char___long_;
        let mut old: std_istream_iterator_int__char__std_char_traits_char___long_ = *this;
        std_istream_iterator_int__char__std_char_traits_char___long_::__read(LvalueRef::bind(this));
        return old;
    }
    pub unsafe fn __equal(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_istream_iterator_int__char__std_char_traits_char___long_>>,
    ) -> bool {
        let this =
            this.as_ptr() as *const std_istream_iterator_int__char__std_char_traits_char___long_;
        let other =
            other.as_ptr() as *const std_istream_iterator_int__char__std_char_traits_char___long_;
        return ((*this).stream_) == ((*other).stream_);
    }
    unsafe fn __read(this: LvalueRef<Self>) {
        let this =
            this.as_ptr() as *mut std_istream_iterator_int__char__std_char_traits_char___long_;
        if (!(((*this).stream_).is_null()))
            && ((*{
                (*(*this).stream_).extract(&mut (*this).value_);
                &mut (*(*this).stream_)
            })
            .is_failed())
        {
            (*this).stream_ = ::std::ptr::null_mut();
        }
    }
}
impl IteratorTraits for std_istream_iterator_int__char__std_char_traits_char___long_ {
    type DifferenceType = i64;
    type ValueType = i32;
    type Pointer = *const i32;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = InputIteratorTag;
}
impl Default for std_istream_iterator_int__char__std_char_traits_char___long_ {
    fn default() -> Self {
        unsafe {
            std_istream_iterator_int__char__std_char_traits_char___long_ {
                stream_: ::std::ptr::null_mut(),
                value_: 0_i32,
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_istream_iterator_std_basic_string_char___char__std_char_traits_char___long_ {
    stream_: *mut Stream,
    value_: Vec<libc::c_char>,
}
impl std_istream_iterator_std_basic_string_char___char__std_char_traits_char___long_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).stream_).write(::std::ptr::null_mut());
        (&raw mut (*this).value_).write(vec![0]);
    }
    pub unsafe fn constructor_2(this: *mut Self, stream: LvalueRef<Stream>) {
        let stream = stream.as_ptr() as *mut Stream;
        (&raw mut (*this).stream_).write(stream);
        (&raw mut (*this).value_).write(vec![0]);
        std_istream_iterator_std_basic_string_char___char__std_char_traits_char___long_::__read(
            LvalueRef::bind(this),
        );
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<Vec<libc::c_char>>> {
        let this =  this.as_ptr() as *const std_istream_iterator_std_basic_string_char___char__std_char_traits_char___long_  ;
        return LvalueRef::bind(&(*this).value_);
    }
    pub unsafe fn operator_inc_5(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_istream_iterator_std_basic_string_char___char__std_char_traits_char___long_>
    {
        let this = this.as_ptr()
            as *mut std_istream_iterator_std_basic_string_char___char__std_char_traits_char___long_;
        std_istream_iterator_std_basic_string_char___char__std_char_traits_char___long_::__read(
            LvalueRef::bind(this),
        );
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn __equal(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<
            Const<std_istream_iterator_std_basic_string_char___char__std_char_traits_char___long_>,
        >,
    ) -> bool {
        let this =  this.as_ptr() as *const std_istream_iterator_std_basic_string_char___char__std_char_traits_char___long_  ;
        let other =  other.as_ptr() as *const std_istream_iterator_std_basic_string_char___char__std_char_traits_char___long_  ;
        return ((*this).stream_) == ((*other).stream_);
    }
    unsafe fn __read(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std_istream_iterator_std_basic_string_char___char__std_char_traits_char___long_;
        if (!(((*this).stream_).is_null()))
            && ((*{
                (*(*this).stream_).extract_string(&mut (*this).value_);
                &mut (*(*this).stream_)
            })
            .is_failed())
        {
            (*this).stream_ = ::std::ptr::null_mut();
        }
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<
            std_istream_iterator_std_basic_string_char___char__std_char_traits_char___long_,
        >,
    ) {
        let _a0 = _a0.as_ptr()
            as *mut std_istream_iterator_std_basic_string_char___char__std_char_traits_char___long_;
        (&raw mut (*this).stream_).write((*_a0).stream_);
        (&raw mut (*this).value_).write(std::mem::replace(&mut (*_a0).value_, vec![0]));
    }
}
impl IteratorTraits
    for std_istream_iterator_std_basic_string_char___char__std_char_traits_char___long_
{
    type DifferenceType = i64;
    type ValueType = Vec<libc::c_char>;
    type Pointer = *const Vec<libc::c_char>;
    type Reference = LvalueRef<Const<Vec<libc::c_char>>>;
    type IteratorCategory = InputIteratorTag;
}
pub unsafe fn operator_eq_28(
    a: LvalueRef<Const<std_istream_iterator_int__char__std_char_traits_char___long_>>,
    b: LvalueRef<Const<std_istream_iterator_int__char__std_char_traits_char___long_>>,
) -> bool {
    let a = a.as_ptr() as *const std_istream_iterator_int__char__std_char_traits_char___long_;
    let b = b.as_ptr() as *const std_istream_iterator_int__char__std_char_traits_char___long_;
    return std_istream_iterator_int__char__std_char_traits_char___long_::__equal(
        LvalueRef::bind(&raw const (*a)),
        LvalueRef::bind(b),
    );
}
pub unsafe fn operator_ne_29(
    a: LvalueRef<Const<std_istream_iterator_int__char__std_char_traits_char___long_>>,
    b: LvalueRef<Const<std_istream_iterator_int__char__std_char_traits_char___long_>>,
) -> bool {
    let a = a.as_ptr() as *const std_istream_iterator_int__char__std_char_traits_char___long_;
    let b = b.as_ptr() as *const std_istream_iterator_int__char__std_char_traits_char___long_;
    return !(std_istream_iterator_int__char__std_char_traits_char___long_::__equal(
        LvalueRef::bind(&raw const (*a)),
        LvalueRef::bind(b),
    ));
}
pub unsafe fn operator_ne_30(
    a: LvalueRef<
        Const<std_istream_iterator_std_basic_string_char___char__std_char_traits_char___long_>,
    >,
    b: LvalueRef<
        Const<std_istream_iterator_std_basic_string_char___char__std_char_traits_char___long_>,
    >,
) -> bool {
    let a = a.as_ptr()
        as *const std_istream_iterator_std_basic_string_char___char__std_char_traits_char___long_;
    let b = b.as_ptr()
        as *const std_istream_iterator_std_basic_string_char___char__std_char_traits_char___long_;
    return ! ( std_istream_iterator_std_basic_string_char___char__std_char_traits_char___long_::__equal ( LvalueRef::bind(&raw const ( * a ) ) , LvalueRef ::bind ( b ) , ) ) ;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ostream_iterator_int__char__std_char_traits_char__ {
    stream_: *mut Stream,
    delimiter_: *const libc::c_char,
}
impl std_ostream_iterator_int__char__std_char_traits_char__ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        stream: LvalueRef<Stream>,
        mut delimiter: *const libc::c_char,
    ) {
        let stream = stream.as_ptr() as *mut Stream;
        (&raw mut (*this).stream_).write(stream);
        (&raw mut (*this).delimiter_).write(delimiter);
    }
    pub unsafe fn operator_assign_3(
        this: LvalueRef<Self>,
        value: LvalueRef<Const<i32>>,
    ) -> LvalueRef<std_ostream_iterator_int__char__std_char_traits_char__> {
        let this = this.as_ptr() as *mut std_ostream_iterator_int__char__std_char_traits_char__;
        let value = value.as_ptr() as *const i32;
        {
            (*(*this).stream_).put(*value);
        };
        if !(((*this).delimiter_).is_null()) {
            {
                (*(*this).stream_).put_c_str(((*this).delimiter_) as *const libc::c_char);
            };
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_ostream_iterator_int__char__std_char_traits_char__> {
        let this = this.as_ptr() as *mut std_ostream_iterator_int__char__std_char_traits_char__;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_inc_5(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_ostream_iterator_int__char__std_char_traits_char__> {
        let this = this.as_ptr() as *mut std_ostream_iterator_int__char__std_char_traits_char__;
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std_ostream_iterator_int__char__std_char_traits_char__ {
    type DifferenceType = ();
    type ValueType = ();
    type Pointer = ();
    type Reference = ();
    type IteratorCategory = OutputIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_list_link {
    pub next: *mut std___cpp2rust_list_link,
    pub previous: *mut std___cpp2rust_list_link,
}
impl std___cpp2rust_list_link {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_list_link {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_list_link {
                next: std::ptr::null_mut(),
                previous: std::ptr::null_mut(),
            }
        }
    }
}
impl std___cpp2rust_list_node_int_ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: LvalueRef<Const<i32>>) {
        let args = args.as_ptr() as *const i32;
        (&raw mut (*this).__base).write(<std___cpp2rust_list_link>::default());
        (&raw mut (*this).value).write(*args);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_list_node_int_ {
    pub __base: std___cpp2rust_list_link,
    pub value: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_list_iterator_int__false_ {
    pub __link_: *mut std___cpp2rust_list_link,
}
impl std___cpp2rust_list_iterator_int__false_ {
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_list_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.as_ptr() as *const std___cpp2rust_list_iterator_int__false_;
        return LvalueRef::bind(
            &mut (*(derived_ptr!((*this).__link_, std___cpp2rust_list_node_int_, __base)
                as *mut std___cpp2rust_list_node_int_))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_list_iterator_int__false_> {
        let this = this.as_ptr() as *mut std___cpp2rust_list_iterator_int__false_;
        (*this).__link_ = (*(*this).__link_).next;
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std___cpp2rust_list_iterator_int__false_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *mut i32;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_list_iterator_int__true_ {
    pub __link_: *mut std___cpp2rust_list_link,
}
impl std___cpp2rust_list_iterator_int__true_ {}
impl IteratorTraits for std___cpp2rust_list_iterator_int__true_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *const i32;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub unsafe fn operator_ne_31(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_int__false_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_int__false_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_list_iterator_int__false_;
    let b = b.as_ptr() as *const std___cpp2rust_list_iterator_int__false_;
    return ((*a).__link_) != ((*b).__link_);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_list_int__std_allocator_int__ {
    end_: *mut std___cpp2rust_list_link,
    size_: usize,
    allocator_: CxxAllocator<i32>,
}
impl std_list_int__std_allocator_int__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).end_).write(Box::leak(Box::<std___cpp2rust_list_link>::new(
            <std___cpp2rust_list_link>::default(),
        )) as *mut std___cpp2rust_list_link);
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).allocator_).write(CxxAllocator::zero_init());
        std_list_int__std_allocator_int__::__reset(LvalueRef::bind(this));
    }
    pub unsafe fn begin_19(this: LvalueRef<Self>) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        return {
            let mut __v: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_int__false_::constructor_2(
                &raw mut __v,
                (*(*this).end_).next,
            );
            __v
        };
    }
    pub unsafe fn end_22(this: LvalueRef<Self>) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        return {
            let mut __v: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_int__false_::constructor_2(&raw mut __v, (*this).end_);
            __v
        };
    }
    pub unsafe fn push_front_40(this: LvalueRef<Self>, value: LvalueRef<Const<i32>>) {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        let value = value.as_ptr() as *const i32;
        {
            let __object = this;
            let _next: *mut std___cpp2rust_list_link = (*(*this).end_).next;
            let _link: *mut std___cpp2rust_list_link = base_ptr!(
                std_list_int__std_allocator_int__::__new_75_const_int_ref(
                    LvalueRef::bind(this),
                    LvalueRef::bind(value),
                ),
                __base
            )
                as *mut std___cpp2rust_list_link;
            std_list_int__std_allocator_int__::__link(LvalueRef::bind(__object), _next, _link)
        };
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        let mut link: *mut std___cpp2rust_list_link = (*(*this).end_).next;
        'loop_: while (link) != ((*this).end_) {
            let mut next: *mut std___cpp2rust_list_link = (*link).next;
            std_list_int__std_allocator_int__::__delete(
                LvalueRef::bind(this),
                derived_ptr!(link, std___cpp2rust_list_node_int_, __base)
                    as *mut std___cpp2rust_list_node_int_,
            );
            link = next;
        }
        std_list_int__std_allocator_int__::__reset(LvalueRef::bind(this));
    }
    unsafe fn __delete(this: LvalueRef<Self>, mut node: *mut std___cpp2rust_list_node_int_) {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        __cpp2rust_delete_13(LvalueRef::bind(&(*this).allocator_), node);
    }
    unsafe fn __reset(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        (*(*this).end_).next = (*this).end_;
        (*(*this).end_).previous = (*this).end_;
        (*this).size_ = 0_usize;
    }
    unsafe fn __link(
        this: LvalueRef<Self>,
        mut next: *mut std___cpp2rust_list_link,
        mut link: *mut std___cpp2rust_list_link,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        (*link).next = next;
        (*link).previous = (*next).previous;
        (*(*next).previous).next = link;
        (*next).previous = link;
        (*this).size_.prefix_inc();
        return {
            let mut __v: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_int__false_::constructor_2(&raw mut __v, link);
            __v
        };
    }
    unsafe fn __new_75_const_int_ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<i32>>,
    ) -> *mut std___cpp2rust_list_node_int_ {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        let args = args.as_ptr() as *const i32;
        return __cpp2rust_new_node_6(LvalueRef::bind(&(*this).allocator_), LvalueRef::bind(args));
    }
}
impl Destructible for std_list_int__std_allocator_int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        std_list_int__std_allocator_int__::clear(LvalueRef::bind(this));
        {
            let __p = (*this).end_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_link {
    pub parent: *mut std___cpp2rust_tree_link,
    pub left: *mut std___cpp2rust_tree_link,
    pub right: *mut std___cpp2rust_tree_link,
    pub red: bool,
}
impl std___cpp2rust_tree_link {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tree_link {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_link {
                parent: std::ptr::null_mut(),
                left: std::ptr::null_mut(),
                right: std::ptr::null_mut(),
                red: true,
            }
        }
    }
}
impl std___cpp2rust_tree_node_int_ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: LvalueRef<Const<i32>>) {
        let args = args.as_ptr() as *const i32;
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        (&raw mut (*this).value).write(*args);
    }
}
impl std___cpp2rust_tree_node_int_ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: RvalueRef<i32>) {
        let args = args.as_ptr() as *mut i32;
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        (&raw mut (*this).value).write(*args);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_node_int_ {
    pub __base: std___cpp2rust_tree_link,
    pub value: i32,
}
impl std___cpp2rust_tree_node_std_basic_string_char__ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: LvalueRef<Const<Vec<libc::c_char>>>) {
        let args = args.as_ptr() as *const Vec<libc::c_char>;
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        (&raw mut (*this).value).write((*args).clone());
    }
}
impl std___cpp2rust_tree_node_std_basic_string_char__ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: RvalueRef<Vec<libc::c_char>>) {
        let args = args.as_ptr() as *mut Vec<libc::c_char>;
        (&raw mut (*this).__base).write(<std___cpp2rust_tree_link>::default());
        (&raw mut (*this).value).write(std::mem::replace(&mut (*args), vec![0]));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_tree_node_std_basic_string_char__ {
    pub __base: std___cpp2rust_tree_link,
    pub value: Vec<libc::c_char>,
}
impl std___cpp2rust_tree_node_std_basic_string_char__ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_tree_node_std_basic_string_char__>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std___cpp2rust_tree_node_std_basic_string_char__;
        (&raw mut (*this).__base).write((*_a0).__base);
        (&raw mut (*this).value).write(std::mem::replace(&mut (*_a0).value, vec![0]));
    }
}
pub unsafe fn __cpp2rust_tree_next_32(
    mut link: *mut std___cpp2rust_tree_link,
) -> *mut std___cpp2rust_tree_link {
    if !(((*link).right).is_null()) {
        link = (*link).right;
        'loop_: while !(((*link).left).is_null()) {
            link = (*link).left;
        }
        return link;
    }
    let mut parent: *mut std___cpp2rust_tree_link = (*link).parent;
    'loop_: while (link) == ((*parent).right) {
        link = parent;
        parent = (*parent).parent;
    }
    return if ((*link).right) != (parent) {
        parent
    } else {
        link
    };
}
pub unsafe fn __cpp2rust_tree_previous_33(
    mut link: *mut std___cpp2rust_tree_link,
) -> *mut std___cpp2rust_tree_link {
    if ((*link).red) && ((((*link).parent).is_null()) || (((*(*link).parent).parent) == (link))) {
        return (*link).right;
    }
    if !(((*link).left).is_null()) {
        link = (*link).left;
        'loop_: while !(((*link).right).is_null()) {
            link = (*link).right;
        }
        return link;
    }
    let mut parent: *mut std___cpp2rust_tree_link = (*link).parent;
    'loop_: while (link) == ((*parent).left) {
        link = parent;
        parent = (*parent).parent;
    }
    return parent;
}
pub unsafe fn __cpp2rust_tree_replace_34(
    mut header: *mut std___cpp2rust_tree_link,
    mut from: *mut std___cpp2rust_tree_link,
    mut to: *mut std___cpp2rust_tree_link,
) {
    let mut parent: *mut std___cpp2rust_tree_link = (*from).parent;
    if (parent) == (header) {
        (*header).parent = to;
    } else if (from) == ((*parent).left) {
        (*parent).left = to;
    } else {
        (*parent).right = to;
    }
    if !((to).is_null()) {
        (*to).parent = parent;
    }
}
pub unsafe fn __cpp2rust_tree_rotate_left_35(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).right;
    (*link).right = (*up).left;
    if !(((*up).left).is_null()) {
        (*(*up).left).parent = link;
    }
    __cpp2rust_tree_replace_34(header, link, up);
    (*up).left = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_rotate_right_36(
    mut header: *mut std___cpp2rust_tree_link,
    mut link: *mut std___cpp2rust_tree_link,
) {
    let mut up: *mut std___cpp2rust_tree_link = (*link).left;
    (*link).left = (*up).right;
    if !(((*up).right).is_null()) {
        (*(*up).right).parent = link;
    }
    __cpp2rust_tree_replace_34(header, link, up);
    (*up).right = link;
    (*link).parent = up;
}
pub unsafe fn __cpp2rust_tree_insert_37(
    mut header: *mut std___cpp2rust_tree_link,
    mut parent: *mut std___cpp2rust_tree_link,
    mut left: bool,
    mut link: *mut std___cpp2rust_tree_link,
) {
    (*link).parent = parent;
    (*link).left = std::ptr::null_mut();
    (*link).right = std::ptr::null_mut();
    (*link).red = true;
    if (parent) == (header) {
        (*header).parent = link;
        (*header).left = link;
        (*header).right = link;
    } else if left {
        (*parent).left = link;
        if (parent) == ((*header).left) {
            (*header).left = link;
        }
    } else {
        (*parent).right = link;
        if (parent) == ((*header).right) {
            (*header).right = link;
        }
    }
    'loop_: while ((link) != ((*header).parent)) && ((*(*link).parent).red) {
        parent = (*link).parent;
        let mut grandparent: *mut std___cpp2rust_tree_link = (*parent).parent;
        let mut parent_left: bool = (parent) == ((*grandparent).left);
        let mut uncle: *mut std___cpp2rust_tree_link = if parent_left {
            (*grandparent).right
        } else {
            (*grandparent).left
        };
        if (!((uncle).is_null())) && ((*uncle).red) {
            (*parent).red = false;
            (*uncle).red = false;
            (*grandparent).red = true;
            link = grandparent;
            continue 'loop_;
        }
        if parent_left {
            if (link) == ((*parent).right) {
                __cpp2rust_tree_rotate_left_35(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_right_36(header, grandparent);
        } else {
            if (link) == ((*parent).left) {
                __cpp2rust_tree_rotate_right_36(header, parent);
                link = parent;
                parent = (*link).parent;
            }
            (*parent).red = false;
            (*grandparent).red = true;
            __cpp2rust_tree_rotate_left_35(header, grandparent);
        }
    }
    (*(*header).parent).red = false;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_int__true_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_int__true_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = this.as_ptr() as *const std___cpp2rust_tree_iterator_int__true_;
        return LvalueRef::bind(
            &(*(derived_ptr!((*this).__link_, std___cpp2rust_tree_node_int_, __base)
                as *mut std___cpp2rust_tree_node_int_))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_int__true_> {
        let this = this.as_ptr() as *mut std___cpp2rust_tree_iterator_int__true_;
        (*this).__link_ = __cpp2rust_tree_next_32((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_int__true_ {
        let this = this.as_ptr() as *mut std___cpp2rust_tree_iterator_int__true_;
        let mut old: std___cpp2rust_tree_iterator_int__true_ = *this;
        (*this).__link_ = __cpp2rust_tree_next_32((*this).__link_);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_int__true_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *const i32;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_int__true_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_int__true_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tree_iterator_std_basic_string_char___true_ {
    pub __link_: *mut std___cpp2rust_tree_link,
}
impl std___cpp2rust_tree_iterator_std_basic_string_char___true_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_tree_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<Vec<libc::c_char>>> {
        let this =
            this.as_ptr() as *const std___cpp2rust_tree_iterator_std_basic_string_char___true_;
        return LvalueRef::bind(
            &(*(derived_ptr!(
                (*this).__link_,
                std___cpp2rust_tree_node_std_basic_string_char__,
                __base
            ) as *mut std___cpp2rust_tree_node_std_basic_string_char__))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_tree_iterator_std_basic_string_char___true_> {
        let this = this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_basic_string_char___true_;
        (*this).__link_ = __cpp2rust_tree_next_32((*this).__link_);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_tree_iterator_std_basic_string_char___true_ {
        let this = this.as_ptr() as *mut std___cpp2rust_tree_iterator_std_basic_string_char___true_;
        let mut old: std___cpp2rust_tree_iterator_std_basic_string_char___true_ = *this;
        (*this).__link_ = __cpp2rust_tree_next_32((*this).__link_);
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_tree_iterator_std_basic_string_char___true_ {
    type DifferenceType = isize;
    type ValueType = Vec<libc::c_char>;
    type Pointer = *const Vec<libc::c_char>;
    type Reference = LvalueRef<Const<Vec<libc::c_char>>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std___cpp2rust_tree_iterator_std_basic_string_char___true_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tree_iterator_std_basic_string_char___true_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
pub unsafe fn operator_ne_38(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_int__true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_int__true_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_tree_iterator_int__true_;
    let b = b.as_ptr() as *const std___cpp2rust_tree_iterator_int__true_;
    return ((*a).__link_) != ((*b).__link_);
}
pub unsafe fn operator_ne_39(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_basic_string_char___true_>>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_basic_string_char___true_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_tree_iterator_std_basic_string_char___true_;
    let b = b.as_ptr() as *const std___cpp2rust_tree_iterator_std_basic_string_char___true_;
    return ((*a).__link_) != ((*b).__link_);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_int_,
    allocator_: CxxAllocator<i32>,
}
impl std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_int_ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >>, ) { let other =  other.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_17 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . header_ =  Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ;
std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_int__true_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; return { let mut __v: std___cpp2rust_tree_iterator_int__true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_int__true_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_int__true_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; return { let mut __v: std___cpp2rust_tree_iterator_int__true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_int__true_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn insert_37 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_int__true_, bool) , value: LvalueRef<Const<i32 >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; let value =  value.as_ptr() as *const i32  ; { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const i32   ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ( std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::lower_bound_60 ( LvalueRef::bind(this ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const i32   ) , )  ,  false  ) ) ;
return ;
;
} __return .write ( (   { let __object = this ; let _node: *mut std___cpp2rust_tree_node_int_  = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__new_77_const_int_ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( value ) , ) ; std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__attach ( LvalueRef::bind(__object) , parent , _node , ) }    ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub unsafe fn insert_40 ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_int__true_ , value: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_int__true_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; let value =  value.as_ptr() as *const i32  ; { return { temporary!(__tmp_4: (std___cpp2rust_tree_iterator_int__true_, bool) = ZeroInitialization::zero_init());( *temporary!(__tmp_4, std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::insert_37 ( LvalueRef::bind(this ) , &raw mut __tmp_4 , LvalueRef ::bind ( value ) , ) )   ).0 } ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<i32 >>, ) -> std___cpp2rust_tree_iterator_int__true_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; let key =  key.as_ptr() as *const i32  ; return { let mut __v: std___cpp2rust_tree_iterator_int__true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_int__true_::constructor_2(&raw mut __v, std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__lower_bound_81_int ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_int_ , ) { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; __cpp2rust_delete_14 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; if   { let _a: *const CxxAllocator<i32>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<i32>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_19 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_int__true_ = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_5: std___cpp2rust_tree_iterator_int__true_ = ZeroInitialization::zero_init());  { let _a: *const std___cpp2rust_tree_iterator_int__true_  = & position ; temporary!(__tmp_5 = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_38 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_5 ) , ) }   } { 'for_body: {   { let __object = this ; let _hint: std___cpp2rust_tree_iterator_int__true_  = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::end_21 ( LvalueRef::bind(this ) , ) ; let _node: *mut std___cpp2rust_tree_node_int_  = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__new_77_int ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * (&raw const ( * ((std___cpp2rust_tree_iterator_int__true_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *const i32 ) )  as *mut i32) ) ) , ) ; std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__insert_hint ( LvalueRef::bind(__object) , _hint , _node , ) }   ;
} std___cpp2rust_tree_iterator_int__true_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<i32 >> { return LvalueRef ::bind (  (std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_int_, __base) as *const std___cpp2rust_tree_node_int_ ) ) . value ) , ) ).as_ptr() as *const i32   ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; let key =  key.as_ptr() as *const i32  ; let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32   ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if   ( parent ) == ( ( * ( * this ) . header_ ) . left )   { return parent ;
} previous = __cpp2rust_tree_previous_33 ( parent , ) ;
} return if std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const i32   ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_int_ , ) -> std___cpp2rust_tree_iterator_int__true_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; let mut left : bool = (   ( parent ) == ( ( * this ) . header_ )   ) || ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32   ) , LvalueRef ::bind (  (std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const i32   ) , ) ) ;
;
;
__cpp2rust_tree_insert_37 ( ( * this ) . header_ , parent , left ,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_int__true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_int__true_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_int__true_, bool) , mut node : *mut std___cpp2rust_tree_node_int_ , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32   ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_int__true_ = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::lower_bound_60 ( LvalueRef::bind(this ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_int_::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const i32   ) , ) ;
;
;
std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ( position  ,  false  ) ) ;
return ;
;
} __return .write ( ( std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__attach ( LvalueRef::bind(this ) , parent , node , )  ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_int__true_ , mut node : *mut std___cpp2rust_tree_node_int_ , ) -> std___cpp2rust_tree_iterator_int__true_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; { return { temporary!(__tmp_6: (std___cpp2rust_tree_iterator_int__true_, bool) = ZeroInitialization::zero_init());( *temporary!(__tmp_6, std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_6 , node , ) )   ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) ,  derived_ptr!(link , std___cpp2rust_tree_node_int_, __base) as *mut std___cpp2rust_tree_node_int_   , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link =  base_ptr!(std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__new_77_const_int_ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_int_, __base) as *const std___cpp2rust_tree_node_int_ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link   ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; if   ( ( * other ) . size_ ) == ( 0_usize )   { ;
return ;
;
} ( * ( * this ) . header_ ) . parent =   { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) }   ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} unsafe fn __new_77_const_int_ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_node_int_ { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; let args =  args.as_ptr() as *const i32  ; return __cpp2rust_new_node_7 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_77_int ( this: LvalueRef<Const<Self>> , args: RvalueRef<i32 >, ) -> *mut std___cpp2rust_tree_node_int_ { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; let args =  args.as_ptr() as *mut i32  ; return __cpp2rust_new_node_10 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_81_int ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<i32 >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; let key =  key.as_ptr() as *const i32  ; let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_int_ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const i32   ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >>, ) -> LvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; if   ( ( this ) .cast_const() ) != (   other   )   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::clear ( LvalueRef::bind(this ) , ) ;
_ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
  { let _allocator: *mut CxxAllocator<i32>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<i32>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_25 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ >, ) -> LvalueRef<std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_  ; if   ( this ) != (   other   )   { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::clear ( LvalueRef::bind(this ) , ) ;
if   { let _a: *const CxxAllocator<i32>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<i32>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_21 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   {   { let _allocator: *mut CxxAllocator<i32>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<i32>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_23 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} _ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ { pub unsafe fn constructor_4_1(this: *mut Self, first: ParameterObject<std_istream_iterator_std_basic_string_char___char__std_char_traits_char___long_ >, last: ParameterObject<std_istream_iterator_std_basic_string_char___char__std_char_traits_char___long_ >, ) { let first =  first.as_ptr() as *mut std_istream_iterator_std_basic_string_char___char__std_char_traits_char___long_  ; let last =  last.as_ptr() as *mut std_istream_iterator_std_basic_string_char___char__std_char_traits_char___long_  ; (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(<std_less_std_basic_string_char__ >::default() ); (&raw mut (*this).allocator_).write(CxxAllocator::zero_init() ); std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__reset ( LvalueRef::bind(this ) , ) ;
{ temporary!(__tmp_7: std_istream_iterator_std_basic_string_char___char__std_char_traits_char___long_ = ZeroInitialization::zero_init());temporary!(__tmp_8: std_istream_iterator_std_basic_string_char___char__std_char_traits_char___long_ = ZeroInitialization::zero_init());  { temporary!(__tmp_7 = ( * first ) .clone() ); temporary!(__tmp_8 = ( * last ) .clone() ); std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::insert_43_class_std_istream_iterator_class_std_basic_string_char____0 ( LvalueRef::bind(this ) , ParameterObject::bind(& mut __tmp_7) , ParameterObject::bind(& mut __tmp_8) , ) }   } ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_
{
    header_: *mut std___cpp2rust_tree_link,
    size_: usize,
    compare_: std_less_std_basic_string_char__,
    allocator_: CxxAllocator<Vec<libc::c_char>>,
}
impl std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ { pub unsafe fn constructor_10(this: *mut Self, other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ >>, ) { let other =  other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_  ; (&raw mut (*this).header_).write( Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ); (&raw mut (*this).size_).write(0_usize ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); __cpp2rust_copied_18 ( &raw mut (*this).allocator_ , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ;
std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__reset ( LvalueRef::bind(this ) , ) ;
std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} pub unsafe fn constructor_12(this: *mut Self, other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ >, ) { let other =  other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_  ; (&raw mut (*this).header_).write(( * other ) . header_ ); (&raw mut (*this).size_).write(( * other ) . size_ ); (&raw mut (*this).compare_).write(( * other ) . compare_ ); (&raw mut (*this).allocator_).write(Default::default() ); ( * other ) . header_ =  Box::leak(Box::<std___cpp2rust_tree_link >::new(<std___cpp2rust_tree_link >::default() )) as *mut std___cpp2rust_tree_link   ;
std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__reset ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} pub unsafe fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_basic_string_char___true_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_basic_string_char___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_basic_string_char___true_::constructor_2(&raw mut __v, ( * ( * this ) . header_ ) . left ) ;
__v } ;
} pub unsafe fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_basic_string_char___true_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_  ; return { let mut __v: std___cpp2rust_tree_iterator_std_basic_string_char___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_basic_string_char___true_::constructor_2(&raw mut __v, ( * this ) . header_ ) ;
__v } ;
} pub unsafe fn clear ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__reset ( LvalueRef::bind(this ) , ) ;
} pub unsafe fn insert_37 ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_basic_string_char___true_, bool) , value: LvalueRef<Const<Vec<libc::c_char> >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_  ; let value =  value.as_ptr() as *const Vec<libc::c_char>  ; { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_std_basic_string_char__::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ;
;
;
if ( parent ).is_null() { __return .write ( ( std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::lower_bound_60 ( LvalueRef::bind(this ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_std_basic_string_char__::key ( LvalueRef ::bind ( value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) , )  ,  false  ) ) ;
return ;
;
} __return .write ( (   { let __object = this ; let _node: *mut std___cpp2rust_tree_node_std_basic_string_char__  = std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__new_77_const_class_std_basic_string_char__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( value ) , ) ; std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__attach ( LvalueRef::bind(__object) , parent , _node , ) }    ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub unsafe fn insert_40 ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_basic_string_char___true_ , value: LvalueRef<Const<Vec<libc::c_char> >>, ) -> std___cpp2rust_tree_iterator_std_basic_string_char___true_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_  ; let value =  value.as_ptr() as *const Vec<libc::c_char>  ; { return { temporary!(__tmp_9: (std___cpp2rust_tree_iterator_std_basic_string_char___true_, bool) = ZeroInitialization::zero_init());( *temporary!(__tmp_9, std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::insert_37 ( LvalueRef::bind(this ) , &raw mut __tmp_9 , LvalueRef ::bind ( value ) , ) )   ).0 } ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> std___cpp2rust_tree_iterator_std_basic_string_char___true_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; return { let mut __v: std___cpp2rust_tree_iterator_std_basic_string_char___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_basic_string_char___true_::constructor_2(&raw mut __v, std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__lower_bound_81_class_std_basic_string_char_ ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( key ) , ) ) ;
__v } ;
} unsafe fn __delete ( this: LvalueRef<Const<Self>> , mut node : *mut std___cpp2rust_tree_node_std_basic_string_char__ , ) { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_  ; __cpp2rust_delete_16 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , node , ) ;
} unsafe fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ >, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_  ; if   { let _a: *const CxxAllocator<Vec<libc::c_char>>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<Vec<libc::c_char>>  = & ( * other ) . allocator_ ; __cpp2rust_same_allocator_20 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   { swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
;
return ;
;
} { let mut position : std___cpp2rust_tree_iterator_std_basic_string_char___true_ = std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::begin_18 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
;
;
'loop_: while { temporary!(__tmp_10: std___cpp2rust_tree_iterator_std_basic_string_char___true_ = ZeroInitialization::zero_init());  { let _a: *const std___cpp2rust_tree_iterator_std_basic_string_char___true_  = & position ; temporary!(__tmp_10 = std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::end_21 ( LvalueRef::bind(&raw mut ( * other ) ) , ) ); operator_ne_39 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_10 ) , ) }   } { 'for_body: {   { let __object = this ; let _hint: std___cpp2rust_tree_iterator_std_basic_string_char___true_  = std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::end_21 ( LvalueRef::bind(this ) , ) ; let _node: *mut std___cpp2rust_tree_node_std_basic_string_char__  = std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__new_77_class_std_basic_string_char_ ( LvalueRef::bind(( this ) .cast_const() ) , RvalueRef ::bind ( & mut ( * (&raw const ( * ((std___cpp2rust_tree_iterator_std_basic_string_char___true_ :: operator_deref ( LvalueRef::bind(&raw const position ) , ) ).as_ptr() as *const Vec<libc::c_char> ) )  as *mut Vec<libc::c_char>) ) ) , ) ; std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__insert_hint ( LvalueRef::bind(__object) , _hint , _node , ) }   ;
} std___cpp2rust_tree_iterator_std_basic_string_char___true_ :: operator_inc_6 ( LvalueRef::bind(&raw mut position ) , ) ;
} } std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::clear ( LvalueRef::bind(&raw mut ( * other ) ) , ) ;
} unsafe fn __key ( mut link : *const std___cpp2rust_tree_link , ) -> LvalueRef<Const<Vec<libc::c_char> >> { return LvalueRef ::bind (  (std___cpp2rust_key_of_set_std_basic_string_char__::key ( LvalueRef ::bind ( & ( * (derived_ptr!(link , std___cpp2rust_tree_node_std_basic_string_char__, __base) as *const std___cpp2rust_tree_node_std_basic_string_char__ ) ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) ;
} unsafe fn __unique_parent ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; let mut parent : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
let mut left : bool = true ;
;
;
'loop_: while ! ( ( link ).is_null() ) { parent = link ;
left = std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind ( key ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ;
link = if left { ( * link ) . left } else { ( * link ) . right } ;
} let mut previous : *mut std___cpp2rust_tree_link = parent ;
;
;
if left { if   ( parent ) == ( ( * ( * this ) . header_ ) . left )   { return parent ;
} previous = __cpp2rust_tree_previous_33 ( parent , ) ;
} return if std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__key ( ( previous ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , LvalueRef ::bind ( key ) , ) { parent } else { std::ptr::null_mut() } ;
} unsafe fn __attach ( this: LvalueRef<Self> , mut parent : *mut std___cpp2rust_tree_link , mut node : *mut std___cpp2rust_tree_node_std_basic_string_char__ , ) -> std___cpp2rust_tree_iterator_std_basic_string_char___true_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_  ; let mut left : bool = (   ( parent ) == ( ( * this ) . header_ )   ) || ( std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_std_basic_string_char__::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__key ( ( parent ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ) ;
;
;
__cpp2rust_tree_insert_37 ( ( * this ) . header_ , parent , left ,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   , ) ;
( * this ) . size_ .prefix_inc() ;
return { let mut __v: std___cpp2rust_tree_iterator_std_basic_string_char___true_  = ZeroInitialization::zero_init(); std___cpp2rust_tree_iterator_std_basic_string_char___true_::constructor_2(&raw mut __v,  base_ptr!(node , __base) as *mut std___cpp2rust_tree_link   ) ;
__v } ;
} unsafe fn __insert_node ( this: LvalueRef<Self> , __return: *mut (std___cpp2rust_tree_iterator_std_basic_string_char___true_, bool) , mut node : *mut std___cpp2rust_tree_node_std_basic_string_char__ , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_  ; { let mut parent : *mut std___cpp2rust_tree_link = std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__unique_parent ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_std_basic_string_char__::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_basic_string_char___true_ = std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::lower_bound_60 ( LvalueRef::bind(this ) , LvalueRef ::bind (  (std___cpp2rust_key_of_set_std_basic_string_char__::key ( LvalueRef ::bind ( & ( * node ) . value ) , ) ).as_ptr() as *const Vec<libc::c_char>   ) , ) ;
;
;
std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) , node , ) ;
__return .write ( ( position  ,  false  ) ) ;
return ;
;
} __return .write ( ( std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__attach ( LvalueRef::bind(this ) , parent , node , )  ,  true  ) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } unsafe fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_basic_string_char___true_ , mut node : *mut std___cpp2rust_tree_node_std_basic_string_char__ , ) -> std___cpp2rust_tree_iterator_std_basic_string_char___true_ { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_  ; { return { temporary!(__tmp_11: (std___cpp2rust_tree_iterator_std_basic_string_char___true_, bool) = ZeroInitialization::zero_init());( *temporary!(__tmp_11, std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__insert_node ( LvalueRef::bind(this ) , &raw mut __tmp_11 , node , ) )   ).0 } ;
} panic!("ub: non-void function does not return a value") } unsafe fn __reset ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_  ; ( * ( * this ) . header_ ) . parent = std::ptr::null_mut() ;
( * ( * this ) . header_ ) . left = ( * this ) . header_ ;
( * ( * this ) . header_ ) . right = ( * this ) . header_ ;
( * this ) . size_ = 0_usize ;
} unsafe fn __destroy ( this: LvalueRef<Self> , mut link : *mut std___cpp2rust_tree_link , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_  ; 'loop_: while ! ( ( link ).is_null() ) { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__destroy ( LvalueRef::bind(this ) , ( * link ) . right , ) ;
let mut left : *mut std___cpp2rust_tree_link = ( * link ) . left ;
;
;
std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__delete ( LvalueRef::bind(( this ) .cast_const() ) ,  derived_ptr!(link , std___cpp2rust_tree_node_std_basic_string_char__, __base) as *mut std___cpp2rust_tree_node_std_basic_string_char__   , ) ;
link = left ;
} } unsafe fn __copy ( this: LvalueRef<Self> , mut from : *const std___cpp2rust_tree_link , mut parent : *mut std___cpp2rust_tree_link , ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_  ; let mut top : *mut std___cpp2rust_tree_link = std::ptr::null_mut() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : *mut std___cpp2rust_tree_link =  base_ptr!(std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__new_77_const_class_std_basic_string_char__ref ( LvalueRef::bind(( this ) .cast_const() ) , LvalueRef ::bind ( & ( * (derived_ptr!(from , std___cpp2rust_tree_node_std_basic_string_char__, __base) as *const std___cpp2rust_tree_node_std_basic_string_char__ ) ) . value ) , ) , __base) as *mut std___cpp2rust_tree_link   ;
;
;
( * link ) . red = ( * from ) . red ;
( * link ) . parent = parent ;
if ( top ).is_null() { top = link ;
} else { ( * parent ) . left = link ;
} ( * link ) . right = std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__copy ( LvalueRef::bind(this ) , ( ( * from ) . right ) .cast_const() , link , ) ;
parent = link ;
from = ( ( * from ) . left ) .cast_const() ;
} return top ;
} unsafe fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ >>, ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_  ; if   ( ( * other ) . size_ ) == ( 0_usize )   { ;
return ;
;
} ( * ( * this ) . header_ ) . parent =   { let _from: *const std___cpp2rust_tree_link  = ( ( * ( * other ) . header_ ) . parent ) .cast_const() ; let _parent: *mut std___cpp2rust_tree_link  = ( * this ) . header_ ; std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__copy ( LvalueRef::bind(this ) , _from , _parent , ) }   ;
( * ( * this ) . header_ ) . left = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . left ) . left ).is_null() ) { ( * ( * this ) . header_ ) . left = ( * ( * ( * this ) . header_ ) . left ) . left ;
} ( * ( * this ) . header_ ) . right = ( * ( * this ) . header_ ) . parent ;
'loop_: while ! ( ( ( * ( * ( * this ) . header_ ) . right ) . right ).is_null() ) { ( * ( * this ) . header_ ) . right = ( * ( * ( * this ) . header_ ) . right ) . right ;
} ( * this ) . size_ = ( * other ) . size_ ;
} pub unsafe fn insert_43_class_std_istream_iterator_class_std_basic_string_char____0 ( this: LvalueRef<Self> , first : ParameterObject<std_istream_iterator_std_basic_string_char___char__std_char_traits_char___long_ > , last : ParameterObject<std_istream_iterator_std_basic_string_char___char__std_char_traits_char___long_ > , ) { let first =  first.as_ptr() as *mut std_istream_iterator_std_basic_string_char___char__std_char_traits_char___long_  ; let last =  last.as_ptr() as *mut std_istream_iterator_std_basic_string_char___char__std_char_traits_char___long_  ; let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_  ; 'loop_: while   { let _a: *const std_istream_iterator_std_basic_string_char___char__std_char_traits_char___long_  = first ; operator_ne_30 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( last ) , ) }   { {   { let __object = this ; let _hint: std___cpp2rust_tree_iterator_std_basic_string_char___true_  = std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::end_21 ( LvalueRef::bind(this ) , ) ; std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::insert_40 ( LvalueRef::bind(__object) , _hint , LvalueRef ::bind ( & ( * ((std_istream_iterator_std_basic_string_char___char__std_char_traits_char___long_ :: operator_deref ( LvalueRef::bind(&raw const ( * first ) ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) ) , ) }   ;
} std_istream_iterator_std_basic_string_char___char__std_char_traits_char___long_ :: operator_inc_5 ( LvalueRef::bind(&raw mut ( * first ) ) , ) ;
} } unsafe fn __new_77_const_class_std_basic_string_char__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_node_std_basic_string_char__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_  ; let args =  args.as_ptr() as *const Vec<libc::c_char>  ; return __cpp2rust_new_node_9 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , LvalueRef ::bind ( args ) , ) ;
} unsafe fn __new_77_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<Vec<libc::c_char> >, ) -> *mut std___cpp2rust_tree_node_std_basic_string_char__ { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_  ; let args =  args.as_ptr() as *mut Vec<libc::c_char>  ; return __cpp2rust_new_node_11 ( LvalueRef ::bind ( & ( * this ) . allocator_ ) , RvalueRef ::bind ( args ) , ) ;
} unsafe fn __lower_bound_81_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<libc::c_char> >>, ) -> *mut std___cpp2rust_tree_link { let this =  this.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_  ; let key =  key.as_ptr() as *const Vec<libc::c_char>  ; let mut bound : *mut std___cpp2rust_tree_link = ( * this ) . header_ ;
;
;
let mut link : *mut std___cpp2rust_tree_link = ( * ( * this ) . header_ ) . parent ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! ( std_less_std_basic_string_char__ :: operator_call ( LvalueRef::bind(&raw const ( * this ) . compare_ ) , LvalueRef ::bind (  (std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__key ( ( link ) .cast_const() , ) ).as_ptr() as *const Vec<libc::c_char>   ) , LvalueRef ::bind ( key ) , ) ) { bound = link ;
link = ( * link ) . left ;
} else { link = ( * link ) . right ;
} } return bound ;
} }
impl Destructible for std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ { unsafe fn destroy ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_  ;   { let _link: *mut std___cpp2rust_tree_link  = ( * ( * this ) . header_ ) . parent ; std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__destroy ( LvalueRef::bind(this ) , _link , ) }   ;
{ let __p = ( * this ) . header_ ;
if !__p.is_null() { ::std::mem::drop(Box::from_raw(__p)) } } ;
Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
} }
impl CopyAssignable for std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ { unsafe fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_  ; let other =  other.as_ptr() as *const std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_  ; if   ( ( this ) .cast_const() ) != (   other   )   { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::clear ( LvalueRef::bind(this ) , ) ;
_ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
  { let _allocator: *mut CxxAllocator<Vec<libc::c_char>>  = & mut ( * this ) . allocator_ ; let _other: *const CxxAllocator<Vec<libc::c_char>>  = & ( * other ) . allocator_ ; __cpp2rust_copy_allocator_26 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__copy_from ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ { unsafe fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ > { let this =  this.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_  ; let other =  other.as_ptr() as *mut std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_  ; if   ( this ) != (   other   )   { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::clear ( LvalueRef::bind(this ) , ) ;
if   { let _a: *const CxxAllocator<Vec<libc::c_char>>  = & ( * this ) . allocator_ ; let _b: *const CxxAllocator<Vec<libc::c_char>>  = & ( * other ) . allocator_ ; __cpp2rust_takes_memory_22 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( _b ) , ) }   {   { let _allocator: *mut CxxAllocator<Vec<libc::c_char>>  = & mut ( * this ) . allocator_ ; let _other: *mut CxxAllocator<Vec<libc::c_char>>  = & mut ( * other ) . allocator_ ; __cpp2rust_move_allocator_24 ( LvalueRef ::bind ( _allocator ) , LvalueRef ::bind ( _other ) , ) }   ;
swap((& mut ( * this ) . header_ ).bind_lvalue(), (& mut ( * other ) . header_ ).bind_lvalue()) ;
swap(((& mut ( * this ) . size_  as *mut usize).cast::<u64>()).bind_lvalue(), ((& mut ( * other ) . size_  as *mut usize).cast::<u64>()).bind_lvalue()) ;
} else { std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::__take ( LvalueRef::bind(this ) , LvalueRef ::bind ( other ) , ) ;
} _ = ( &raw const ( * this ) . compare_ , ( * other ) . compare_ ) ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_set_int__std_less_int___std_allocator_int__ { pub __base : std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_ , }
impl std_set_int__std_less_int___std_allocator_int__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::constructor_1(&raw mut (*this).__base) ;
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std_set_int__std_less_int___std_allocator_int__>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std_set_int__std_less_int___std_allocator_int__;
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std_set_int__std_less_int___std_allocator_int__>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std_set_int__std_less_int___std_allocator_int__;
        std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___ { pub __base : std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_ , }
impl std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___ { pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___ >>, ) { let _a0 =  _a0.as_ptr() as *const std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___  ; std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::constructor_10(&raw mut (*this).__base, LvalueRef::bind(& ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___ >, ) { let _a0 =  _a0.as_ptr() as *mut std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___  ; std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::constructor_12(&raw mut (*this).__base, RvalueRef::bind(& mut ( * _a0 ) . __base )) ;
} pub unsafe fn constructor_8_1(this: *mut Self, __a0: ParameterObject<std_istream_iterator_std_basic_string_char___char__std_char_traits_char___long_ >, __a1: ParameterObject<std_istream_iterator_std_basic_string_char___char__std_char_traits_char___long_ >, ) { let __a0 =  __a0.as_ptr() as *mut std_istream_iterator_std_basic_string_char___char__std_char_traits_char___long_  ; let __a1 =  __a1.as_ptr() as *mut std_istream_iterator_std_basic_string_char___char__std_char_traits_char___long_  ; std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::constructor_4_1(&raw mut (*this).__base, ParameterObject::bind(__a0) , ParameterObject::bind(__a1) ) ;
} }
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(v, CxxVector<i32>, |v| Constructor::construct(
        v,
        (
            (&mut (CxxInitializerList::new(&mut ([3, 1, 2,]) as *const i32, 3)))
                .bind_parameter_object(),
        )
    ));
    {
        temporary!(__tmp_12: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_13: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_12 = (v).begin());
            temporary!(__tmp_13 = (v).end());
            copy_40(
                ParameterObject::bind(&mut __tmp_12),
                ParameterObject::bind(&mut __tmp_13),
                {
                    let mut __v: std_ostream_iterator_int__char__std_char_traits_char__ =
                        ZeroInitialization::zero_init();
                    std_ostream_iterator_int__char__std_char_traits_char__::constructor_2(
                        &raw mut __v,
                        LvalueRef::bind(&mut (*libcc2rs::cout_unsafe())),
                        c", ".as_ptr(),
                    );
                    __v
                },
            )
        }
    };
    {
        (*libcc2rs::cout_unsafe()).put_c_str((c"\n".as_ptr()) as *const libc::c_char);
    };
    let mut in_: Stream = {
        temporary!(__tmp_14: Vec<libc::c_char> = ZeroInitialization::zero_init());
        Stream::from_bytes(
            string_bytes(
                &(*temporary!(
                    __tmp_14 = std::slice::from_raw_parts(
                        c"4 5 6 x".as_ptr(),
                        (0..)
                            .take_while(|&i| *(c"4 5 6 x".as_ptr()).add(i) != 0)
                            .count()
                            + 1
                    )
                    .to_vec()
                )),
            ),
            (Stream::IN) | Stream::IN,
        )
    };
    let _dtor_in_ = DestroyGuard::new(&raw mut in_);
    object!(w, CxxVector<i32>, |w| {
        temporary!(__tmp_15: std_istream_iterator_int__char__std_char_traits_char___long_ = ZeroInitialization::zero_init());
        temporary!(__tmp_16: std_istream_iterator_int__char__std_char_traits_char___long_ = ZeroInitialization::zero_init());
        {
            Constructor::construct(w, ());
            let mut __pos = (*(w)).end();
            CxxVector::<i32, CxxAllocator<i32>>::insert_iterators(
                (w).bind_lvalue(),
                ParameterObject::bind(&raw mut __pos),
                (temporary!(
                    __tmp_15,
                    std_istream_iterator_int__char__std_char_traits_char___long_::constructor_2(
                        &raw mut __tmp_15,
                        LvalueRef::bind(&mut in_)
                    )
                ))
                .bind_parameter_object(),
                (temporary!(
                    __tmp_16 =
                        <std_istream_iterator_int__char__std_char_traits_char___long_>::default()
                ))
                .bind_parameter_object(),
            );
        }
    });
    {
        let mut __begin1: RandomAccessIterator<i32> = (w).begin();
        let mut __end1: RandomAccessIterator<i32> = (w).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut x: i32 = *((Indirection::indirection((&mut __begin1).bind_lvalue_const()))
                .as_ptr() as *mut i32);
            libc::printf(c"%d ".as_ptr() as *const libc::c_char, x);
        }
    }
    libc::fflush(c_stdout());
    object!(l, std_list_int__std_allocator_int__::constructor_1());
    {
        temporary!(__tmp_17: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_18: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_17 = (v).begin());
            temporary!(__tmp_18 = (v).end());
            copy_41(
                ParameterObject::bind(&mut __tmp_17),
                ParameterObject::bind(&mut __tmp_18),
                front_inserter_3(LvalueRef::bind(&mut l)),
            )
        }
    };
    {
        let mut __begin1: std___cpp2rust_list_iterator_int__false_ =
            std_list_int__std_allocator_int__::begin_19(LvalueRef::bind(&raw mut l));
        let mut __end1: std___cpp2rust_list_iterator_int__false_ =
            std_list_int__std_allocator_int__::end_22(LvalueRef::bind(&raw mut l));
        'loop_: while {
            let _a: *const std___cpp2rust_list_iterator_int__false_ = &__begin1;
            operator_ne_31(LvalueRef::bind(_a), LvalueRef::bind(&__end1))
        } {
            'for_body: {
                let mut x: i32 = *((std___cpp2rust_list_iterator_int__false_::operator_deref(
                    LvalueRef::bind(&raw const __begin1),
                ))
                .as_ptr() as *mut i32);
                libc::printf(c"%d ".as_ptr() as *const libc::c_char, x);
            }
            std___cpp2rust_list_iterator_int__false_::operator_inc_6(LvalueRef::bind(
                &raw mut __begin1,
            ));
        }
    }
    object!(
        s,
        std_set_int__std_less_int___std_allocator_int__::constructor_1()
    );
    {
        temporary!(__tmp_19: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_20: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_19 = (w).begin());
            temporary!(__tmp_20 = (w).end());
            copy_42(
                ParameterObject::bind(&mut __tmp_19),
                ParameterObject::bind(&mut __tmp_20),
                {
                    let _container: *mut std_set_int__std_less_int___std_allocator_int__ = &mut s;
                    let _position: std___cpp2rust_tree_iterator_int__true_  = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::end_21 ( LvalueRef::bind(&raw mut s . __base ) , ) ;
                    inserter_4(LvalueRef::bind(_container), _position)
                },
            )
        }
    };
    {
        let mut __begin1 : std___cpp2rust_tree_iterator_int__true_ = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::begin_18 ( LvalueRef::bind(&raw mut s . __base ) , ) ;
        let mut __end1 : std___cpp2rust_tree_iterator_int__true_ = std___cpp2rust_tree_int__int__std___cpp2rust_key_of_set_int___std_less_int___std_allocator_int___true_::end_21 ( LvalueRef::bind(&raw mut s . __base ) , ) ;
        'loop_: while {
            let _a: *const std___cpp2rust_tree_iterator_int__true_ = &__begin1;
            operator_ne_38(LvalueRef::bind(_a), LvalueRef::bind(&__end1))
        } {
            'for_body: {
                let mut x: i32 = *((std___cpp2rust_tree_iterator_int__true_::operator_deref(
                    LvalueRef::bind(&raw const __begin1),
                ))
                .as_ptr() as *const i32);
                libc::printf(c"%d ".as_ptr() as *const libc::c_char, x);
            }
            std___cpp2rust_tree_iterator_int__true_::operator_inc_6(LvalueRef::bind(
                &raw mut __begin1,
            ));
        }
    }
    object!(o, CxxVector<i32>, |o| Constructor::construct(o, ()));
    {
        temporary!(__tmp_21: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_22: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_21 = (v).begin());
            temporary!(__tmp_22 = (v).end());
            transform_43(
                ParameterObject::bind(&mut __tmp_21),
                ParameterObject::bind(&mut __tmp_22),
                back_inserter_0(LvalueRef::bind(&mut o)),
                FnPtr::<fn(i32) -> i32>::new(|mut x: i32| -> i32 {
                    unsafe {
                        return (x) * (x);
                    }
                }),
            )
        }
    };
    {
        temporary!(__tmp_23: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_24: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_23 = (w).begin());
            temporary!(__tmp_24 = (w).end());
            copy_if_44(
                ParameterObject::bind(&mut __tmp_23),
                ParameterObject::bind(&mut __tmp_24),
                back_inserter_0(LvalueRef::bind(&mut o)),
                FnPtr::<fn(i32) -> bool>::new(|mut x: i32| -> bool {
                    unsafe {
                        return ((x) % (2)) == (0);
                    }
                }),
            )
        }
    };
    {
        temporary!(__tmp_25: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_26: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_28: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_27: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_25 = (v).begin());
            temporary!(__tmp_26 = (v).end());
            let _out: std_insert_iterator_std_vector_int__std_allocator_int___ = {
                let _container: *mut CxxVector<i32> = &mut o;
                temporary!(
                    __tmp_27,
                    Addition::addition(
                        &raw mut __tmp_27,
                        (temporary!(__tmp_28 = (o).begin())).bind_lvalue_const(),
                        (&(1_isize)).bind_lvalue_const()
                    )
                );
                inserter_5(
                    LvalueRef::bind(_container),
                    ParameterObject::bind(&mut __tmp_27),
                )
            };
            copy_45(
                ParameterObject::bind(&mut __tmp_25),
                ParameterObject::bind(&mut __tmp_26),
                _out,
            )
        }
    };
    {
        let mut __begin1: RandomAccessIterator<i32> = (o).begin();
        let mut __end1: RandomAccessIterator<i32> = (o).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut x: i32 = *((Indirection::indirection((&mut __begin1).bind_lvalue_const()))
                .as_ptr() as *mut i32);
            libc::printf(c"%d ".as_ptr() as *const libc::c_char, x);
        }
    }
    let mut str: Vec<libc::c_char> = vec![0];
    let _dtor_str = DestroyGuard::new(&raw mut str);
    copy_n_46(
        c"hello".as_ptr(),
        3,
        back_inserter_1(LvalueRef::bind(&mut str)),
    );
    libc::printf(c"%s\n".as_ptr() as *const libc::c_char, (str).as_ptr());
    object!(
        d,
        std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::constructor_1()
    );
    let mut bi : std_back_insert_iterator_std_deque_std_basic_string_char___std_allocator_std_basic_string_char____ = back_inserter_2 ( LvalueRef ::bind ( & mut d ) , ) ;
    {
        temporary!(__tmp_29: std_back_insert_iterator_std_deque_std_basic_string_char___std_allocator_std_basic_string_char____ = ZeroInitialization::zero_init());
        temporary!(__tmp_30: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_30 = std::slice::from_raw_parts(
                    c"a".as_ptr(),
                    (0..).take_while(|&i| *(c"a".as_ptr()).add(i) != 0).count() + 1
                )
                .to_vec()
            );
            std_back_insert_iterator_std_deque_std_basic_string_char___std_allocator_std_basic_string_char____ :: operator_assign_3 ( LvalueRef::bind(&raw mut ( * ((std_back_insert_iterator_std_deque_std_basic_string_char___std_allocator_std_basic_string_char____ :: operator_deref ( LvalueRef::bind(&mut ( * (temporary!(__tmp_29 = std_back_insert_iterator_std_deque_std_basic_string_char___std_allocator_std_basic_string_char____ :: operator_post_inc_6 ( LvalueRef::bind(&raw mut bi ) , 0 , ) ) ) ) ) , ) ).as_ptr() as *mut std_back_insert_iterator_std_deque_std_basic_string_char___std_allocator_std_basic_string_char____ ) ) ) , RvalueRef ::bind ( & mut __tmp_30 ) , )
        }
    };
    {
        temporary!(__tmp_31: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_31 = std::slice::from_raw_parts(
                    c"b".as_ptr(),
                    (0..).take_while(|&i| *(c"b".as_ptr()).add(i) != 0).count() + 1
                )
                .to_vec()
            );
            std_back_insert_iterator_std_deque_std_basic_string_char___std_allocator_std_basic_string_char____ :: operator_assign_3 ( LvalueRef::bind(&raw mut ( * ((std_back_insert_iterator_std_deque_std_basic_string_char___std_allocator_std_basic_string_char____ :: operator_deref ( LvalueRef::bind(&raw mut bi ) , ) ).as_ptr() as *mut std_back_insert_iterator_std_deque_std_basic_string_char___std_allocator_std_basic_string_char____ ) ) ) , RvalueRef ::bind ( & mut __tmp_31 ) , )
        }
    };
    libc::printf(
        c"%zu %s\n".as_ptr() as *const libc::c_char,
        std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::size(
            LvalueRef::bind(&raw const d),
        ),
        (*((std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::back_43(
            LvalueRef::bind(&raw mut d),
        ))
        .as_ptr() as *mut Vec<libc::c_char>))
            .as_ptr(),
    );
    let mut ws: Stream = {
        temporary!(__tmp_32: Vec<libc::c_char> = ZeroInitialization::zero_init());
        Stream::from_bytes(
            string_bytes(
                &(*temporary!(
                    __tmp_32 = std::slice::from_raw_parts(
                        c"one two two".as_ptr(),
                        (0..)
                            .take_while(|&i| *(c"one two two".as_ptr()).add(i) != 0)
                            .count()
                            + 1
                    )
                    .to_vec()
                )),
            ),
            (Stream::IN) | Stream::IN,
        )
    };
    let _dtor_ws = DestroyGuard::new(&raw mut ws);
    object!(u,  std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___  , |u| { temporary!(__tmp_33: std_istream_iterator_std_basic_string_char___char__std_char_traits_char___long_ = ZeroInitialization::zero_init());temporary!(__tmp_34: std_istream_iterator_std_basic_string_char___char__std_char_traits_char___long_ = ZeroInitialization::zero_init());std_set_std_basic_string_char___std_less_std_basic_string_char____std_allocator_std_basic_string_char___::constructor_8_1(u, ParameterObject::bind(temporary!(__tmp_33, std_istream_iterator_std_basic_string_char___char__std_char_traits_char___long_::constructor_2(&raw mut __tmp_33, LvalueRef::bind(& mut ws )) )) , ParameterObject::bind(temporary!(__tmp_34, std_istream_iterator_std_basic_string_char___char__std_char_traits_char___long_::constructor_1(&raw mut __tmp_34) )) )  });
    {
        let mut __begin1 : std___cpp2rust_tree_iterator_std_basic_string_char___true_ = std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::begin_18 ( LvalueRef::bind(&raw mut u . __base ) , ) ;
        let mut __end1 : std___cpp2rust_tree_iterator_std_basic_string_char___true_ = std___cpp2rust_tree_std_basic_string_char___std_basic_string_char___std___cpp2rust_key_of_set_std_basic_string_char____std_less_std_basic_string_char____std_allocator_std_basic_string_char____true_::end_21 ( LvalueRef::bind(&raw mut u . __base ) , ) ;
        'loop_: while {
            let _a: *const std___cpp2rust_tree_iterator_std_basic_string_char___true_ = &__begin1;
            operator_ne_39(LvalueRef::bind(_a), LvalueRef::bind(&__end1))
        } {
            'for_body: {
                let x: *const Vec<libc::c_char> =
                    &(*((std___cpp2rust_tree_iterator_std_basic_string_char___true_::operator_deref(
                        LvalueRef::bind(&raw const __begin1),
                    ))
                    .as_ptr() as *const Vec<libc::c_char>));
                libc::printf(c"%s ".as_ptr() as *const libc::c_char, (*x).as_ptr());
            }
            std___cpp2rust_tree_iterator_std_basic_string_char___true_::operator_inc_6(
                LvalueRef::bind(&raw mut __begin1),
            );
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    return 0;
}
pub unsafe fn copy_40(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut out: std_ostream_iterator_int__char__std_char_traits_char__,
) -> std_ostream_iterator_int__char__std_char_traits_char__ {
    let first = first.as_ptr() as *mut RandomAccessIterator<i32>;
    let last = last.as_ptr() as *mut RandomAccessIterator<i32>;
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            std_ostream_iterator_int__char__std_char_traits_char__ :: operator_assign_3 ( LvalueRef::bind(&raw mut ( * ((std_ostream_iterator_int__char__std_char_traits_char__ :: operator_deref ( LvalueRef::bind(&raw mut out ) , ) ).as_ptr() as *mut std_ostream_iterator_int__char__std_char_traits_char__ ) ) ) , LvalueRef ::bind ( & ( * ((Indirection::indirection((first ).bind_lvalue_const())).as_ptr() as *mut i32 ) ) ) , ) ;
            std_ostream_iterator_int__char__std_char_traits_char__::operator_inc_5(
                LvalueRef::bind(&raw mut out),
            );
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    return out;
}
pub unsafe fn copy_41(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut out: std_front_insert_iterator_std_list_int__std_allocator_int___,
) -> std_front_insert_iterator_std_list_int__std_allocator_int___ {
    let first = first.as_ptr() as *mut RandomAccessIterator<i32>;
    let last = last.as_ptr() as *mut RandomAccessIterator<i32>;
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            std_front_insert_iterator_std_list_int__std_allocator_int___ :: operator_assign_2 ( LvalueRef::bind(&raw mut ( * ((std_front_insert_iterator_std_list_int__std_allocator_int___ :: operator_deref ( LvalueRef::bind(&raw mut out ) , ) ).as_ptr() as *mut std_front_insert_iterator_std_list_int__std_allocator_int___ ) ) ) , LvalueRef ::bind ( & ( * ((Indirection::indirection((first ).bind_lvalue_const())).as_ptr() as *mut i32 ) ) ) , ) ;
            std_front_insert_iterator_std_list_int__std_allocator_int___::operator_inc_5(
                LvalueRef::bind(&raw mut out),
            );
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    return out;
}
pub unsafe fn copy_42(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut out: std_insert_iterator_std_set_int__std_less_int___std_allocator_int___,
) -> std_insert_iterator_std_set_int__std_less_int___std_allocator_int___ {
    let first = first.as_ptr() as *mut RandomAccessIterator<i32>;
    let last = last.as_ptr() as *mut RandomAccessIterator<i32>;
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            std_insert_iterator_std_set_int__std_less_int___std_allocator_int___ :: operator_assign_2 ( LvalueRef::bind(&raw mut ( * ((std_insert_iterator_std_set_int__std_less_int___std_allocator_int___ :: operator_deref ( LvalueRef::bind(&raw mut out ) , ) ).as_ptr() as *mut std_insert_iterator_std_set_int__std_less_int___std_allocator_int___ ) ) ) , LvalueRef ::bind ( & ( * ((Indirection::indirection((first ).bind_lvalue_const())).as_ptr() as *mut i32 ) ) ) , ) ;
            std_insert_iterator_std_set_int__std_less_int___std_allocator_int___::operator_inc_5(
                LvalueRef::bind(&raw mut out),
            );
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    return out;
}
pub unsafe fn copy_45(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut out: std_insert_iterator_std_vector_int__std_allocator_int___,
) -> std_insert_iterator_std_vector_int__std_allocator_int___ {
    let first = first.as_ptr() as *mut RandomAccessIterator<i32>;
    let last = last.as_ptr() as *mut RandomAccessIterator<i32>;
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            std_insert_iterator_std_vector_int__std_allocator_int___ :: operator_assign_2 ( LvalueRef::bind(&raw mut ( * ((std_insert_iterator_std_vector_int__std_allocator_int___ :: operator_deref ( LvalueRef::bind(&raw mut out ) , ) ).as_ptr() as *mut std_insert_iterator_std_vector_int__std_allocator_int___ ) ) ) , LvalueRef ::bind ( & ( * ((Indirection::indirection((first ).bind_lvalue_const())).as_ptr() as *mut i32 ) ) ) , ) ;
            std_insert_iterator_std_vector_int__std_allocator_int___::operator_inc_5(
                LvalueRef::bind(&raw mut out),
            );
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    return out.clone();
}
pub unsafe fn copy_if_44(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut out: std_back_insert_iterator_std_vector_int__std_allocator_int___,
    mut pred: FnPtr<fn(i32) -> bool>,
) -> std_back_insert_iterator_std_vector_int__std_allocator_int___ {
    let first = first.as_ptr() as *mut RandomAccessIterator<i32>;
    let last = last.as_ptr() as *mut RandomAccessIterator<i32>;
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            if pred.call(
                *((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut i32),
            ) {
                std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_assign_2 ( LvalueRef::bind(&raw mut ( * ((std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_deref ( LvalueRef::bind(&raw mut out ) , ) ).as_ptr() as *mut std_back_insert_iterator_std_vector_int__std_allocator_int___ ) ) ) , LvalueRef ::bind ( & ( * ((Indirection::indirection((first ).bind_lvalue_const())).as_ptr() as *mut i32 ) ) ) , ) ;
                std_back_insert_iterator_std_vector_int__std_allocator_int___::operator_inc_5(
                    LvalueRef::bind(&raw mut out),
                );
            }
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    return out;
}
pub static mut value_47: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe { false });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct cpp2rust_library_is_streambuf_iterator_const_char_ptr_ {
    __empty: EmptyObject,
}
pub unsafe fn copy_n_46(
    mut first: *const libc::c_char,
    mut n: i32,
    mut out: std_back_insert_iterator_std_basic_string_char__,
) -> std_back_insert_iterator_std_basic_string_char__ {
    let mut count: i64 = n as i64;
    if (count) <= (0_i64) {
        return out;
    }
    'loop_: while true {
        std_back_insert_iterator_std_basic_string_char__::operator_assign_2(
            LvalueRef::bind(
                &raw mut (*((std_back_insert_iterator_std_basic_string_char__::operator_deref(
                    LvalueRef::bind(&raw mut out),
                ))
                .as_ptr()
                    as *mut std_back_insert_iterator_std_basic_string_char__)),
            ),
            LvalueRef::bind(&(*first)),
        );
        std_back_insert_iterator_std_basic_string_char__::operator_inc_5(LvalueRef::bind(
            &raw mut out,
        ));
        if (*count.prefix_dec()) == (0_i64) {
            {}
            return out;
        }
        first.prefix_inc();
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn transform_43(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut out: std_back_insert_iterator_std_vector_int__std_allocator_int___,
    mut op: FnPtr<fn(i32) -> i32>,
) -> std_back_insert_iterator_std_vector_int__std_allocator_int___ {
    let first = first.as_ptr() as *mut RandomAccessIterator<i32>;
    let last = last.as_ptr() as *mut RandomAccessIterator<i32>;
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            {
                temporary!(__tmp_35: i32 = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_35 = op.call(
                            *((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                                as *mut i32),
                        )
                    );
                    std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_assign_3 ( LvalueRef::bind(&raw mut ( * ((std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_deref ( LvalueRef::bind(&raw mut out ) , ) ).as_ptr() as *mut std_back_insert_iterator_std_vector_int__std_allocator_int___ ) ) ) , RvalueRef ::bind ( & mut __tmp_35 ) , )
                }
            };
            std_back_insert_iterator_std_vector_int__std_allocator_int___::operator_inc_5(
                LvalueRef::bind(&raw mut out),
            );
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    return out;
}
pub unsafe fn allocator_allocate_48(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut i32 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<i32>;
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_49(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub unsafe fn allocator_construct_50(
    _a0: LvalueRef<CxxAllocator<i32>>,
    mut object: *mut i32,
    args: LvalueRef<Const<i32>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
    let args = args.as_ptr() as *const i32;
    {
        let __p: *mut i32 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_51(
    _a0: LvalueRef<CxxAllocator<i32>>,
    mut object: *mut i32,
    args: RvalueRef<i32>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
    let args = args.as_ptr() as *mut i32;
    {
        let __p: *mut i32 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_destroy_52(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
}
impl Swappable for std___cpp2rust_tree_iterator_int__true_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std___cpp2rust_tree_iterator_int__true_ {
    type IndirectionResult = LvalueRef<Const<i32>>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let a = a.as_ptr() as *const Self;
        LvalueRef::bind(
            &(*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr() as *const i32)),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_tree_iterator_int__true_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_ptr() as *mut Self;
        LvalueRef::bind(
            &mut (*((Self::operator_inc_6(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_tree_iterator_int__true_ {
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Swappable for std___cpp2rust_tree_iterator_std_basic_string_char___true_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std___cpp2rust_tree_iterator_std_basic_string_char___true_
{
    type IndirectionResult = LvalueRef<Const<Vec<libc::c_char>>>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<Vec<libc::c_char>>> {
        let a = a.as_ptr() as *const Self;
        LvalueRef::bind(
            &(*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr()
                as *const Vec<libc::c_char>)),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_basic_string_char___true_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_ptr() as *mut Self;
        LvalueRef::bind(
            &mut (*((Self::operator_inc_6(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std___cpp2rust_tree_iterator_std_basic_string_char___true_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std___cpp2rust_tree_iterator_int__true_ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_tree_iterator_std_basic_string_char___true_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Swappable for std_istream_iterator_int__char__std_char_traits_char___long_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std_istream_iterator_int__char__std_char_traits_char___long_
{
    type IndirectionResult = LvalueRef<Const<i32>>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let a = a.as_ptr() as *const Self;
        LvalueRef::bind(
            &(*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr() as *const i32)),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std_istream_iterator_int__char__std_char_traits_char___long_
{
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_ptr() as *mut Self;
        LvalueRef::bind(
            &mut (*((Self::operator_inc_5(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std_istream_iterator_int__char__std_char_traits_char___long_
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_6(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_tree_iterator_int__true_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_tree_iterator_std_basic_string_char___true_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std_istream_iterator_int__char__std_char_traits_char___long_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Cpp17EqualityComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std_istream_iterator_int__char__std_char_traits_char___long_
{
    type EqualResult = bool;
    unsafe fn equal(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.as_ptr() as *const Self;
        let b = b.as_ptr() as *const Self;
        __return.write({
            let _a: *const Self = a;
            operator_eq_28(LvalueRef::bind(_a), LvalueRef::bind(b))
        });
    }
}
impl NotEqualComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std_istream_iterator_int__char__std_char_traits_char___long_
{
    type NotEqualResult = bool;
    unsafe fn not_equal(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.as_ptr() as *const Self;
        let b = b.as_ptr() as *const Self;
        __return.write({
            let _a: *const Self = a;
            operator_ne_29(LvalueRef::bind(_a), LvalueRef::bind(b))
        });
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std_istream_iterator_int__char__std_char_traits_char___long_
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl CopyAssignable for std_deque_std_basic_string_char___std_allocator_std_basic_string_char___ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::copy_assign is never defined"
        )
    }
}
impl MoveAssignable for std_deque_std_basic_string_char___std_allocator_std_basic_string_char___ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::move_assign is never defined"
        )
    }
}
impl CopyAssignable for std_list_int__std_allocator_int__ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_list_int__std_allocator_int__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_list_int__std_allocator_int__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_list_int__std_allocator_int__::move_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const value_47);
}
