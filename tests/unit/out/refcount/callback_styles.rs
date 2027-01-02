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
pub struct std_in_place_t {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_less {}
impl std_ranges_less {
    pub fn operator_call_1_class_std_basic_string_view_char__class_std_basic_string_view_char_(
        this: LvalueRef<Const<Self>>,
        t_: RvalueRef<std_basic_string_view_char__std_char_traits_char__>,
        u_: RvalueRef<std_basic_string_view_char__std_char_traits_char__>,
    ) -> bool {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        let u_ = u_.as_pointer();
        {
            return libcc2rs::is_lt({
                operator_cmp_0({ (*t_.upgrade().deref()).clone() }, {
                    (*u_.upgrade().deref()).clone()
                })
            });
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_1_unsigned_long_unsigned_long(
        this: LvalueRef<Const<Self>>,
        t_: RvalueRef<u64>,
        u_: RvalueRef<u64>,
    ) -> bool {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        let u_ = u_.as_pointer();
        {
            return { t_.read() } < { u_.read() };
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_const_char_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    base_: Ptr<i8>,
}
impl std_reverse_iterator_const_char_ptr_ {}
impl IteratorTraits for std_reverse_iterator_const_char_ptr_ {
    type DifferenceType = isize;
    type ValueType = i8;
    type Pointer = Ptr<i8>;
    type Reference = LvalueRef<Const<i8>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { #[offset(0)] #[byte_size(8)] base_ : std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ , }
impl std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false__ { type DifferenceType = i64 ; type ValueType = Vec<i8> ; type Pointer = Ptr< Vec<i8> > ; type Reference = LvalueRef<Vec<i8> >; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ { #[offset(0)] #[byte_size(8)] base_ : std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , }
impl std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true__ { type DifferenceType = i64 ; type ValueType = Vec<i8> ; type Pointer = Ptr< Vec<i8> > ; type Reference = LvalueRef<Const<Vec<i8> >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_const_char_ptr__false__ {
    #[offset(0)]
    #[byte_size(24)]
    base_: std___cpp2rust_deque_iterator_const_char_ptr__false_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_const_char_ptr__false__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_const_char_ptr__false__ {
    type DifferenceType = i64;
    type ValueType = Ptr<i8>;
    type Pointer = Ptr<Ptr<i8>>;
    type Reference = LvalueRef<Ptr<i8>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_const_char_ptr__true__ {
    #[offset(0)]
    #[byte_size(24)]
    base_: std___cpp2rust_deque_iterator_const_char_ptr__true_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_const_char_ptr__true__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_const_char_ptr__true__ {
    type DifferenceType = i64;
    type ValueType = Ptr<i8>;
    type Pointer = Ptr<Ptr<i8>>;
    type Reference = LvalueRef<Const<Ptr<i8>>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false__ { #[offset(0)] #[byte_size(8)] base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false__ { type DifferenceType = i64 ; type ValueType = (Value<Vec<i8>>, Value<std_function_int__int__>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<std_function_int__int__>) > ; type Reference = LvalueRef<(Value<Vec<i8>>, Value<std_function_int__int__>) >; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____true__ { #[offset(0)] #[byte_size(8)] base_ : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____true_ , }
impl std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____true__ { }
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____true__ { type DifferenceType = i64 ; type ValueType = (Value<Vec<i8>>, Value<std_function_int__int__>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<std_function_int__int__>) > ; type Reference = LvalueRef<Const<(Value<Vec<i8>>, Value<std_function_int__int__>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___access__Begin {}
impl std_ranges___access__Begin {
    fn _S_noexcept_1_class_std_vector_class_std_unique_ptr_struct_Person____ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_vector_class_std_basic_string_char____ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char______ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char______ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_vector_class_std_unique_ptr_struct_Person____ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__>>,
        t_: LvalueRef<CxxVector<std_unique_ptr_Person__std_default_delete_Person__>>,
    ) {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                __return.write((*t_.upgrade().deref()).begin());
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_vector_class_std_basic_string_char____ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<Vec<i8>>>,
        t_: LvalueRef<CxxVector<Vec<i8>>>,
    ) {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                __return.write((*t_.upgrade().deref()).begin());
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char______ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<Vec<i8>>>,
        t_: LvalueRef<std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ >,
    ) {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                {
                    std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____::begin ( LvalueRef::bind((t_ ).clone()) , __return.clone() , )
                };
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_const_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char______ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<Vec<i8>>>,
        t_: LvalueRef<Const<std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ >>,
    ) {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                {
                    std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____::begin ( LvalueRef::bind((t_ ).clone()) , __return.clone() , )
                };
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___access__End {}
impl std_ranges___access__End {
    fn _S_noexcept_1_class_std_vector_class_std_unique_ptr_struct_Person____ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_vector_class_std_basic_string_char____ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char______ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char______ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_vector_class_std_unique_ptr_struct_Person____ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__>>,
        t_: LvalueRef<CxxVector<std_unique_ptr_Person__std_default_delete_Person__>>,
    ) {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                __return.write((*t_.upgrade().deref()).end());
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_vector_class_std_basic_string_char____ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<Vec<i8>>>,
        t_: LvalueRef<CxxVector<Vec<i8>>>,
    ) {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                __return.write((*t_.upgrade().deref()).end());
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char______ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<Vec<i8>>>,
        t_: LvalueRef<std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ >,
    ) {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                {
                    std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____::end ( LvalueRef::bind((t_ ).clone()) , __return.clone() , )
                };
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_const_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char______ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<Vec<i8>>>,
        t_: LvalueRef<Const<std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ >>,
    ) {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                {
                    std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____::end ( LvalueRef::bind((t_ ).clone()) , __return.clone() , )
                };
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___access__Size {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___access__Empty {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___access__Data {}
thread_local!(
    pub static begin_1: Value<std_ranges___access__Begin> =
        Rc::new(RefCell::new(<std_ranges___access__Begin>::default()));
);
thread_local!(
    pub static end_2: Value<std_ranges___access__End> =
        Rc::new(RefCell::new(<std_ranges___access__End>::default()));
);
thread_local!(
    pub static size_3: Value<std_ranges___access__Size> =
        Rc::new(RefCell::new(<std_ranges___access__Size>::default()));
);
thread_local!(
    pub static empty_4: Value<std_ranges___access__Empty> =
        Rc::new(RefCell::new(<std_ranges___access__Empty>::default()));
);
thread_local!(
    pub static data_5: Value<std_ranges___access__Data> =
        Rc::new(RefCell::new(<std_ranges___access__Data>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_callback_styles_cpp_71_16___
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___advance_fn {}
impl std_ranges___advance_fn {
    pub fn operator_call_2_class___gnu_cxx___normal_iterator_class_std_unique_ptr_struct_Person__ptr__class_std_vector_class_std_unique_ptr_struct_Person______class___gnu_cxx___normal_iterator_class_std_unique_ptr_struct_Person__ptr__class_std_vector_class_std_unique_ptr_struct_Person_____(
        this: LvalueRef<Const<Self>>,
        it_: LvalueRef<RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__>>,
        bound_: ParameterObject<
            RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__>,
        >,
    ) {
        let bound_ = bound_.as_pointer();
        let this = this.const_cast();
        let it_ = it_.as_pointer();
        {
            MoveAssignable::move_assign(
                ((it_).clone()).bind_lvalue(),
                ((bound_).clone()).bind_rvalue(),
            )
            .as_pointer();
        }
    }
}
thread_local!(
    pub static advance_6: Value<std_ranges___advance_fn> =
        Rc::new(RefCell::new(<std_ranges___advance_fn>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___next_fn {}
impl std_ranges___next_fn {
    pub fn operator_call_3_class___gnu_cxx___normal_iterator_class_std_unique_ptr_struct_Person__ptr__class_std_vector_class_std_unique_ptr_struct_Person______class___gnu_cxx___normal_iterator_class_std_unique_ptr_struct_Person__ptr__class_std_vector_class_std_unique_ptr_struct_Person_____(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__>>,
        x_: ParameterObject<
            RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__>,
        >,
        bound_: ParameterObject<
            RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__>,
        >,
    ) {
        let x_ = x_.as_pointer();
        let bound_ = bound_.as_pointer();
        let this = this.const_cast();
        {
            temporary!(__tmp_0: Value<RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_0,
                    Constructor::construct(
                        __tmp_0.as_pointer(),
                        (((bound_).clone()).bind_lvalue_const(),)
                    )
                );
                std_ranges___advance_fn :: operator_call_2_class___gnu_cxx___normal_iterator_class_std_unique_ptr_struct_Person__ptr__class_std_vector_class_std_unique_ptr_struct_Person______class___gnu_cxx___normal_iterator_class_std_unique_ptr_struct_Person__ptr__class_std_vector_class_std_unique_ptr_struct_Person_____ ( LvalueRef::bind(advance_6.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( (x_ ).clone() ) , ParameterObject::bind(__tmp_0.as_pointer()) , )
            }
        };
        Constructor::construct(__return.clone(), (((x_).clone()).bind_rvalue(),));
        return;
    }
}
thread_local!(
    pub static next_7: Value<std_ranges___next_fn> =
        Rc::new(RefCell::new(<std_ranges___next_fn>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___prev_fn {}
thread_local!(
    pub static prev_8: Value<std_ranges___prev_fn> =
        Rc::new(RefCell::new(<std_ranges___prev_fn>::default()));
);
pub fn __invoke_9(
    f: LvalueRef<
        FnPtr<fn(LvalueRef<Const<std_unique_ptr_Person__std_default_delete_Person__>>) -> i32>,
    >,
    args: LvalueRef<std_unique_ptr_Person__std_default_delete_Person__>,
) -> i32 {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        return { ({ (*f.upgrade().deref()).clone() }).call(LvalueRef::bind((args).clone())) };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_10(
    f: LvalueRef<std_greater_void_>,
    args_1: RvalueRef<i32>,
    args_2: RvalueRef<i32>,
) -> bool {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return {
            std_greater_void_::operator_call_1_int_int(
                LvalueRef::bind((f).clone()),
                RvalueRef::bind((args_1).clone()),
                RvalueRef::bind((args_2).clone()),
            )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_11(
    f: LvalueRef<FnPtr<Generic>>,
    args: LvalueRef<std_unique_ptr_Person__std_default_delete_Person__>,
) -> std_basic_string_view_char__std_char_traits_char__ {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        return {
            ({ (*f.upgrade().deref()).clone() })
                .spec::<fn(
                    LvalueRef<Const<std_unique_ptr_Person__std_default_delete_Person__>>,
                ) -> std_basic_string_view_char__std_char_traits_char__>(0)
                .call(LvalueRef::bind((args).clone()))
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_12(
    f: LvalueRef<std_ranges_less>,
    args_1: RvalueRef<std_basic_string_view_char__std_char_traits_char__>,
    args_2: RvalueRef<std_basic_string_view_char__std_char_traits_char__>,
) -> bool {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return {
            std_ranges_less :: operator_call_1_class_std_basic_string_view_char__class_std_basic_string_view_char_ ( LvalueRef::bind((f ).clone()) , RvalueRef ::bind ( (args_1 ).clone() ) , RvalueRef ::bind ( (args_2 ).clone() ) , )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_13(
    f: LvalueRef<FnPtr<fn(std_basic_string_view_char__std_char_traits_char__) -> usize>>,
    args: LvalueRef<Vec<i8>>,
) -> u64 {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        return ({
            ({ (*f.upgrade().deref()).clone() })
                .call({ basic_string_convert_14(LvalueRef::bind((args).clone())) })
        }) as u64;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_15(
    f: LvalueRef<std_ranges_less>,
    args_1: RvalueRef<u64>,
    args_2: RvalueRef<u64>,
) -> bool {
    let f = f.as_pointer();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return {
            std_ranges_less::operator_call_1_unsigned_long_unsigned_long(
                LvalueRef::bind((f).clone()),
                RvalueRef::bind((args_1).clone()),
                RvalueRef::bind((args_2).clone()),
            )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_16(
    f: LvalueRef<
        FnPtr<fn(LvalueRef<Const<std_unique_ptr_Person__std_default_delete_Person__>>) -> i32>,
    >,
    args: LvalueRef<Const<std_unique_ptr_Person__std_default_delete_Person__>>,
) -> i32 {
    let f = f.as_pointer();
    let args = args.const_cast();
    {
        return { ({ (*f.upgrade().deref()).clone() }).call(LvalueRef::bind((args).clone())) };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_17(
    f: LvalueRef<FnPtr<Generic>>,
    args: LvalueRef<Const<std_unique_ptr_Person__std_default_delete_Person__>>,
) -> std_basic_string_view_char__std_char_traits_char__ {
    let f = f.as_pointer();
    let args = args.const_cast();
    {
        return {
            ({ (*f.upgrade().deref()).clone() })
                .spec::<fn(
                    LvalueRef<Const<std_unique_ptr_Person__std_default_delete_Person__>>,
                ) -> std_basic_string_view_char__std_char_traits_char__>(0)
                .call(LvalueRef::bind((args).clone()))
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_18(
    f: LvalueRef<Const<FnPtr<fn(std_basic_string_view_char__std_char_traits_char__) -> usize>>>,
    args: LvalueRef<Vec<i8>>,
) -> u64 {
    let f = f.const_cast();
    let args = args.as_pointer();
    {
        return ({
            ({ (*f.upgrade().deref()).clone() })
                .call({ basic_string_convert_14(LvalueRef::bind((args).clone())) })
        }) as u64;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __make_comp_proj_19(
    comp_: LvalueRef<std_greater_void_>,
    proj_: LvalueRef<
        FnPtr<fn(LvalueRef<Const<std_unique_ptr_Person__std_default_delete_Person__>>) -> i32>,
    >,
) -> FnPtr<Generic> {
    let comp_ = comp_.as_pointer();
    let proj_ = proj_.as_pointer();
    return lambda!(
        Generic,
        {
            let comp_: Ptr<std_greater_void_> = (comp_).clone();
            let proj_: Ptr<
                FnPtr<
                    fn(LvalueRef<Const<std_unique_ptr_Person__std_default_delete_Person__>>) -> i32,
                >,
            > = (proj_).clone();
        },
        |lhs_: LvalueRef<std_unique_ptr_Person__std_default_delete_Person__>,
         rhs_: LvalueRef<std_unique_ptr_Person__std_default_delete_Person__>|
         -> bool {
            let lhs_ = lhs_.as_pointer();
            let rhs_ = rhs_.as_pointer();
            return {
                temporary!(__tmp_1: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_2: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_1 = Rc::new(RefCell::new({
                            __invoke_9(
                                LvalueRef::bind((proj_).clone()),
                                LvalueRef::bind((lhs_).clone()),
                            )
                        }))
                    );
                    temporary!(
                        __tmp_2 = Rc::new(RefCell::new({
                            __invoke_9(
                                LvalueRef::bind((proj_).clone()),
                                LvalueRef::bind((rhs_).clone()),
                            )
                        }))
                    );
                    __invoke_10(
                        LvalueRef::bind((comp_).clone()),
                        RvalueRef::bind(__tmp_1.as_pointer()),
                        RvalueRef::bind(__tmp_2.as_pointer()),
                    )
                }
            };
        },
        |lhs_: LvalueRef<std_unique_ptr_Person__std_default_delete_Person__>,
         rhs_: LvalueRef<Const<std_unique_ptr_Person__std_default_delete_Person__>>|
         -> bool {
            let lhs_ = lhs_.as_pointer();
            let rhs_ = rhs_.const_cast();
            return {
                temporary!(__tmp_3: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_4: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_3 = Rc::new(RefCell::new({
                            __invoke_9(
                                LvalueRef::bind((proj_).clone()),
                                LvalueRef::bind((lhs_).clone()),
                            )
                        }))
                    );
                    temporary!(
                        __tmp_4 = Rc::new(RefCell::new({
                            __invoke_16(
                                LvalueRef::bind((proj_).clone()),
                                LvalueRef::bind((rhs_).clone()),
                            )
                        }))
                    );
                    __invoke_10(
                        LvalueRef::bind((comp_).clone()),
                        RvalueRef::bind(__tmp_3.as_pointer()),
                        RvalueRef::bind(__tmp_4.as_pointer()),
                    )
                }
            };
        },
        |lhs_: LvalueRef<Const<std_unique_ptr_Person__std_default_delete_Person__>>,
         rhs_: LvalueRef<std_unique_ptr_Person__std_default_delete_Person__>|
         -> bool {
            let lhs_ = lhs_.const_cast();
            let rhs_ = rhs_.as_pointer();
            return {
                temporary!(__tmp_5: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_6: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_5 = Rc::new(RefCell::new({
                            __invoke_16(
                                LvalueRef::bind((proj_).clone()),
                                LvalueRef::bind((lhs_).clone()),
                            )
                        }))
                    );
                    temporary!(
                        __tmp_6 = Rc::new(RefCell::new({
                            __invoke_9(
                                LvalueRef::bind((proj_).clone()),
                                LvalueRef::bind((rhs_).clone()),
                            )
                        }))
                    );
                    __invoke_10(
                        LvalueRef::bind((comp_).clone()),
                        RvalueRef::bind(__tmp_5.as_pointer()),
                        RvalueRef::bind(__tmp_6.as_pointer()),
                    )
                }
            };
        },
        |lhs_: LvalueRef<Const<std_unique_ptr_Person__std_default_delete_Person__>>,
         rhs_: LvalueRef<Const<std_unique_ptr_Person__std_default_delete_Person__>>|
         -> bool {
            let lhs_ = lhs_.const_cast();
            let rhs_ = rhs_.const_cast();
            return {
                temporary!(__tmp_7: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_8: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_7 = Rc::new(RefCell::new({
                            __invoke_16(
                                LvalueRef::bind((proj_).clone()),
                                LvalueRef::bind((lhs_).clone()),
                            )
                        }))
                    );
                    temporary!(
                        __tmp_8 = Rc::new(RefCell::new({
                            __invoke_16(
                                LvalueRef::bind((proj_).clone()),
                                LvalueRef::bind((rhs_).clone()),
                            )
                        }))
                    );
                    __invoke_10(
                        LvalueRef::bind((comp_).clone()),
                        RvalueRef::bind(__tmp_7.as_pointer()),
                        RvalueRef::bind(__tmp_8.as_pointer()),
                    )
                }
            };
        }
    );
}
pub fn __make_comp_proj_20(
    comp_: LvalueRef<std_ranges_less>,
    proj_: LvalueRef<FnPtr<Generic>>,
) -> FnPtr<Generic> {
    let comp_ = comp_.as_pointer();
    let proj_ = proj_.as_pointer();
    return lambda!(
        Generic,
        {
            let comp_: Ptr<std_ranges_less> = (comp_).clone();
            let proj_: Ptr<FnPtr<Generic>> = (proj_).clone();
        },
        |lhs_: LvalueRef<std_unique_ptr_Person__std_default_delete_Person__>,
         rhs_: LvalueRef<std_unique_ptr_Person__std_default_delete_Person__>|
         -> bool {
            let lhs_ = lhs_.as_pointer();
            let rhs_ = rhs_.as_pointer();
            return {
                temporary!(__tmp_9: Value<std_basic_string_view_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_10: Value<std_basic_string_view_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_9 = Rc::new(RefCell::new({
                            __invoke_11(
                                LvalueRef::bind((proj_).clone()),
                                LvalueRef::bind((lhs_).clone()),
                            )
                        }))
                    );
                    temporary!(
                        __tmp_10 = Rc::new(RefCell::new({
                            __invoke_11(
                                LvalueRef::bind((proj_).clone()),
                                LvalueRef::bind((rhs_).clone()),
                            )
                        }))
                    );
                    __invoke_12(
                        LvalueRef::bind((comp_).clone()),
                        RvalueRef::bind(__tmp_9.as_pointer()),
                        RvalueRef::bind(__tmp_10.as_pointer()),
                    )
                }
            };
        },
        |lhs_: LvalueRef<std_unique_ptr_Person__std_default_delete_Person__>,
         rhs_: LvalueRef<Const<std_unique_ptr_Person__std_default_delete_Person__>>|
         -> bool {
            let lhs_ = lhs_.as_pointer();
            let rhs_ = rhs_.const_cast();
            return {
                temporary!(__tmp_11: Value<std_basic_string_view_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_12: Value<std_basic_string_view_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_11 = Rc::new(RefCell::new({
                            __invoke_11(
                                LvalueRef::bind((proj_).clone()),
                                LvalueRef::bind((lhs_).clone()),
                            )
                        }))
                    );
                    temporary!(
                        __tmp_12 = Rc::new(RefCell::new({
                            __invoke_17(
                                LvalueRef::bind((proj_).clone()),
                                LvalueRef::bind((rhs_).clone()),
                            )
                        }))
                    );
                    __invoke_12(
                        LvalueRef::bind((comp_).clone()),
                        RvalueRef::bind(__tmp_11.as_pointer()),
                        RvalueRef::bind(__tmp_12.as_pointer()),
                    )
                }
            };
        },
        |lhs_: LvalueRef<Const<std_unique_ptr_Person__std_default_delete_Person__>>,
         rhs_: LvalueRef<std_unique_ptr_Person__std_default_delete_Person__>|
         -> bool {
            let lhs_ = lhs_.const_cast();
            let rhs_ = rhs_.as_pointer();
            return {
                temporary!(__tmp_13: Value<std_basic_string_view_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_14: Value<std_basic_string_view_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_13 = Rc::new(RefCell::new({
                            __invoke_17(
                                LvalueRef::bind((proj_).clone()),
                                LvalueRef::bind((lhs_).clone()),
                            )
                        }))
                    );
                    temporary!(
                        __tmp_14 = Rc::new(RefCell::new({
                            __invoke_11(
                                LvalueRef::bind((proj_).clone()),
                                LvalueRef::bind((rhs_).clone()),
                            )
                        }))
                    );
                    __invoke_12(
                        LvalueRef::bind((comp_).clone()),
                        RvalueRef::bind(__tmp_13.as_pointer()),
                        RvalueRef::bind(__tmp_14.as_pointer()),
                    )
                }
            };
        },
        |lhs_: LvalueRef<Const<std_unique_ptr_Person__std_default_delete_Person__>>,
         rhs_: LvalueRef<Const<std_unique_ptr_Person__std_default_delete_Person__>>|
         -> bool {
            let lhs_ = lhs_.const_cast();
            let rhs_ = rhs_.const_cast();
            return {
                temporary!(__tmp_15: Value<std_basic_string_view_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_16: Value<std_basic_string_view_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_15 = Rc::new(RefCell::new({
                            __invoke_17(
                                LvalueRef::bind((proj_).clone()),
                                LvalueRef::bind((lhs_).clone()),
                            )
                        }))
                    );
                    temporary!(
                        __tmp_16 = Rc::new(RefCell::new({
                            __invoke_17(
                                LvalueRef::bind((proj_).clone()),
                                LvalueRef::bind((rhs_).clone()),
                            )
                        }))
                    );
                    __invoke_12(
                        LvalueRef::bind((comp_).clone()),
                        RvalueRef::bind(__tmp_15.as_pointer()),
                        RvalueRef::bind(__tmp_16.as_pointer()),
                    )
                }
            };
        }
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___sort_fn {}
impl std_ranges___sort_fn {
    pub fn operator_call_1_class___gnu_cxx___normal_iterator_class_std_unique_ptr_struct_Person__ptr__class_std_vector_class_std_unique_ptr_struct_Person______class___gnu_cxx___normal_iterator_class_std_unique_ptr_struct_Person__ptr__class_std_vector_class_std_unique_ptr_struct_Person______struct_std_greater_void__class__lambda_at_callback_styles_cpp_45_21_(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__>>,
        first_: ParameterObject<
            RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__>,
        >,
        last_: ParameterObject<
            RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__>,
        >,
        comp_: std_greater_void_,
        proj_: FnPtr<
            fn(LvalueRef<Const<std_unique_ptr_Person__std_default_delete_Person__>>) -> i32,
        >,
    ) {
        let first_ = first_.as_pointer();
        let last_ = last_.as_pointer();
        let this = this.const_cast();
        let comp_: Value<std_greater_void_> = Rc::new(RefCell::new(comp_));
        let proj_: Value<
            FnPtr<fn(LvalueRef<Const<std_unique_ptr_Person__std_default_delete_Person__>>) -> i32>,
        > = Rc::new(RefCell::new(proj_));
        object!(
            lasti_,
            RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__>,
            |lasti_| {
                temporary!(__tmp_17: Value<RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_18: Value<RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_17,
                        Constructor::construct(
                            __tmp_17.as_pointer(),
                            (((first_).clone()).bind_lvalue_const(),)
                        )
                    );
                    temporary!(
                        __tmp_18,
                        Constructor::construct(
                            __tmp_18.as_pointer(),
                            (((last_).clone()).bind_lvalue_const(),)
                        )
                    );
                    std_ranges___next_fn :: operator_call_3_class___gnu_cxx___normal_iterator_class_std_unique_ptr_struct_Person__ptr__class_std_vector_class_std_unique_ptr_struct_Person______class___gnu_cxx___normal_iterator_class_std_unique_ptr_struct_Person__ptr__class_std_vector_class_std_unique_ptr_struct_Person_____ ( LvalueRef::bind(next_7.with(|v| v.as_pointer()) ) , lasti_.clone() , ParameterObject::bind(__tmp_17.as_pointer()) , ParameterObject::bind(__tmp_18.as_pointer()) , )
                }
            }
        );
        {
            temporary!(__tmp_19: Value<RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_20: Value<RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_19,
                    Constructor::construct(
                        __tmp_19.as_pointer(),
                        (((first_).clone()).bind_rvalue(),)
                    )
                );
                temporary!(
                    __tmp_20,
                    Constructor::construct(
                        __tmp_20.as_pointer(),
                        ((lasti_.as_pointer()).bind_lvalue_const(),)
                    )
                );
                sort_21(
                    ParameterObject::bind(__tmp_19.as_pointer()),
                    ParameterObject::bind(__tmp_20.as_pointer()),
                    {
                        __make_comp_proj_19(
                            LvalueRef::bind(comp_.as_pointer()),
                            LvalueRef::bind(proj_.as_pointer()),
                        )
                    },
                )
            }
        };
        Constructor::construct(__return.clone(), ((lasti_.as_pointer()).bind_rvalue(),));
        return;
    }
    pub fn operator_call_1_class___gnu_cxx___normal_iterator_class_std_unique_ptr_struct_Person__ptr__class_std_vector_class_std_unique_ptr_struct_Person______class___gnu_cxx___normal_iterator_class_std_unique_ptr_struct_Person__ptr__class_std_vector_class_std_unique_ptr_struct_Person______struct_std_ranges_less_class__lambda_at_callback_styles_cpp_48_21_(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__>>,
        first_: ParameterObject<
            RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__>,
        >,
        last_: ParameterObject<
            RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__>,
        >,
        comp_: std_ranges_less,
        proj_: FnPtr<Generic>,
    ) {
        let first_ = first_.as_pointer();
        let last_ = last_.as_pointer();
        let this = this.const_cast();
        let comp_: Value<std_ranges_less> = Rc::new(RefCell::new(comp_));
        let proj_: Value<FnPtr<Generic>> = Rc::new(RefCell::new(proj_));
        object!(
            lasti_,
            RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__>,
            |lasti_| {
                temporary!(__tmp_21: Value<RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_22: Value<RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_21,
                        Constructor::construct(
                            __tmp_21.as_pointer(),
                            (((first_).clone()).bind_lvalue_const(),)
                        )
                    );
                    temporary!(
                        __tmp_22,
                        Constructor::construct(
                            __tmp_22.as_pointer(),
                            (((last_).clone()).bind_lvalue_const(),)
                        )
                    );
                    std_ranges___next_fn :: operator_call_3_class___gnu_cxx___normal_iterator_class_std_unique_ptr_struct_Person__ptr__class_std_vector_class_std_unique_ptr_struct_Person______class___gnu_cxx___normal_iterator_class_std_unique_ptr_struct_Person__ptr__class_std_vector_class_std_unique_ptr_struct_Person_____ ( LvalueRef::bind(next_7.with(|v| v.as_pointer()) ) , lasti_.clone() , ParameterObject::bind(__tmp_21.as_pointer()) , ParameterObject::bind(__tmp_22.as_pointer()) , )
                }
            }
        );
        {
            temporary!(__tmp_23: Value<RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_24: Value<RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_23,
                    Constructor::construct(
                        __tmp_23.as_pointer(),
                        (((first_).clone()).bind_rvalue(),)
                    )
                );
                temporary!(
                    __tmp_24,
                    Constructor::construct(
                        __tmp_24.as_pointer(),
                        ((lasti_.as_pointer()).bind_lvalue_const(),)
                    )
                );
                sort_22(
                    ParameterObject::bind(__tmp_23.as_pointer()),
                    ParameterObject::bind(__tmp_24.as_pointer()),
                    {
                        __make_comp_proj_20(
                            LvalueRef::bind(comp_.as_pointer()),
                            LvalueRef::bind(proj_.as_pointer()),
                        )
                    },
                )
            }
        };
        Constructor::construct(__return.clone(), ((lasti_.as_pointer()).bind_rvalue(),));
        return;
    }
    pub fn operator_call_2_class_std_vector_class_std_unique_ptr_struct_Person____ref_struct_std_greater_void__class__lambda_at_callback_styles_cpp_45_21_(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__>>,
        r_: LvalueRef<CxxVector<std_unique_ptr_Person__std_default_delete_Person__>>,
        mut comp_: std_greater_void_,
        proj_: FnPtr<
            fn(LvalueRef<Const<std_unique_ptr_Person__std_default_delete_Person__>>) -> i32,
        >,
    ) {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        let proj_: Value<
            FnPtr<fn(LvalueRef<Const<std_unique_ptr_Person__std_default_delete_Person__>>) -> i32>,
        > = Rc::new(RefCell::new(proj_));
        {
            temporary!(__tmp_25: Value<RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_26: Value<RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __object = (this).clone();
                temporary!(__tmp_25, std_ranges___access__Begin :: operator_call_2_class_std_vector_class_std_unique_ptr_struct_Person____ref ( LvalueRef::bind(begin_1.with(|v| v.as_pointer()) ) , __tmp_25.as_pointer() , LvalueRef ::bind ( (r_ ).clone() ) , ) );
                temporary!(__tmp_26, std_ranges___access__End :: operator_call_2_class_std_vector_class_std_unique_ptr_struct_Person____ref ( LvalueRef::bind(end_2.with(|v| v.as_pointer()) ) , __tmp_26.as_pointer() , LvalueRef ::bind ( (r_ ).clone() ) , ) );
                std_ranges___sort_fn :: operator_call_1_class___gnu_cxx___normal_iterator_class_std_unique_ptr_struct_Person__ptr__class_std_vector_class_std_unique_ptr_struct_Person______class___gnu_cxx___normal_iterator_class_std_unique_ptr_struct_Person__ptr__class_std_vector_class_std_unique_ptr_struct_Person______struct_std_greater_void__class__lambda_at_callback_styles_cpp_45_21_ ( LvalueRef::bind(__object) , __return.clone() , ParameterObject::bind(__tmp_25.as_pointer()) , ParameterObject::bind(__tmp_26.as_pointer()) , comp_ , { (*proj_.borrow()) .move_from()  } , )
            }
        };
        return;
    }
    pub fn operator_call_2_class_std_vector_class_std_unique_ptr_struct_Person____ref_struct_std_ranges_less_class__lambda_at_callback_styles_cpp_48_21_(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__>>,
        r_: LvalueRef<CxxVector<std_unique_ptr_Person__std_default_delete_Person__>>,
        mut comp_: std_ranges_less,
        proj_: FnPtr<Generic>,
    ) {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        let proj_: Value<FnPtr<Generic>> = Rc::new(RefCell::new(proj_));
        {
            temporary!(__tmp_27: Value<RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_28: Value<RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __object = (this).clone();
                temporary!(__tmp_27, std_ranges___access__Begin :: operator_call_2_class_std_vector_class_std_unique_ptr_struct_Person____ref ( LvalueRef::bind(begin_1.with(|v| v.as_pointer()) ) , __tmp_27.as_pointer() , LvalueRef ::bind ( (r_ ).clone() ) , ) );
                temporary!(__tmp_28, std_ranges___access__End :: operator_call_2_class_std_vector_class_std_unique_ptr_struct_Person____ref ( LvalueRef::bind(end_2.with(|v| v.as_pointer()) ) , __tmp_28.as_pointer() , LvalueRef ::bind ( (r_ ).clone() ) , ) );
                std_ranges___sort_fn :: operator_call_1_class___gnu_cxx___normal_iterator_class_std_unique_ptr_struct_Person__ptr__class_std_vector_class_std_unique_ptr_struct_Person______class___gnu_cxx___normal_iterator_class_std_unique_ptr_struct_Person__ptr__class_std_vector_class_std_unique_ptr_struct_Person______struct_std_ranges_less_class__lambda_at_callback_styles_cpp_48_21_ ( LvalueRef::bind(__object) , __return.clone() , ParameterObject::bind(__tmp_27.as_pointer()) , ParameterObject::bind(__tmp_28.as_pointer()) , comp_ , { (*proj_.borrow()) .move_from()  } , )
            }
        };
        return;
    }
}
thread_local!(
    pub static sort_23: Value<std_ranges___sort_fn> =
        Rc::new(RefCell::new(<std_ranges___sort_fn>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___max_element_fn {}
impl std_ranges___max_element_fn {
    pub fn operator_call_1_class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char______class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char______class__lambda_at_callback_styles_cpp_71_16__struct_std_ranges_less(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<Vec<i8>>>,
        first_: ParameterObject<RandomAccessIterator<Vec<i8>>>,
        last_: ParameterObject<RandomAccessIterator<Vec<i8>>>,
        comp_: std_ranges_less,
        proj_: FnPtr<fn(std_basic_string_view_char__std_char_traits_char__) -> usize>,
    ) {
        let first_ = first_.as_pointer();
        let last_ = last_.as_pointer();
        let this = this.const_cast();
        let comp_: Value<std_ranges_less> = Rc::new(RefCell::new(comp_));
        let proj_: Value<FnPtr<fn(std_basic_string_view_char__std_char_traits_char__) -> usize>> =
            Rc::new(RefCell::new(proj_));
        if Cpp17EqualityComparable::is_equal(
            ((first_).clone()).bind_lvalue_const(),
            ((last_).clone()).bind_lvalue_const(),
        ) {
            Constructor::construct(__return.clone(), (((first_).clone()).bind_rvalue(),));
            return;
        }
        object!(i_, RandomAccessIterator<Vec<i8>>, |i_| {
            Constructor::construct(i_.clone(), (((first_).clone()).bind_lvalue_const(),))
        });
        'loop_: while NotEqualComparable::is_not_equal(
            (PrefixIncrement::prefix_increment((i_.as_pointer()).bind_lvalue()).as_pointer())
                .bind_lvalue_const(),
            ((last_).clone()).bind_lvalue_const(),
        ) {
            if {
                temporary!(__tmp_29: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_30: Value<u64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_29 = Rc::new(RefCell::new({
                            __invoke_13(
                                LvalueRef::bind(proj_.as_pointer()),
                                LvalueRef::bind(
                                    (Indirection::indirection(
                                        ((first_).clone()).bind_lvalue_const(),
                                    ))
                                    .as_pointer(),
                                ),
                            )
                        }))
                    );
                    temporary!(
                        __tmp_30 = Rc::new(RefCell::new({
                            __invoke_13(
                                LvalueRef::bind(proj_.as_pointer()),
                                LvalueRef::bind(
                                    (Indirection::indirection(
                                        (i_.as_pointer()).bind_lvalue_const(),
                                    ))
                                    .as_pointer(),
                                ),
                            )
                        }))
                    );
                    __invoke_15(
                        LvalueRef::bind(comp_.as_pointer()),
                        RvalueRef::bind(__tmp_29.as_pointer()),
                        RvalueRef::bind(__tmp_30.as_pointer()),
                    )
                }
            } {
                CopyAssignable::copy_assign(
                    ((first_).clone()).bind_lvalue(),
                    (i_.as_pointer()).bind_lvalue_const(),
                )
                .as_pointer();
            }
        }
        Constructor::construct(__return.clone(), (((first_).clone()).bind_rvalue(),));
        return;
    }
    pub fn operator_call_2_class_std_vector_class_std_basic_string_char____ref_class__lambda_at_callback_styles_cpp_71_16__struct_std_ranges_less(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<Vec<i8>>>,
        r_: LvalueRef<CxxVector<Vec<i8>>>,
        mut comp_: std_ranges_less,
        proj_: FnPtr<fn(std_basic_string_view_char__std_char_traits_char__) -> usize>,
    ) {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        let proj_: Value<FnPtr<fn(std_basic_string_view_char__std_char_traits_char__) -> usize>> =
            Rc::new(RefCell::new(proj_));
        {
            temporary!(__tmp_31: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_32: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __object = (this).clone();
                temporary!(__tmp_31, std_ranges___access__Begin :: operator_call_2_class_std_vector_class_std_basic_string_char____ref ( LvalueRef::bind(begin_1.with(|v| v.as_pointer()) ) , __tmp_31.as_pointer() , LvalueRef ::bind ( (r_ ).clone() ) , ) );
                temporary!(__tmp_32, std_ranges___access__End :: operator_call_2_class_std_vector_class_std_basic_string_char____ref ( LvalueRef::bind(end_2.with(|v| v.as_pointer()) ) , __tmp_32.as_pointer() , LvalueRef ::bind ( (r_ ).clone() ) , ) );
                std_ranges___max_element_fn :: operator_call_1_class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char______class___gnu_cxx___normal_iterator_class_std_basic_string_char__ptr__class_std_vector_class_std_basic_string_char______class__lambda_at_callback_styles_cpp_71_16__struct_std_ranges_less ( LvalueRef::bind(__object) , __return.clone() , ParameterObject::bind(__tmp_31.as_pointer()) , ParameterObject::bind(__tmp_32.as_pointer()) , comp_ , { (*proj_.borrow()) .move_from()  } , )
            }
        };
        return;
    }
}
thread_local!(
    pub static max_element_24: Value<std_ranges___max_element_fn> =
        Rc::new(RefCell::new(<std_ranges___max_element_fn>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_allocator_arg_t {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_mapped {}
pub fn __cpp2rust_new_node_25(
    allocator: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    args: LvalueRef<Const<Vec<i8>>>,
) -> Ptr<std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___>
{
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___  as ZeroInitialization>::zero_init());
            std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___::constructor_1_1(__p.clone(), LvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_26(
    allocator: LvalueRef<Const<CxxAllocator<Ptr<i8>>>>,
    args: LvalueRef<Const<Ptr<i8>>>,
) -> Ptr<Ptr<i8>> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return Ptr::alloc(args.read());
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_27 ( allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)> >>, args: LvalueRef<Const<(Value<Vec<i8>>, Value<i32>) >>, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ >{
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__::constructor_1_1(__p.clone(), LvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_28 ( allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<std_function_int__int__>)> >>, args: LvalueRef<Const<(Value<Vec<i8>>, Value<std_function_int__int__>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____ >{
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____::constructor_1_1(__p.clone(), LvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_29 ( allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<std_function_int__int__>)> >>, args_1: RvalueRef<std___cpp2rust_mapped >, args_2: RvalueRef<Vec<i8> >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____ >{
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____::constructor_2_2(__p.clone(), {  *args_1.upgrade().deref()   }, RvalueRef::bind((args_2 ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_30 ( allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)> >>, args: LvalueRef<(Value<Vec<i8>>, Value<i32>) >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ >{
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__::constructor_1_2(__p.clone(), LvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_31 ( allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)> >>, args: RvalueRef<(Value<Vec<i8>>, Value<i32>) >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ >{
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__  as ZeroInitialization>::zero_init());
            std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__::constructor_1_3(__p.clone(), RvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}pub fn __cpp2rust_new_node_32 ( allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<std_function_int__int__>)> >>, args: RvalueRef<(Value<Vec<i8>>, Value<std_function_int__int__>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____ >{
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____  as ZeroInitialization>::zero_init());
            std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____::constructor_1_3(__p.clone(), RvalueRef::bind((args ).clone() )) ;
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_element_33(
    allocator: LvalueRef<Const<CxxAllocator<Ptr<i8>>>>,
    args: LvalueRef<Const<Ptr<i8>>>,
) -> Ptr<Ptr<i8>> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            __cpp2rust_new_node_26(
                LvalueRef::bind((allocator).clone()),
                LvalueRef::bind((args).clone()),
            )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_34(
    allocator: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    mut object : Ptr< std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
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
pub fn __cpp2rust_delete_35(
    allocator: LvalueRef<Const<CxxAllocator<Ptr<i8>>>>,
    mut object: Ptr<Ptr<i8>>,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_delete_36(
    allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>>,
    mut object : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ >,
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
pub fn __cpp2rust_delete_37(
    allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<std_function_int__int__>)>>>,
    mut object : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____ >,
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
pub fn __cpp2rust_copied_38(
    __return: Ptr<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>,
    allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_copied_39(
    __return: Ptr<CxxAllocator<(Value<Vec<i8>>, Value<std_function_int__int__>)>>,
    allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<std_function_int__int__>)>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_40(
    a: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_41(
    a: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<std_function_int__int__>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<std_function_int__int__>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_42(
    a: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_43(
    a: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<std_function_int__int__>)>>>,
    b: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<std_function_int__int__>)>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_move_allocator_44(
    allocator: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>,
    other: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_move_allocator_45(
    allocator: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<std_function_int__int__>)>>,
    other: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<std_function_int__int__>)>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_copy_allocator_46(
    allocator: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>,
    other: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
pub fn __cpp2rust_copy_allocator_47(
    allocator: LvalueRef<CxxAllocator<(Value<Vec<i8>>, Value<std_function_int__int__>)>>,
    other: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<std_function_int__int__>)>>>,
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
pub struct std_equal_to_void_ {}
impl std_equal_to_void_ {
    pub fn operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Vec<i8>>>,
        b: LvalueRef<Const<Vec<i8>>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return (&(*a.upgrade().deref())) == (&(*b.upgrade().deref()));
    }
    pub fn operator_call_1_const_class_std_basic_string_view_char__ref_const_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
        b: LvalueRef<Const<Vec<i8>>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return {
            operator_eq_48({ (*a.upgrade().deref()).clone() }, {
                basic_string_convert_14(LvalueRef::bind((b).clone()))
            })
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_greater_void_ {}
impl std_greater_void_ {
    pub fn operator_call_1_int_int(
        this: LvalueRef<Const<Self>>,
        a: RvalueRef<i32>,
        b: RvalueRef<i32>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.as_pointer();
        let b = b.as_pointer();
        return { a.read() } > { b.read() };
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
pub struct std_negate_int_ {}
impl std_negate_int_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, a: LvalueRef<Const<i32>>) -> i32 {
        let this = this.const_cast();
        let a = a.const_cast();
        return -(a.read());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_
{}
impl std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_ { pub fn key ( value: LvalueRef<Const<(Value<Vec<i8>>, Value<i32>) >>, ) -> LvalueRef<Const<Vec<i8> >> { let value = value.const_cast(); return LvalueRef ::bind ( ( *value.upgrade().deref()  ).0 .as_pointer() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int___
{}
impl std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int___ { pub fn key ( value: LvalueRef<Const<(Value<Vec<i8>>, Value<std_function_int__int__>) >>, ) -> LvalueRef<Const<Vec<i8> >> { let value = value.const_cast(); return LvalueRef ::bind ( ( *value.upgrade().deref()  ).0 .as_pointer() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { #[offset(0)] #[byte_size(8)] pub __node_ : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > , #[offset(8)] #[byte_size(8)] pub __allocator_ : Ptr< CxxAllocator<(Value<Vec<i8>>, Value<i32>)> > , }
impl std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >, ) { let other = other.as_pointer(); field!(this, __node_).write(field!(other, __node_).cloned() ); field!(this, __allocator_).write(field!(other, __allocator_).cloned() ); field!(other, __node_) .write( Ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > = field!(this , __node_).cloned() ;
;
;
field!(this , __node_) .write( field!(other, __node_).cloned() ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<Vec<i8>>, Value<i32>)> > = field!(this , __allocator_).cloned() ;
;
;
field!(this , __allocator_) .write( field!(other, __allocator_).cloned() ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
if   this != ( other )   {   { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( field!(this , __node_).cloned() ).is_null() ) {   { __cpp2rust_delete_36 ( LvalueRef ::bind ( field!(this , __allocator_).cloned() ) , field!(this , __node_).cloned() , ) }   ;
} { let __p = field!(this , __allocator_).cloned() ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { __node_ : Ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<Vec<i8>>, Value<i32>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____ { #[offset(0)] #[byte_size(8)] pub __node_ : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____ > , #[offset(8)] #[byte_size(8)] pub __allocator_ : Ptr< CxxAllocator<(Value<Vec<i8>>, Value<std_function_int__int__>)> > , }
impl std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_3(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____ >, ) { let other = other.as_pointer(); field!(this, __node_).write(field!(other, __node_).cloned() ); field!(this, __allocator_).write(field!(other, __allocator_).cloned() ); field!(other, __node_) .write( Ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____>::null() ) ;
field!(other, __allocator_) .write( Ptr::<CxxAllocator<(Value<Vec<i8>>, Value<std_function_int__int__>)>>::null() ) ;
} pub fn swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); let mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____ > = field!(this , __node_).cloned() ;
;
;
field!(this , __node_) .write( field!(other, __node_).cloned() ) ;
field!(other, __node_) .write( (node ).clone() ) ;
let mut allocator : Ptr< CxxAllocator<(Value<Vec<i8>>, Value<std_function_int__int__>)> > = field!(this , __allocator_).cloned() ;
;
;
field!(this , __allocator_) .write( field!(other, __allocator_).cloned() ) ;
field!(other, __allocator_) .write( (allocator ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____ >, ) -> LvalueRef<std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____ > { let this = this.as_pointer(); let other = other.as_pointer(); object!(taken, std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____::constructor_3(RvalueRef::bind((other ).clone() ))); ;
;
if   this != ( other )   {   { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____::swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( taken .as_pointer() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl Destructible for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); if ! ( ( field!(this , __node_).cloned() ).is_null() ) {   { __cpp2rust_delete_37 ( LvalueRef ::bind ( field!(this , __allocator_).cloned() ) , field!(this , __node_).cloned() , ) }   ;
} { let __p = field!(this , __allocator_).cloned() ;
if !__p.is_null() { Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone())); __p.delete(); } } ;
} }
impl Default for std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____ { fn default() -> Self { { std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____ { __node_ : Ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____>::null() , __allocator_ : Ptr::<CxxAllocator<(Value<Vec<i8>>, Value<std_function_int__int__>)>>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ , }
impl std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false___std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____ { position : <std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______ { #[offset(0)] #[byte_size(8)] pub position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_ , #[offset(8)] pub inserted : bool , #[offset(16)] #[byte_size(16)] pub node : std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____ , }
impl std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______ { pub  fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______ >, ) { let _a0 = _a0.as_pointer(); field!(this, position).write({ (*_a0.upgrade().deref()) . position .clone() } ); field!(this, inserted).write({ (*_a0.upgrade().deref()) . inserted  } ); std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____::constructor_3(field_ptr!(this, node), RvalueRef::bind(field_ptr!(_a0 , node) )) ;
} pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______ { fn default() -> Self { { std___cpp2rust_insert_return_std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false___std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______ { position : <std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_ >::default() , inserted : false , node : <std___cpp2rust_node_handle_std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____ >::default() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_deque_iterator_const_char_ptr__false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __slots_: Ptr<Ptr<Ptr<i8>>>,
    #[offset(8)]
    pub __mask_: usize,
    #[offset(16)]
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_const_char_ptr__false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        mut slots: Ptr<Ptr<Ptr<i8>>>,
        mut mask: usize,
        mut position: usize,
    ) {
        field!(this, __slots_).write((slots).clone());
        field!(this, __mask_).write(mask);
        field!(this, __position_).write(position);
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Ptr<i8>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            elem!(
                field!(this, __slots_).cloned(),
                field!(this, __position_).read() & field!(this, __mask_).read()
            )
            .read(),
        );
    }
    pub fn operator_index(this: LvalueRef<Const<Self>>, mut n: isize) -> LvalueRef<Ptr<i8>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            elem!(
                field!(this, __slots_).cloned(),
                ((field!(this, __position_).read()).wrapping_add(n as usize))
                    & field!(this, __mask_).read()
            )
            .read(),
        );
    }
    pub fn operator_inc_7(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_deque_iterator_const_char_ptr__false_> {
        let this = this.as_pointer();
        field!(this, __position_).with_mut(|__v| {
            __v.prefix_inc();
        });
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_8(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_deque_iterator_const_char_ptr__false_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_deque_iterator_const_char_ptr__false_ =
            (*this.upgrade().deref()).clone();
        field!(this, __position_).with_mut(|__v| {
            __v.prefix_inc();
        });
        return old;
    }
    pub fn operator_dec_9(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_deque_iterator_const_char_ptr__false_> {
        let this = this.as_pointer();
        field!(this, __position_).with_mut(|__v| {
            __v.prefix_dec();
        });
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_dec_10(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_deque_iterator_const_char_ptr__false_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_deque_iterator_const_char_ptr__false_ =
            (*this.upgrade().deref()).clone();
        field!(this, __position_).with_mut(|__v| {
            __v.prefix_dec();
        });
        return old;
    }
    pub fn operator_add_assign(
        this: LvalueRef<Self>,
        mut n: isize,
    ) -> LvalueRef<std___cpp2rust_deque_iterator_const_char_ptr__false_> {
        let this = this.as_pointer();
        field!(this, __position_)
            .write({ (field!(this, __position_).read()).wrapping_add(n as usize) });
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_sub_assign(
        this: LvalueRef<Self>,
        mut n: isize,
    ) -> LvalueRef<std___cpp2rust_deque_iterator_const_char_ptr__false_> {
        let this = this.as_pointer();
        field!(this, __position_)
            .write({ (field!(this, __position_).read()).wrapping_sub(n as usize) });
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_add(
        this: LvalueRef<Const<Self>>,
        mut n: isize,
    ) -> std___cpp2rust_deque_iterator_const_char_ptr__false_ {
        let this = this.const_cast();
        return {
            let __v: Value<std___cpp2rust_deque_iterator_const_char_ptr__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_deque_iterator_const_char_ptr__false_::constructor_2(
                __v.as_pointer(),
                field!(this, __slots_).cloned(),
                field!(this, __mask_).read(),
                (field!(this, __position_).read()).wrapping_add(n as usize),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn operator_sub(
        this: LvalueRef<Const<Self>>,
        mut n: isize,
    ) -> std___cpp2rust_deque_iterator_const_char_ptr__false_ {
        let this = this.const_cast();
        return {
            let __v: Value<std___cpp2rust_deque_iterator_const_char_ptr__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_deque_iterator_const_char_ptr__false_::constructor_2(
                __v.as_pointer(),
                field!(this, __slots_).cloned(),
                field!(this, __mask_).read(),
                (field!(this, __position_).read()).wrapping_sub(n as usize),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
}
impl IteratorTraits for std___cpp2rust_deque_iterator_const_char_ptr__false_ {
    type DifferenceType = isize;
    type ValueType = Ptr<i8>;
    type Pointer = Ptr<Ptr<i8>>;
    type Reference = LvalueRef<Ptr<i8>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
impl Default for std___cpp2rust_deque_iterator_const_char_ptr__false_ {
    fn default() -> Self {
        {
            std___cpp2rust_deque_iterator_const_char_ptr__false_ {
                __slots_: Ptr::<Ptr<Ptr<i8>>>::null(),
                __mask_: 0_usize,
                __position_: 0_usize,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_deque_iterator_const_char_ptr__true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __slots_: Ptr<Ptr<Ptr<i8>>>,
    #[offset(8)]
    pub __mask_: usize,
    #[offset(16)]
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_const_char_ptr__true_ {}
impl IteratorTraits for std___cpp2rust_deque_iterator_const_char_ptr__true_ {
    type DifferenceType = isize;
    type ValueType = Ptr<i8>;
    type Pointer = Ptr<Ptr<i8>>;
    type Reference = LvalueRef<Const<Ptr<i8>>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
pub fn operator_sub_49(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_const_char_ptr__false_>>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_const_char_ptr__false_>>,
) -> isize {
    let a = a.const_cast();
    let b = b.const_cast();
    return ((field!(a, __position_).read()).wrapping_sub(field!(b, __position_).read())) as isize;
}
pub fn operator_eq_50(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_const_char_ptr__false_>>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_const_char_ptr__false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __position_).read() } == { field!(b, __position_).read() };
}
pub fn operator_cmp_51(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_const_char_ptr__false_>>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_const_char_ptr__false_>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
        &({ operator_sub_49(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        &(0_isize),
    ));
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(40)]
pub struct std_deque_const_char_ptr__std_allocator_const_char_ptr__ {
    #[offset(0)]
    #[byte_size(8)]
    slots_: Ptr<Ptr<Ptr<i8>>>,
    #[offset(8)]
    capacity_: usize,
    #[offset(16)]
    first_: usize,
    #[offset(24)]
    size_: usize,
    #[offset(32)]
    #[byte_size(1)]
    allocator_: CxxAllocator<Ptr<i8>>,
}
impl std_deque_const_char_ptr__std_allocator_const_char_ptr__ {
    pub fn constructor_6(
        this: Ptr<Self>,
        values: ParameterObject<CxxInitializerList<Ptr<i8>>>,
        allocator: LvalueRef<Const<CxxAllocator<Ptr<i8>>>>,
    ) {
        let values = values.as_pointer();
        let allocator = allocator.const_cast();
        field!(this, slots_).write(Ptr::<Ptr<Ptr<i8>>>::null());
        field!(this, capacity_).write(0_usize);
        field!(this, first_).write(0_usize);
        field!(this, size_).write(0_usize);
        field!(this, allocator_).write(Default::default());
        {
            std_deque_const_char_ptr__std_allocator_const_char_ptr__::__append_70_const_char_ptrconst_ptr ( LvalueRef::bind(this.clone()) ,  { ( *values.upgrade().deref()  ).begin() }  ,  { ( *values.upgrade().deref()  ).end() }  , )
        };
    }
    pub fn begin_19(this: LvalueRef<Self>) -> std___cpp2rust_deque_iterator_const_char_ptr__false_ {
        let this = this.as_pointer();
        return {
            std_deque_const_char_ptr__std_allocator_const_char_ptr__::__iterator(
                LvalueRef::bind(this.clone()),
                0_usize,
            )
        };
    }
    pub fn end_22(this: LvalueRef<Self>) -> std___cpp2rust_deque_iterator_const_char_ptr__false_ {
        let this = this.as_pointer();
        return {
            std_deque_const_char_ptr__std_allocator_const_char_ptr__::__iterator(
                LvalueRef::bind(this.clone()),
                field!(this, size_).read(),
            )
        };
    }
    pub fn operator_index_37(this: LvalueRef<Self>, mut i: usize) -> LvalueRef<Ptr<i8>> {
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
    pub fn push_back_45(this: LvalueRef<Self>, value: LvalueRef<Const<Ptr<i8>>>) {
        let this = this.as_pointer();
        let value = value.const_cast();
        {
            std_deque_const_char_ptr__std_allocator_const_char_ptr__::__link_back(
                LvalueRef::bind(this.clone()),
                {
                    std_deque_const_char_ptr__std_allocator_const_char_ptr__::__new_63_const_char_ptrconst_ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (value ).clone() ) , )
                },
            )
        };
    }
    pub fn pop_front(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_deque_const_char_ptr__std_allocator_const_char_ptr__::__delete(
                LvalueRef::bind(this.clone()),
                elem!(
                    field!(this, slots_).cloned(),
                    field!(this, first_).read()
                        & ((field!(this, capacity_).read()).wrapping_sub(1_usize))
                )
                .read(),
            )
        };
        field!(this, first_).with_mut(|__v| {
            __v.prefix_inc();
        });
        field!(this, size_).with_mut(|__v| {
            __v.prefix_dec();
        });
    }
    pub fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        'loop_: while field!(this, size_).read() > 0_usize {
            {
                std_deque_const_char_ptr__std_allocator_const_char_ptr__::pop_front(
                    LvalueRef::bind(this.clone()),
                )
            };
        }
    }
    fn __delete(this: LvalueRef<Self>, mut value: Ptr<Ptr<i8>>) {
        let this = this.as_pointer();
        {
            __cpp2rust_delete_35(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                (value).clone(),
            )
        };
    }
    fn __iterator(
        this: LvalueRef<Const<Self>>,
        mut index: usize,
    ) -> std___cpp2rust_deque_iterator_const_char_ptr__false_ {
        let this = this.const_cast();
        return {
            let __v: Value<std___cpp2rust_deque_iterator_const_char_ptr__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_deque_iterator_const_char_ptr__false_::constructor_2(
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
        let mut slots: Ptr<Ptr<Ptr<i8>>> = Ptr::alloc_array(
            (0..capacity)
                .map(|_| Ptr::<Ptr<i8>>::null())
                .collect::<Box<[Ptr<Ptr<i8>>]>>(),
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
    fn __link_back(this: LvalueRef<Self>, mut value: Ptr<Ptr<i8>>) {
        let this = this.as_pointer();
        {
            std_deque_const_char_ptr__std_allocator_const_char_ptr__::__reserve_one(
                LvalueRef::bind(this.clone()),
            )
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
    fn __new_63_const_char_ptrconst_ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<Ptr<i8>>>,
    ) -> Ptr<Ptr<i8>> {
        let this = this.as_pointer();
        let args = args.const_cast();
        return {
            __cpp2rust_new_element_33(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                LvalueRef::bind((args).clone()),
            )
        };
    }
    fn __append_70_const_char_ptrconst_ptr(
        this: LvalueRef<Self>,
        mut first: Ptr<Ptr<i8>>,
        mut last: Ptr<Ptr<i8>>,
    ) {
        let this = this.as_pointer();
        'loop_: while { (first).clone() } != { (last).clone() } {
            {
                std_deque_const_char_ptr__std_allocator_const_char_ptr__::push_back_45(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((first).clone()),
                )
            };
            first.prefix_inc();
        }
    }
}
impl Destructible for std_deque_const_char_ptr__std_allocator_const_char_ptr__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_deque_const_char_ptr__std_allocator_const_char_ptr__::clear(LvalueRef::bind(
                this.clone(),
            ))
        };
        field!(this, slots_).cloned().delete();
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char___ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_hash_std_basic_string_view_char__std_char_traits_char___ {}
impl std_hash_std_basic_string_view_char__std_char_traits_char___ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        chars: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
    ) -> usize {
        let this = this.const_cast();
        let chars = chars.const_cast();
        return {
            temporary!(__tmp_33: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            StringHash::hash(
                &(*temporary!(
                    __tmp_33 = Rc::new(RefCell::new({
                        let mut __tmp_34 = {
                            {
                                std_basic_string_view_char__std_char_traits_char__::data(
                                    LvalueRef::bind((chars).clone()),
                                )
                            }
                        };
                        let mut __tmp_35 = {
                            {
                                std_basic_string_view_char__std_char_traits_char__::size(
                                    LvalueRef::bind((chars).clone()),
                                )
                            }
                        };
                        let mut __v = Vec::with_capacity((__tmp_35) + 1);
                        (__tmp_34).with_slice(__tmp_35, |__s| __v.extend_from_slice(__s));
                        __v.push(0);
                        __v
                    }))
                )
                .upgrade()
                .deref()),
            )
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_type_info {
    #[offset(0)]
    #[byte_size(8)]
    name_: Ptr<i8>,
}
impl std_type_info {
    pub fn constructor_1(this: Ptr<Self>, mut name: Ptr<i8>) {
        field!(this, name_).write((name).clone());
    }
    pub fn name(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field!(this, name_).cloned();
    }
    pub fn before(this: LvalueRef<Const<Self>>, other: LvalueRef<Const<std_type_info>>) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return ({
            std_type_info::__compare(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        }) < 0;
    }
    pub fn hash_code(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        let mut hash: usize = 14695981039346656037_u64 as usize;
        {
            let mut c: Ptr<i8> = field!(this, name_).cloned();
            'loop_: while ((c.read()) as i32) != 0 {
                'for_body: {
                    hash = (({ hash } ^ { ((c.read()) as u8) as usize }) as u64)
                        .wrapping_mul(1099511628211_u64 as u64) as usize;
                }
                c.prefix_inc();
            }
        }
        return hash;
    }
    pub fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return ({
            std_type_info::__compare(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind((other).clone()),
            )
        }) == 0;
    }
    fn __compare(this: LvalueRef<Const<Self>>, other: LvalueRef<Const<std_type_info>>) -> i32 {
        let this = this.const_cast();
        let other = other.const_cast();
        let mut a: Ptr<i8> = field!(this, name_).cloned();
        let mut b: Ptr<i8> = field!(other, name_).cloned();
        'loop_: while (((a.read()) as i32) != 0) && ({ (a.read()) as i32 } == { (b.read()) as i32 })
        {
            a.prefix_inc();
            b.prefix_inc();
        }
        return { ((a.read()) as u8) as i32 } - { ((b.read()) as u8) as i32 };
    }
}
impl std_function_int__int__ {
    pub fn constructor_5_1(this: Ptr<Self>, f: RvalueRef<FnPtr<fn(i64) -> i64>>) {
        let f = f.as_pointer();
        field!(this, callable_).write({
            std_function_int__int__::make_17_class__lambda_at_callback_styles_cpp_69_15_(
                RvalueRef::bind((f).clone()),
            )
        });
    }
}
impl std_function_int__int__ {
    pub fn constructor_5_2(this: Ptr<Self>, f: RvalueRef<std_negate_int_>) {
        let f = f.as_pointer();
        field!(this, callable_).write({
            std_function_int__int__::make_17_struct_std_negate_int_(RvalueRef::bind((f).clone()))
        });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_function_int__int__ {
    #[offset(0)]
    #[byte_size(8)]
    callable_: Ptr<std___cpp2rust_callable_base_int__int_>,
}
impl std_function_int__int__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_3(this: Ptr<Self>, other: LvalueRef<Const<std_function_int__int__>>) {
        let other = other.const_cast();
        field!(this, callable_).write(Ptr::<std___cpp2rust_callable_base_int__int_>::null());
        if !((field!(other, callable_).cloned()).is_null()) {
            let __rhs = {
                std___cpp2rust_callable_base_int__int_::clone_virtual(LvalueRef::bind(
                    field!(other, callable_).cloned(),
                ))
            };
            field!(this, callable_).write(__rhs);
        }
    }
    pub fn constructor_4(this: Ptr<Self>, other: RvalueRef<std_function_int__int__>) {
        let other = other.as_pointer();
        field!(this, callable_).write(field!(other, callable_).cloned());
        field!(other, callable_).write(Ptr::<std___cpp2rust_callable_base_int__int_>::null());
    }
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut args: i32) -> i32 {
        let this = this.const_cast();
        if (field!(this, callable_).cloned()).is_null() {
            std::process::abort();
        }
        return {
            std___cpp2rust_callable_base_int__int_::call_virtual(
                LvalueRef::bind(field!(this, callable_).cloned()),
                args,
            )
        };
    }
    fn make_17_class__lambda_at_callback_styles_cpp_69_15_(
        f: RvalueRef<FnPtr<fn(i64) -> i64>>,
    ) -> Ptr<std___cpp2rust_callable_base_int__int_> {
        let f = f.as_pointer();
        {}
        return ({ let __p = Ptr::alloc(<std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_  as ZeroInitialization>::zero_init()); std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_::constructor_2(__p.clone(), RvalueRef::bind((f ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
    }
    fn make_17_struct_std_negate_int_(
        f: RvalueRef<std_negate_int_>,
    ) -> Ptr<std___cpp2rust_callable_base_int__int_> {
        let f = f.as_pointer();
        {}
        return ({ let __p = Ptr::alloc(<std___cpp2rust_callable_std_negate_int___int__int_  as ZeroInitialization>::zero_init()); std___cpp2rust_callable_std_negate_int___int__int_::constructor_2(__p.clone(), RvalueRef::bind((f ).clone() )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
    }
}
impl Destructible for std_function_int__int__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let __p = field!(this, callable_).cloned();
            if !__p.is_null() {
                let __p = __p.clone();
                let __f = __p.with(|__s| __s.__vptr).get().__delete;
                __f(__p);
            }
        };
    }
}
impl Default for std_function_int__int__ {
    fn default() -> Self {
        {
            std_function_int__int__ {
                callable_: Ptr::<std___cpp2rust_callable_base_int__int_>::null(),
            }
        }
    }
}
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct std___cpp2rust_callable_base_int__int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<std___cpp2rust_callable_base_int__int__VTable>,
}
pub struct std___cpp2rust_callable_base_int__int__VTable {
    pub __type: TypeInfo,
    pub __cast: fn(
        Ptr<std___cpp2rust_callable_base_int__int_>,
        ::std::any::TypeId,
    ) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<std___cpp2rust_callable_base_int__int_>),
    pub __destroy: fn(Ptr<std___cpp2rust_callable_base_int__int_>),
    pub call: fn(LvalueRef<std___cpp2rust_callable_base_int__int_>, i32) -> i32,
    pub clone: fn(
        LvalueRef<Const<std___cpp2rust_callable_base_int__int_>>,
    ) -> Ptr<std___cpp2rust_callable_base_int__int_>,
    pub type_: fn(
        LvalueRef<Const<std___cpp2rust_callable_base_int__int_>>,
    ) -> LvalueRef<Const<std_type_info>>,
}
impl std___cpp2rust_callable_base_int__int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__int__VTable =
        std___cpp2rust_callable_base_int__int__VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_base_int__int_>(
                c"St24__cpp2rust_callable_baseIiJiEE",
            ),
            __cast: |__this, __type| {
                let __p = __this;
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                None
            },
            __delete: |_| pure_virtual_call(),
            __destroy: |_| pure_virtual_call(),
            call: |__this, __a0| pure_virtual_call(),
            clone: |__this| pure_virtual_call(),
            type_: |__this| pure_virtual_call(),
        };
    pub fn call_virtual(this: LvalueRef<std___cpp2rust_callable_base_int__int_>, __a0: i32) -> i32 {
        let __f = this.as_pointer().with(|__s| __s.__vptr).get().call;
        __f(this, __a0)
    }
    pub fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_int__int_>>,
    ) -> Ptr<std___cpp2rust_callable_base_int__int_> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().clone;
        __f(this)
    }
    pub fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_base_int__int_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().type_;
        __f(this)
    }
}
impl std___cpp2rust_callable_base_int__int_ {
    fn delete_virtual(__p: Ptr<std___cpp2rust_callable_base_int__int_>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_int__int_ {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable_base_int__int_>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_base_int__int_ {
    pub fn constructor_2(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_callable_base_int__int_>>,
    ) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_int__int_::__VTABLE_0,
        ));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_int__int_::__VTABLE_0,
        ));
    }
}
impl Destructible for std___cpp2rust_callable_base_int__int_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, __vptr).write(VPtr::new(
            &std___cpp2rust_callable_base_int__int_::__VTABLE_0,
        ));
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
#[byte_size(16)]
pub struct std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_callable_base_int__int_,
    #[offset(8)]
    #[byte_size(1)]
    f_: FnPtr<fn(i64) -> i64>,
}
impl std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__int__VTable =
        std___cpp2rust_callable_base_int__int__VTable {
            __type: TypeInfo::of::<
                std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_,
            >(c"St19__cpp2rust_callableIZ4mainE3$_0iJiEE"),
            __cast: |__this, __type| {
                let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_>(offset_of_field!(std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_, __base));
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type
                    == ::std::any::TypeId::of::<
                        std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_,
                    >()
                {
                    return Some(Box::new(__p.clone()));
                }
                None
            },
            __delete: |__this| {
                let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_>(offset_of_field!(std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_, __base));
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            },
            __destroy: |__this| {
                let __p = (__this).derived_ptr::<std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_>(offset_of_field!(std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_, __base));
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            call: |__this, __a0| {
                std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_::call(LvalueRef::bind((__this.as_pointer()).derived_ptr::<std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_>(offset_of_field!(std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_, __base))), __a0,)
            },
            clone: |__this| {
                std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_::clone(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_>(offset_of_field!(std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_, __base))), )
            },
            type_: |__this| {
                std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_::type_(LvalueRef::bind((__this.const_cast()).derived_ptr::<std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_>(offset_of_field!(std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_, __base))), )
            },
        };
    pub fn call_virtual(
        this: LvalueRef<std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_>,
        __a0: i32,
    ) -> i32 {
        std___cpp2rust_callable_base_int__int_::call_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
    pub fn clone_virtual(
        this: LvalueRef<
            Const<std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_>,
        >,
    ) -> Ptr<std___cpp2rust_callable_base_int__int_> {
        std___cpp2rust_callable_base_int__int_::clone_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn type__virtual(
        this: LvalueRef<
            Const<std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_>,
        >,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_int__int_::type__virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_ {
    fn delete_virtual(
        __p: Ptr<std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_>,
    ) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_ {
    fn destroy_virtual(
        this: LvalueRef<std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_>,
    ) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_ {
    pub fn constructor_1(this: Ptr<Self>, f: LvalueRef<Const<FnPtr<fn(i64) -> i64>>>) {
        let f = f.const_cast();
        std___cpp2rust_callable_base_int__int_::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_::__VTABLE_0,
        ));
        field!(this, f_).write((*f.upgrade().deref()).copy_from());
    }
    pub fn constructor_2(this: Ptr<Self>, f: RvalueRef<FnPtr<fn(i64) -> i64>>) {
        let f = f.as_pointer();
        std___cpp2rust_callable_base_int__int_::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_::__VTABLE_0,
        ));
        field!(this, f_).write((*f.upgrade().deref()).move_from());
    }
    pub fn call(this: LvalueRef<Self>, mut args: i32) -> i32 {
        let this = this.as_pointer();
        {
            return ({ ({ ((*this.upgrade().deref()).f_).clone() }).call((args) as i64) }) as i32;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn clone(this: LvalueRef<Const<Self>>) -> Ptr<std___cpp2rust_callable_base_int__int_> {
        let this = this.const_cast();
        return ({ let __p = Ptr::alloc(<std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_  as ZeroInitialization>::zero_init()); std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_::constructor_1(__p.clone(), LvalueRef::bind(field_ptr!(this , f_) )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
    }
    pub fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            ({ type_info_of_52(Ptr::<i8>::from_string_literal(b"Z4mainE3$_0")) }).const_cast(),
        );
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: LvalueRef<
            Const<std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_>,
        >,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_callable_base_int__int_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_::__VTABLE_0,
        ));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.copy_from());
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_callable_base_int__int_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable__lambda_at_callback_styles_cpp_69_15___int__int_::__VTABLE_0,
        ));
        field!(this, f_).write((*_a0.upgrade().deref()).f_.move_from());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct std___cpp2rust_callable_std_negate_int___int__int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_callable_base_int__int_,
    #[offset(8)]
    #[byte_size(1)]
    f_: std_negate_int_,
}
impl std___cpp2rust_callable_std_negate_int___int__int_ {
    const __VTABLE_0: std___cpp2rust_callable_base_int__int__VTable =
        std___cpp2rust_callable_base_int__int__VTable {
            __type: TypeInfo::of::<std___cpp2rust_callable_std_negate_int___int__int_>(
                c"St19__cpp2rust_callableISt6negateIiEiJiEE",
            ),
            __cast: |__this, __type| {
                let __p = (__this)
                    .derived_ptr::<std___cpp2rust_callable_std_negate_int___int__int_>(
                        offset_of_field!(
                            std___cpp2rust_callable_std_negate_int___int__int_,
                            __base
                        ),
                    );
                if __type == ::std::any::TypeId::of::<()>() {
                    return Some(Box::new(__p.to_any().clone()));
                }
                if __type
                    == ::std::any::TypeId::of::<std___cpp2rust_callable_std_negate_int___int__int_>(
                    )
                {
                    return Some(Box::new(__p.clone()));
                }
                None
            },
            __delete: |__this| {
                let __p = (__this)
                    .derived_ptr::<std___cpp2rust_callable_std_negate_int___int__int_>(
                        offset_of_field!(
                            std___cpp2rust_callable_std_negate_int___int__int_,
                            __base
                        ),
                    );
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            },
            __destroy: |__this| {
                let __p = (__this)
                    .derived_ptr::<std___cpp2rust_callable_std_negate_int___int__int_>(
                        offset_of_field!(
                            std___cpp2rust_callable_std_negate_int___int__int_,
                            __base
                        ),
                    );
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
            },
            call: |__this, __a0| {
                std___cpp2rust_callable_std_negate_int___int__int_::call(
                    LvalueRef::bind(
                        (__this.as_pointer())
                            .derived_ptr::<std___cpp2rust_callable_std_negate_int___int__int_>(
                                offset_of_field!(
                                    std___cpp2rust_callable_std_negate_int___int__int_,
                                    __base
                                ),
                            ),
                    ),
                    __a0,
                )
            },
            clone: |__this| {
                std___cpp2rust_callable_std_negate_int___int__int_::clone(LvalueRef::bind(
                    (__this.const_cast())
                        .derived_ptr::<std___cpp2rust_callable_std_negate_int___int__int_>(
                            offset_of_field!(
                                std___cpp2rust_callable_std_negate_int___int__int_,
                                __base
                            ),
                        ),
                ))
            },
            type_: |__this| {
                std___cpp2rust_callable_std_negate_int___int__int_::type_(LvalueRef::bind(
                    (__this.const_cast())
                        .derived_ptr::<std___cpp2rust_callable_std_negate_int___int__int_>(
                            offset_of_field!(
                                std___cpp2rust_callable_std_negate_int___int__int_,
                                __base
                            ),
                        ),
                ))
            },
        };
    pub fn call_virtual(
        this: LvalueRef<std___cpp2rust_callable_std_negate_int___int__int_>,
        __a0: i32,
    ) -> i32 {
        std___cpp2rust_callable_base_int__int_::call_virtual(
            LvalueRef::bind((this.as_pointer()).map_non_null(|__p| field_ptr!(__p, __base))),
            __a0,
        )
    }
    pub fn clone_virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_std_negate_int___int__int_>>,
    ) -> Ptr<std___cpp2rust_callable_base_int__int_> {
        std___cpp2rust_callable_base_int__int_::clone_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
    pub fn type__virtual(
        this: LvalueRef<Const<std___cpp2rust_callable_std_negate_int___int__int_>>,
    ) -> LvalueRef<Const<std_type_info>> {
        std___cpp2rust_callable_base_int__int_::type__virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl std___cpp2rust_callable_std_negate_int___int__int_ {
    fn delete_virtual(__p: Ptr<std___cpp2rust_callable_std_negate_int___int__int_>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_callable_std_negate_int___int__int_ {
    fn destroy_virtual(this: LvalueRef<std___cpp2rust_callable_std_negate_int___int__int_>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_callable_std_negate_int___int__int_ {
    pub fn constructor_1(this: Ptr<Self>, f: LvalueRef<Const<std_negate_int_>>) {
        let f = f.const_cast();
        std___cpp2rust_callable_base_int__int_::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable_std_negate_int___int__int_::__VTABLE_0,
        ));
        field!(this, f_).write(f.read());
    }
    pub fn constructor_2(this: Ptr<Self>, f: RvalueRef<std_negate_int_>) {
        let f = f.as_pointer();
        std___cpp2rust_callable_base_int__int_::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable_std_negate_int___int__int_::__VTABLE_0,
        ));
        field!(this, f_).write(*f.upgrade().deref());
    }
    pub fn call(this: LvalueRef<Self>, args: i32) -> i32 {
        let this = this.as_pointer();
        let args: Value<i32> = Rc::new(RefCell::new(args));
        {
            return {
                std_negate_int_::operator_call(
                    LvalueRef::bind(field_ptr!(this, f_)),
                    LvalueRef::bind(args.as_pointer()),
                )
            };
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn clone(this: LvalueRef<Const<Self>>) -> Ptr<std___cpp2rust_callable_base_int__int_> {
        let this = this.const_cast();
        return ({ let __p = Ptr::alloc(<std___cpp2rust_callable_std_negate_int___int__int_  as ZeroInitialization>::zero_init()); std___cpp2rust_callable_std_negate_int___int__int_::constructor_1(__p.clone(), LvalueRef::bind(field_ptr!(this , f_) )) ;
__p } ).map_non_null(|__p| field_ptr!(__p, __base)) ;
    }
    pub fn type_(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_type_info>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            ({ type_info_of_52(Ptr::<i8>::from_string_literal(b"St6negateIiE")) }).const_cast(),
        );
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_callable_std_negate_int___int__int_>>,
    ) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_callable_base_int__int_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable_std_negate_int___int__int_::__VTABLE_0,
        ));
        field!(this, f_).write(field!(_a0, f_).read());
    }
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_callable_std_negate_int___int__int_>,
    ) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_callable_base_int__int_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(
            &std___cpp2rust_callable_std_negate_int___int__int_::__VTABLE_0,
        ));
        field!(this, f_).write({ (*_a0.upgrade().deref()).f_ });
    }
}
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
impl std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { pub  fn constructor_1_1(this: Ptr<Self>, args: LvalueRef<Const<(Value<Vec<i8>>, Value<i32>) >>, ) { let args = args.const_cast(); field!(this, __base).write(<std___cpp2rust_hash_link >::default() ); field!(this, code).write(0_usize ); Constructor::construct( field_ptr!(this, value) , (((args ).clone()).bind_lvalue_const(),)) ;
} }
impl std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { pub  fn constructor_1_2(this: Ptr<Self>, args: LvalueRef<(Value<Vec<i8>>, Value<i32>) >, ) { let args = args.as_pointer(); field!(this, __base).write(<std___cpp2rust_hash_link >::default() ); field!(this, code).write(0_usize ); Constructor::construct( field_ptr!(this, value) , (((args ).clone()).bind_lvalue_const(),)) ;
} }
impl std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { pub  fn constructor_1_3(this: Ptr<Self>, args: RvalueRef<(Value<Vec<i8>>, Value<i32>) >, ) { let args = args.as_pointer(); field!(this, __base).write(<std___cpp2rust_hash_link >::default() ); field!(this, code).write(0_usize ); move_keyed_pair( field_ptr!(this, value) , ((args ).clone()).bind_rvalue()) ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, CopyAssignable, MoveAssignable)]
#[byte_size(56)]
pub struct std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__
{
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_hash_link,
    #[offset(8)]
    pub code: usize,
    #[offset(16)]
    #[byte_size(40)]
    pub value: (Value<Vec<i8>>, Value<i32>),
}
impl std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ { pub  fn constructor_6(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ >, ) { let _a0 = _a0.as_pointer(); field!(this, __base).write({ (*_a0.upgrade().deref()) . __base .clone() } ); field!(this, code).write({ (*_a0.upgrade().deref()) . code  } ); move_keyed_pair( field_ptr!(this, value) , (field_ptr!(_a0 , value) ).bind_rvalue()) ;
} }
pub fn __cpp2rust_next_bucket_count_54(mut n: usize) -> usize {
    if n < 14_usize {
        return ({
            let __idx0 = (n) as usize;
            small_55.with(|rc| rc.borrow()[__idx0])
        }) as usize;
    }
    let mut count: usize = (::std::mem::size_of::<[u32; 239]>() as usize)
        .wrapping_div(::std::mem::size_of::<u32>() as usize);
    let mut first: usize = 0_usize;
    'loop_: while count > 0_usize {
        let mut half: usize = (count).wrapping_div(2_usize);
        if (({
            let __idx0 = ((first).wrapping_add(half)) as usize;
            primes_56.with(|rc| rc.borrow()[__idx0])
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
            primes_56.with(|rc| rc.borrow()[__idx0])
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
pub struct std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_hash_link>,
}
impl std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, mut link: Ptr< std___cpp2rust_hash_link > , ) { field!(this, __link_).write((link ).clone() ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(Value<Vec<i8>>, Value<i32>) > { let this = this.const_cast(); return LvalueRef ::bind ( field_ptr!((field!(this , __link_).cloned() ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base))) , value) ) ;
} pub fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> Ptr< (Value<Vec<i8>>, Value<i32>) > { let this = this.const_cast(); return   field_ptr!((field!(this , __link_).cloned() ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base))) , value)   ;
} pub fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > { let this = this.as_pointer(); field!(this , __link_) .write( field!(field!(this , __link_).cloned() , next).cloned() ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = this.as_pointer(); let mut old : std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ = (  * this .upgrade().deref()   ).clone() ;
;
;
field!(this , __link_) .write( field!(field!(this , __link_).cloned() , next).cloned() ) ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<i32>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<i32>) > ; type Reference = LvalueRef<(Value<Vec<i8>>, Value<i32>) >; type IteratorCategory = ForwardIteratorTag ; }
impl Default for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { fn default() -> Self { { std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { __link_ : Ptr::<std___cpp2rust_hash_link>::null() , } } } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_hash_link>,
}
impl std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_ { }
impl IteratorTraits for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<i32>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<i32>) > ; type Reference = LvalueRef<Const<(Value<Vec<i8>>, Value<i32>) >>; type IteratorCategory = ForwardIteratorTag ; }
pub fn operator_eq_57(
    a: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ >>,
    b: LvalueRef<Const<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ >>,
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
pub struct std___cpp2rust_hash_local_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { #[offset(0)] #[byte_size(8)] pub __base : std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ , #[offset(8)] pub __bucket_ : usize , #[offset(16)] pub __bucket_count_ : usize , }
impl std___cpp2rust_hash_local_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { }
impl IteratorTraits for std___cpp2rust_hash_local_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<i32>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<i32>) > ; type Reference = LvalueRef<(Value<Vec<i8>>, Value<i32>) >; type IteratorCategory = ForwardIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_hash_local_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_ { #[offset(0)] #[byte_size(8)] pub __base : std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_ , #[offset(8)] pub __bucket_ : usize , #[offset(16)] pub __bucket_count_ : usize , }
impl std___cpp2rust_hash_local_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_ { }
impl IteratorTraits for std___cpp2rust_hash_local_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___true_ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<i32>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<i32>) > ; type Reference = LvalueRef<Const<(Value<Vec<i8>>, Value<i32>) >>; type IteratorCategory = ForwardIteratorTag ; }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(56)]
pub struct std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_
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
    hash_: Hash,
    #[offset(49)]
    #[byte_size(1)]
    equal_: std_equal_to_void_,
    #[offset(50)]
    #[byte_size(1)]
    allocator_: CxxAllocator<(Value<Vec<i8>>, Value<i32>)>,
}
impl std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ { pub  fn constructor_9(this: Ptr<Self>, values: ParameterObject<CxxInitializerList<(Value<Vec<i8>>, Value<i32>)> >, mut buckets: usize , hash: LvalueRef<Const<Hash >>, equal: LvalueRef<Const<std_equal_to_void_ >>, allocator: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)> >>, ) { let values = values.as_pointer(); let hash = hash.const_cast(); let equal = equal.const_cast(); let allocator = allocator.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(hash.read() ); field!(this, equal_).write(equal.read() ); field!(this, allocator_).write(Default::default() );   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__reset ( LvalueRef::bind(this.clone()) , 1_usize , ) }   ;
  { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__insert_all_86_const_struct_std_pair_const_class_std_basic_string_char___int__ptr ( LvalueRef::bind(this.clone()) ,  { ( *values.upgrade().deref()  ).begin() }  ,  { ( *values.upgrade().deref()  ).end() }  , buckets , ) }   ;
} pub  fn constructor_13(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ >>, ) { let other = other.const_cast(); field!(this, head_).write(Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ); field!(this, buckets_).write(Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ); field!(this, bucket_count_).write(0_usize ); field!(this, size_).write(0_usize ); field!(this, max_load_factor_).write(1_f32 ); field!(this, next_resize_).write(0_usize ); field!(this, hash_).write(field!(other, hash_).read() ); field!(this, equal_).write(field!(other, equal_).read() );   { __cpp2rust_copied_38 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} pub  fn constructor_15(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ >, ) { let other = other.as_pointer(); field!(this, head_).write(field!(other, head_).cloned() ); field!(this, buckets_).write(field!(other, buckets_).cloned() ); field!(this, bucket_count_).write(field!(other, bucket_count_).read() ); field!(this, size_).write(field!(other, size_).read() ); field!(this, max_load_factor_).write(field!(other, max_load_factor_).read() ); field!(this, next_resize_).write(field!(other, next_resize_).read() ); field!(this, hash_).write(field!(other, hash_).read() ); field!(this, equal_).write(field!(other, equal_).read() ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_hash_link >::default() ) ;
field!(other, head_) .write( __rhs ) ;
field!(other, buckets_) .write( Ptr::<Ptr< std___cpp2rust_hash_link >>::null() ) ;
field!(other, size_) .write( 0_usize ) ;
field!(other, next_resize_) .write( 0_usize ) ;
  { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) }   ;
} pub fn begin_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_::constructor_2(__v.as_pointer(), field!(field!(this , head_).cloned() , next).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_24 ( this: LvalueRef<Self> , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_::constructor_2(__v.as_pointer(), Ptr::<std___cpp2rust_hash_link>::null() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__destroy ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__reset ( LvalueRef::bind(this.clone()) , field!(this , bucket_count_).read() , ) }   ;
} pub fn insert_41 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_>, Value<bool>) > , value: LvalueRef<Const<(Value<Vec<i8>>, Value<i32>) >>, ) { let this = this.as_pointer(); let value = value.const_cast(); { let mut code : usize =   { Hash :: operator_call ( LvalueRef::bind(field_ptr!(this , hash_) ) ,   { basic_string_convert_14 ( LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ) , ) }   , ) }   ;
;
;
{ let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > =   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__find_97_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ) , code , ) }   ;
;
;
if ! ( node ).is_null() { __return .write ( (Rc::new(RefCell::new( { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() }  )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} } __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__attach ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__new_83_const_struct_std_pair_const_class_std_basic_string_char___int__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (value ).clone() ) , ) }   , code , Ptr::<std___cpp2rust_hash_link>::null() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > , ) { let this = this.const_cast();   { __cpp2rust_delete_36 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) }   ;
} fn __swap ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); swap((field_ptr!(this , head_) ).bind_lvalue(), (field_ptr!(other , head_) ).bind_lvalue()) ;
swap((field_ptr!(this , buckets_) ).bind_lvalue(), (field_ptr!(other , buckets_) ).bind_lvalue()) ;
swap(((field_ptr!(this , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , bucket_count_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , max_load_factor_) ).bind_lvalue(), (field_ptr!(other , max_load_factor_) ).bind_lvalue()) ;
swap(((field_ptr!(this , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , next_resize_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
swap((field_ptr!(this , hash_) ).bind_lvalue(), (field_ptr!(other , hash_) ).bind_lvalue()) ;
swap((field_ptr!(this , equal_) ).bind_lvalue(), (field_ptr!(other , equal_) ).bind_lvalue()) ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if   { __cpp2rust_same_allocator_40 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} else { { let position : Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new(  { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::begin_21 ( LvalueRef::bind((other ).clone()) , ) }   )) ;
;
;
'loop_: while { temporary!(__tmp_36: Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));! (   { temporary!(__tmp_36 = Rc::new(RefCell::new(  { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::end_24 ( LvalueRef::bind((other ).clone()) , ) }   ))); operator_eq_57 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_36.as_pointer() ) , ) }   ) } { 'for_body: { { let __v: Value<(Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__insert_node ( LvalueRef::bind(this.clone()) , __v.as_pointer() ,   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__new_83_struct_std_pair_const_class_std_basic_string_char___int_ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).as_pointer() ) , ) }   , ) }   ;
} ;
} std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} } fn __key ( mut link : Ptr< std___cpp2rust_hash_link > , ) -> LvalueRef<Const<Vec<i8> >> { return LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base))) , value) ) , ) }   ).const_cast() ) ;
} fn __bucket ( this: LvalueRef<Const<Self>> , mut link : Ptr< std___cpp2rust_hash_link > , ) -> usize { let this = this.const_cast(); return ( field!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base))) , code).read() ) . wrapping_rem ( field!(this , bucket_count_).read() ) ;
} fn __next_bucket_count ( this: LvalueRef<Self> , mut n : usize , ) -> usize { let this = this.as_pointer(); let mut count : usize =   { __cpp2rust_next_bucket_count_54 ( n , ) }   ;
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
} ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__rehash ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , count , ) }   , ) } ) ;
} else { field!(this , next_resize_) .write(   (   ( field!(this , bucket_count_).read() as f64 ) * ( field!(this , max_load_factor_).read() as f64 )   ) as usize   ) ;
} } fn __attach ( this: LvalueRef<Self> , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > , mut code : usize , mut hint : Ptr< std___cpp2rust_hash_link > , ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = this.as_pointer(); {   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__grow ( LvalueRef::bind(this.clone()) , 1_usize , ) }   ;
field!(node , code) .write( code ) ;
  { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__link_first ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ( code ) . wrapping_rem ( field!(this , bucket_count_).read() ) , ) }   ;
} field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __link_first ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_hash_link > , mut bucket : usize , ) { let this = this.as_pointer(); if ! ( (   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ).is_null() ) { field!(link , next) .write( field!(  elem!(field!(this , buckets_).cloned() , bucket ) .read()   , next).cloned() ) ;
field!(  elem!(field!(this , buckets_).cloned() , bucket ) .read()   , next) .write( (link ).clone() ) ;
;
return ;
;
} field!(link , next) .write( field!(field!(this , head_).cloned() , next).cloned() ) ;
field!(field!(this , head_).cloned() , next) .write( (link ).clone() ) ;
if ! ( ( field!(link , next).cloned() ).is_null() ) { let __rhs = (link ).clone() ;
elem!(field!(this , buckets_).cloned() ,   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__bucket ( LvalueRef::bind(this.clone()) , field!(link , next).cloned() , ) }   ) .write( __rhs ) ;
} elem!(field!(this , buckets_).cloned() , bucket ) .write( field!(this , head_).cloned() ) ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > , ) { let this = this.as_pointer(); let mut code : usize =   { Hash :: operator_call ( LvalueRef::bind(field_ptr!(this , hash_) ) ,   { basic_string_convert_14 ( LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   , ) }   ;
;
;
{ { let mut found : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > =   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__find_97_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int_::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , code , ) }   ;
;
;
if ! ( found ).is_null() {   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) }   ;
__return .write ( (Rc::new(RefCell::new( { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_::constructor_2(__v.as_pointer(), (found ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() }  )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} } __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__attach ( LvalueRef::bind(this.clone()) , (node ).clone() , code , Ptr::<std___cpp2rust_hash_link>::null() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __rehash ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = field!(field!(this , head_).cloned() , next).cloned() ;
;
;
field!(field!(this , head_).cloned() , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
  { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) }   ;
let mut previous : Ptr< std___cpp2rust_hash_link > = Ptr::<std___cpp2rust_hash_link>::null() ;
;
;
let mut previous_bucket : usize = 0_usize ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = field!(link , next).cloned() ;
;
;
let mut bucket : usize =   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) }   ;
;
;
{   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__link_first ( LvalueRef::bind(this.clone()) , (link ).clone() , bucket , ) }   ;
} previous = (link ).clone() ;
previous_bucket = bucket ;
link = (next ).clone() ;
} } fn __reset_buckets ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); if (   count != field!(this , bucket_count_).read()   ) || ( ( field!(this , buckets_).cloned() ).is_null() ) { field!(this , buckets_).cloned() .delete() ;
field!(this , buckets_) .write( Ptr::alloc_array((0..count ).map(|_| Ptr::<std___cpp2rust_hash_link>::null()).collect::<Box<[Ptr< std___cpp2rust_hash_link > ]>>()) ) ;
field!(this , bucket_count_) .write( count ) ;
} { let mut i : usize = 0_usize ;
;
;
'loop_: while   i < count   { 'for_body: { elem!(field!(this , buckets_).cloned() , i ) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} i . prefix_inc () ;
} } } fn __reset ( this: LvalueRef<Self> , mut count : usize , ) { let this = this.as_pointer(); field!(field!(this , head_).cloned() , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
field!(this , size_) .write( 0_usize ) ;
  { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__reset_buckets ( LvalueRef::bind(this.clone()) , count , ) }   ;
} fn __destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_hash_link > = field!(field!(this , head_).cloned() , next).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { let mut next : Ptr< std___cpp2rust_hash_link > = field!(link , next).cloned() ;
;
;
  { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base))) , ) }   ;
link = (next ).clone() ;
} field!(field!(this , head_).cloned() , next) .write( Ptr::<std___cpp2rust_hash_link>::null() ) ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast();   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__reset ( LvalueRef::bind(this.clone()) , field!(other, bucket_count_).read() , ) }   ;
let mut last : Ptr< std___cpp2rust_hash_link > = field!(this , head_).cloned() ;
;
;
{ let mut link : Ptr< std___cpp2rust_hash_link > = field!(field!(other, head_).cloned() , next).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { 'for_body: { let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > =   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__new_83_struct_std_pair_const_class_std_basic_string_char___int__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base))) , value) ) , ) }   ;
;
;
field!(node , code) .write( field!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base))) , code).read() ) ;
field!(last , next) .write( (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
let mut bucket : usize =   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__bucket ( LvalueRef::bind(this.clone()) , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) }   ;
;
;
if (   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ).is_null() { elem!(field!(this , buckets_).cloned() , bucket ) .write( (last ).clone() ) ;
} last = (node ).map_non_null(|__p| field_ptr!(__p, __base)) ;
} link = field!(link , next).cloned() ;
} } field!(this , size_) .write( field!(other, size_).read() ) ;
field!(this , max_load_factor_) .write( field!(other, max_load_factor_).read() ) ;
field!(this , next_resize_) .write( field!(other, next_resize_).read() ) ;
} pub fn find_66_class_std_basic_string_view_char__struct_Hash_struct_std_equal_to_void__void_struct_std___is_transparent ( this: LvalueRef<Self> , key: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__ >>, ) -> std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_::constructor_2(__v.as_pointer(), (  { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__find_97_class_std_basic_string_view_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) ,   { Hash :: operator_call ( LvalueRef::bind(field_ptr!(this , hash_) ) , key.read() , ) }   , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __new_83_const_struct_std_pair_const_class_std_basic_string_char___int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<Vec<i8>>, Value<i32>) >>, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > { let this = this.const_cast(); let args = args.const_cast(); return   { __cpp2rust_new_node_27 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_83_struct_std_pair_const_class_std_basic_string_char___int__ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<(Value<Vec<i8>>, Value<i32>) >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_30 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_83_struct_std_pair_const_class_std_basic_string_char___int_ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<Vec<i8>>, Value<i32>) >, ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_31 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __insert_all_86_const_struct_std_pair_const_class_std_basic_string_char___int__ptr ( this: LvalueRef<Self> , mut first : Ptr< (Value<Vec<i8>>, Value<i32>) > , mut last : Ptr< (Value<Vec<i8>>, Value<i32>) > , mut buckets : usize , ) { let this = this.as_pointer(); { } ( { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__reset ( LvalueRef::bind(this.clone()) ,   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__next_bucket_count ( LvalueRef::bind(this.clone()) , buckets , ) }   , ) } ) ;
'loop_: while  { (first ).clone() } != { (last ).clone() }  { { let __v: Value<(Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::insert_41 ( LvalueRef::bind(this.clone()) , __v.as_pointer() , LvalueRef ::bind ( (first ).clone() ) , ) }   ;
} ;
first . prefix_inc () ;
} } fn __find_97_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, mut code : usize , ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > { let this = this.const_cast(); let key = key.const_cast(); let mut bucket : usize = ( code ) . wrapping_rem ( field!(this , bucket_count_).read() ) ;
;
;
if (   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ).is_null() { return Ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>::null() ;
} let mut link : Ptr< std___cpp2rust_hash_link > = field!(  elem!(field!(this , buckets_).cloned() , bucket ) .read()   , next).cloned() ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && (  {   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) }    } == { bucket  }  ) { let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > = (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base))) ;
;
;
if (  { field!(node , code).read()  } == { code  }  ) && (   { std_equal_to_void_ :: operator_call_1_const_class_std_basic_string_char__ref_const_class_std_basic_string_char__ref ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ) { return node ;
} link = field!(link , next).cloned() ;
} return Ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>::null() ;
} fn __find_97_class_std_basic_string_view_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__ >>, mut code : usize , ) -> Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > { let this = this.const_cast(); let key = key.const_cast(); let mut bucket : usize = ( code ) . wrapping_rem ( field!(this , bucket_count_).read() ) ;
;
;
if (   elem!(field!(this , buckets_).cloned() , bucket ) .read()   ).is_null() { return Ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>::null() ;
} let mut link : Ptr< std___cpp2rust_hash_link > = field!(  elem!(field!(this , buckets_).cloned() , bucket ) .read()   , next).cloned() ;
;
;
'loop_: while ( ! ( ( link ).is_null() ) ) && (  {   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__bucket ( LvalueRef::bind(this.clone()) , (link ).clone() , ) }    } == { bucket  }  ) { let mut node : Ptr< std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__ > = (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>(offset_of_field!(std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__, __base))) ;
;
;
if (  { field!(node , code).read()  } == { code  }  ) && (   { std_equal_to_void_ :: operator_call_1_const_class_std_basic_string_view_char__ref_const_class_std_basic_string_char__ref ( LvalueRef::bind(field_ptr!(this , equal_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ) { return node ;
} link = field!(link , next).cloned() ;
} return Ptr::<std___cpp2rust_hash_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int__>::null() ;
} }
impl Destructible for std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__destroy ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , buckets_).cloned() .delete() ;
field!(this , head_).cloned() .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ >>, ) -> LvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ > { let this = this.as_pointer(); let other = other.const_cast(); if   this != ( other )   {   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__destroy ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , hash_) .write( field!(other, hash_).read() ) ;
field!(this , equal_) .write( field!(other, equal_).read() ) ;
  { __cpp2rust_copy_allocator_46 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ >, ) -> LvalueRef<std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if   this != ( other )   {   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
if   { __cpp2rust_takes_memory_42 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { __cpp2rust_move_allocator_44 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__swap ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
field!(other, next_resize_) .write( 0_usize ) ;
  { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__reset ( LvalueRef::bind((other ).clone()) , 1_usize , ) }   ;
} else {   { std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} } return LvalueRef ::bind ( (this ).clone() ) ;
} }
thread_local!(
    static small_55: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        1_u32, 2_u32, 2_u32, 3_u32, 5_u32, 5_u32, 7_u32, 7_u32, 11_u32, 11_u32, 11_u32, 11_u32,
        13_u32, 13_u32,
    ])));
);
thread_local!(
    static primes_56: Value<Box<[u32]>> = Rc::new(RefCell::new(Box::<[_]>::from([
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
pub struct std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { #[offset(0)] #[byte_size(56)] pub __base : std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_ , }
impl std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ { pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::constructor_13(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::constructor_15(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_13(this: Ptr<Self>, __a0: ParameterObject<CxxInitializerList<(Value<Vec<i8>>, Value<i32>)> >, mut __a1: usize , __a2: LvalueRef<Const<Hash >>, __a3: LvalueRef<Const<std_equal_to_void_ >>, __a4: LvalueRef<Const<CxxAllocator<(Value<Vec<i8>>, Value<i32>)> >>, ) { let __a0 = __a0.as_pointer(); let __a2 = __a2.const_cast(); let __a3 = __a3.const_cast(); let __a4 = __a4.const_cast(); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::constructor_9(field_ptr!(this, __base), ParameterObject::bind(__a0) , __a1 , LvalueRef::bind((__a2 ).clone() ), LvalueRef::bind((__a3 ).clone() ), LvalueRef::bind((__a4 ).clone() )) ;
} }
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
impl std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn constructor_1_1(this: Ptr<Self>, args: LvalueRef<Const<Vec<i8>>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_list_link>::default());
        field!(this, value).write((*args.upgrade().deref()).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(48)]
pub struct std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___
{
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std___cpp2rust_list_link,
    #[offset(16)]
    #[byte_size(32)]
    pub value: Vec<i8>,
}
impl std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    pub fn constructor_5(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ >,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write({ (*_a0.upgrade().deref()).__base.clone() });
        field!(this, value)
            .write(field!(_a0, value).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_list_link>,
}
impl std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { pub  fn constructor_2(this: Ptr<Self>, mut link: Ptr< std___cpp2rust_list_link > , ) { field!(this, __link_).write((link ).clone() ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Vec<i8> > { let this = this.const_cast(); return LvalueRef ::bind ( field_ref!((field!(this , __link_).cloned() ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base))) , value).as_pointer() ) ;
} pub fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > { let this = this.as_pointer(); field!(this , __link_) .write( field!(field!(this , __link_).cloned() , next).cloned() ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl IteratorTraits for std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { type DifferenceType = isize ; type ValueType = Vec<i8> ; type Pointer = Ptr< Vec<i8> > ; type Reference = LvalueRef<Vec<i8> >; type IteratorCategory = BidirectionalIteratorTag ; }
impl std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { pub  fn constructor_3_1(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ >>, ) { let other = other.const_cast(); field!(this, __link_).write(field!(other, __link_).cloned() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_list_link>,
}
impl std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { pub fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > { let this = this.as_pointer(); field!(this , __link_) .write( field!(field!(this , __link_).cloned() , next).cloned() ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl IteratorTraits for std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ { type DifferenceType = isize ; type ValueType = Vec<i8> ; type Pointer = Ptr< Vec<i8> > ; type Reference = LvalueRef<Const<Vec<i8> >>; type IteratorCategory = BidirectionalIteratorTag ; }
pub fn operator_eq_58(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } == { field!(b, __link_).cloned() };
}
pub fn operator_eq_59(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ >>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ >>,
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
pub struct std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____
{
    #[offset(0)]
    #[byte_size(8)]
    end_: Ptr<std___cpp2rust_list_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    allocator_: CxxAllocator<Vec<i8>>,
}
impl std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { pub  fn constructor_2(this: Ptr<Self>, allocator: LvalueRef<Const<CxxAllocator<Vec<i8>> >>, ) { let allocator = allocator.const_cast(); field!(this, end_).write(Ptr::alloc( <std___cpp2rust_list_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, allocator_).write(Default::default() );   { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
} pub  fn constructor_6(this: Ptr<Self>, values: ParameterObject<CxxInitializerList<Vec<i8>> >, allocator: LvalueRef<Const<CxxAllocator<Vec<i8>> >>, ) { let values = values.as_pointer(); let allocator = allocator.const_cast(); field!(this, end_).write(Ptr::alloc( <std___cpp2rust_list_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, allocator_).write(Default::default() );   { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
{ temporary!(__tmp_37: Value<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::insert_52_const_class_std_basic_string_char__ptr_0 ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_37 = Rc::new(RefCell::new(  { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_22 ( LvalueRef::bind(this.clone()) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ,  { ( *values.upgrade().deref()  ).begin() }  ,  { ( *values.upgrade().deref()  ).end() }  , ) }   } ;
} pub fn begin_19 ( this: LvalueRef<Self> , ) -> std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_2(__v.as_pointer(), field!(field!(this , end_).cloned() , next).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_22 ( this: LvalueRef<Self> , ) -> std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_2(__v.as_pointer(), field!(this , end_).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn empty ( this: LvalueRef<Const<Self>> , ) -> bool { let this = this.const_cast(); return   field!(this , size_).read() == 0_usize   ;
} pub fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = this.const_cast(); return field!(this , size_).read() ;
} pub fn front_36 ( this: LvalueRef<Self> , ) -> LvalueRef<Vec<i8> > { let this = this.as_pointer(); return LvalueRef ::bind ( field_ref!((field!(field!(this , end_).cloned() , next).cloned() ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base))) , value).as_pointer() ) ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); let mut link : Ptr< std___cpp2rust_list_link > = field!(field!(this , end_).cloned() , next).cloned() ;
;
;
'loop_: while  { (link ).clone() } != { field!(this , end_).cloned()  }  { let mut next : Ptr< std___cpp2rust_list_link > = field!(link , next).cloned() ;
;
;
  { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base))) , ) }   ;
link = (next ).clone() ;
} ( { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__reset ( LvalueRef::bind(this.clone()) , ) } ) ;
} pub fn splice_58 ( this: LvalueRef<Self> , mut position : std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , other: LvalueRef<std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if   this != ( other )   { { temporary!(__tmp_38: Value<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_39: Value<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::splice_62 ( LvalueRef::bind(this.clone()) , (position ).clone() , LvalueRef ::bind ( (other ).clone() ) , { let __v: Value<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_38 = Rc::new(RefCell::new(  { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_19 ( LvalueRef::bind((other ).clone()) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , { let __v: Value<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_39 = Rc::new(RefCell::new(  { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_22 ( LvalueRef::bind((other ).clone()) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ) }   } ;
} } pub fn splice_60 ( this: LvalueRef<Self> , mut position : std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , other: LvalueRef<std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, mut element : std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , ) { let this = this.as_pointer(); let other = other.as_pointer(); if (  { (position . __link_ ).clone() } != { (element . __link_ ).clone() }  ) && (  { (position . __link_ ).clone() } != { field!(element . __link_ , next).cloned()  }  ) {   { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__link ( LvalueRef::bind(this.clone()) , (position . __link_ ).clone() , (  { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__unlink ( LvalueRef::bind((other ).clone()) , (element . __link_ ).clone() , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) , ) }   ;
} } pub fn splice_62 ( this: LvalueRef<Self> , position : std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , other: LvalueRef<std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, first : std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , last : std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , ) { let this = this.as_pointer(); let other = other.as_pointer(); let position : Value<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >  = Rc::new(RefCell::new(position)) ;
let first : Value<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >  = Rc::new(RefCell::new(first)) ;
let last : Value<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ >  = Rc::new(RefCell::new(last)) ;
if   { operator_eq_58 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( last .as_pointer() ) , ) }   { ;
return ;
;
} 'loop_: while ! (   { operator_eq_58 ( LvalueRef ::bind ( first .as_pointer() ) , LvalueRef ::bind ( last .as_pointer() ) , ) }   ) { let mut link : Ptr< std___cpp2rust_list_link > = { (*first.borrow()) . __link_ .clone() } ;
;
;
std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ :: operator_inc_6 ( LvalueRef::bind(first .as_pointer() ) , ) ;
  { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__link ( LvalueRef::bind(this.clone()) , { (*position.borrow()) . __link_ .clone() } , (  { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__unlink ( LvalueRef::bind((other ).clone()) , (link ).clone() , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) , ) }   ;
} } fn __delete ( this: LvalueRef<Self> , mut node : Ptr< std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ > , ) { let this = this.as_pointer();   { __cpp2rust_delete_34 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) }   ;
} fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(field!(this , end_).cloned() , next) .write( field!(this , end_).cloned() ) ;
field!(field!(this , end_).cloned() , previous) .write( field!(this , end_).cloned() ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __link ( this: LvalueRef<Self> , mut next : Ptr< std___cpp2rust_list_link > , mut link : Ptr< std___cpp2rust_list_link > , ) -> std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { let this = this.as_pointer(); field!(link , next) .write( (next ).clone() ) ;
field!(link , previous) .write( field!(next , previous).cloned() ) ;
field!(field!(next , previous).cloned() , next) .write( (link ).clone() ) ;
field!(next , previous) .write( (link ).clone() ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_2(__v.as_pointer(), (link ).clone() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __unlink ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_list_link > , ) -> Ptr< std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ > { let this = this.as_pointer(); field!(field!(link , previous).cloned() , next) .write( field!(link , next).cloned() ) ;
field!(field!(link , next).cloned() , previous) .write( field!(link , previous).cloned() ) ;
field!(this , size_) .with_mut(|__v| { __v. prefix_dec (); }) ;
return (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___>(offset_of_field!(std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___, __base))) ;
} pub fn insert_52_const_class_std_basic_string_char__ptr_0 ( this: LvalueRef<Self> , mut position : std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ , mut first : Ptr< Vec<i8> > , mut last : Ptr< Vec<i8> > , ) -> std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ { let this = this.as_pointer(); let mut before : Ptr< std___cpp2rust_list_link > = field!(position . __link_ , previous).cloned() ;
;
;
'loop_: while  { (first ).clone() } != { (last ).clone() }  {   { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__link ( LvalueRef::bind(this.clone()) , (position . __link_ ).clone() , (  { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::__new_75_const_class_std_basic_string_char__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (first ).clone() ) , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) , ) }   ;
first . prefix_inc () ;
} return { let __v: Value<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_::constructor_2(__v.as_pointer(), field!(before , next).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn remove_if_65_class__lambda_at_callback_styles_cpp_60_15_ ( this: LvalueRef<Self> , pred : FnPtr<fn(std_basic_string_view_char__std_char_traits_char__ ,) -> bool > , ) -> usize { let this = this.as_pointer(); let pred : Value<FnPtr<fn(std_basic_string_view_char__std_char_traits_char__ ,) -> bool > >  = Rc::new(RefCell::new(pred)) ;
object!(removed, std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_2(LvalueRef::bind(field_ptr!(this , allocator_) ))); ;
;
let position : Value<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > = Rc::new(RefCell::new(  { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_19 ( LvalueRef::bind(this.clone()) , ) }   )) ;
;
;
'loop_: while { temporary!(__tmp_40: Value<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));! (   { temporary!(__tmp_40 = Rc::new(RefCell::new(  { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_22 ( LvalueRef::bind(this.clone()) , ) }   ))); operator_eq_59 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_40.as_pointer() ) , ) }   ) } { let current : Value<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > = Rc::new(RefCell::new(( *position.borrow()  ).clone() )) ;
;
;
std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
if   { (*pred.borrow()) .call (   { basic_string_convert_14 ( LvalueRef ::bind ( (  { std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ :: operator_deref ( LvalueRef::bind(current .as_pointer() ) , ) }   ).as_pointer() ) , ) }   , ) }   { { temporary!(__tmp_41: Value<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::splice_60 ( LvalueRef::bind(removed .as_pointer() ) , { let __v: Value<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_41 = Rc::new(RefCell::new(  { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_22 ( LvalueRef::bind(removed .as_pointer() ) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , LvalueRef ::bind ( (this ).clone() ) , { let __v: Value<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(current .as_pointer() )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ) }   } ;
} } return   ( { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::size ( LvalueRef::bind(removed .as_pointer() ) , ) } ) as usize   ;
} pub fn merge_70_class__lambda_at_callback_styles_cpp_56_10_ ( this: LvalueRef<Self> , other: LvalueRef<std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ >, compare : FnPtr<fn(std_basic_string_view_char__std_char_traits_char__ ,std_basic_string_view_char__std_char_traits_char__ ,) -> bool > , ) { let this = this.as_pointer(); let other = other.as_pointer(); let compare : Value<FnPtr<fn(std_basic_string_view_char__std_char_traits_char__ ,std_basic_string_view_char__std_char_traits_char__ ,) -> bool > >  = Rc::new(RefCell::new(compare)) ;
if   this == ( other )   { ;
return ;
;
} let position : Value<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > = Rc::new(RefCell::new(  { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_19 ( LvalueRef::bind(this.clone()) , ) }   )) ;
;
;
'loop_: while { temporary!(__tmp_42: Value<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( ! (   { temporary!(__tmp_42 = Rc::new(RefCell::new(  { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_22 ( LvalueRef::bind(this.clone()) , ) }   ))); operator_eq_59 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_42.as_pointer() ) , ) }   ) ) && ( ! (   { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::empty ( LvalueRef::bind((other ).clone()) , ) }   ) ) } { if   { (*compare.borrow()) .call (   { basic_string_convert_14 ( LvalueRef ::bind ( (  { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::front_36 ( LvalueRef::bind((other ).clone()) , ) }   ).as_pointer() ) , ) }   ,   { basic_string_convert_14 ( LvalueRef ::bind ( (  { std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).as_pointer() ) , ) }   , ) }   { { temporary!(__tmp_43: Value<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::splice_60 ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(position .as_pointer() )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , LvalueRef ::bind ( (other ).clone() ) , { let __v: Value<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_43 = Rc::new(RefCell::new(  { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_19 ( LvalueRef::bind((other ).clone()) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ) }   } ;
} else { std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } { temporary!(__tmp_44: Value<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::splice_58 ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_44 = Rc::new(RefCell::new(  { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_22 ( LvalueRef::bind(this.clone()) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , LvalueRef ::bind ( (other ).clone() ) , ) }   } ;
} pub fn sort_73_class__lambda_at_callback_styles_cpp_56_10_ ( this: LvalueRef<Self> , compare : FnPtr<fn(std_basic_string_view_char__std_char_traits_char__ ,std_basic_string_view_char__std_char_traits_char__ ,) -> bool > , ) { let this = this.as_pointer(); let compare : Value<FnPtr<fn(std_basic_string_view_char__std_char_traits_char__ ,std_basic_string_view_char__std_char_traits_char__ ,) -> bool > >  = Rc::new(RefCell::new(compare)) ;
if   field!(this , size_).read() < 2_usize   { ;
return ;
;
} object!(half, std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_2(LvalueRef::bind(field_ptr!(this , allocator_) ))); ;
;
let middle : Value<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > = Rc::new(RefCell::new(  { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::begin_19 ( LvalueRef::bind(this.clone()) , ) }   )) ;
;
;
{ let mut i : usize = ( field!(this , size_).read() ) . wrapping_div ( 2_usize ) ;
;
;
'loop_: while   i > 0_usize   { 'for_body: { std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ :: operator_inc_6 ( LvalueRef::bind(middle .as_pointer() ) , ) ;
} i . prefix_dec () ;
} } { temporary!(__tmp_45: Value<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_46: Value<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::splice_62 ( LvalueRef::bind(half .as_pointer() ) , { let __v: Value<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_45 = Rc::new(RefCell::new(  { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_22 ( LvalueRef::bind(half .as_pointer() ) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , LvalueRef ::bind ( (this ).clone() ) , { let __v: Value<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(middle .as_pointer() )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , { let __v: Value<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_46 = Rc::new(RefCell::new(  { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_22 ( LvalueRef::bind(this.clone()) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ) }   } ;
let rest : Value<Rest_60 > = Rc::new(RefCell::new(Rest_60 { self_ : (this ).clone() , half : half .as_pointer() , } )) ;
;
let _dtor_rest = DestroyGuard::new(&rest) ;
;
  { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::sort_73_class__lambda_at_callback_styles_cpp_56_10_ ( LvalueRef::bind(this.clone()) , { (*compare.borrow()) .copy_from()  } , ) }   ;
  { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::sort_73_class__lambda_at_callback_styles_cpp_56_10_ ( LvalueRef::bind(half .as_pointer() ) , { (*compare.borrow()) .copy_from()  } , ) }   ;
  { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::merge_70_class__lambda_at_callback_styles_cpp_56_10_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( half .as_pointer() ) , { (*compare.borrow()) .copy_from()  } , ) }   ;
} fn __new_75_const_class_std_basic_string_char__ref ( this: LvalueRef<Self> , args: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< std___cpp2rust_list_node_std_basic_string_char__std_char_traits_char___std_allocator_char___ > { let this = this.as_pointer(); let args = args.const_cast(); return   { __cpp2rust_new_node_25 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} }
impl Destructible for std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::clear ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , end_).cloned() .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Clone, CppRecord, VaArg, TriviallyDefaultConstructible, CopyAssignable, MoveAssignable,
)]
#[byte_size(16)]
pub struct Rest_60 { #[offset(0)] #[byte_size(8)] pub self_ : Ptr< std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ > , #[offset(8)] #[byte_size(8)] pub half : Ptr< std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ > , }
impl Destructible for Rest_60 {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            temporary!(__tmp_47: Value<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::splice_58 ( LvalueRef::bind((field!(this , self_).cloned() ).clone()) , { let __v: Value<std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_list_iterator_std_basic_string_char__std_char_traits_char___std_allocator_char____true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_47 = Rc::new(RefCell::new(  { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::end_22 ( LvalueRef::bind((field!(this , self_).cloned() ).clone()) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , LvalueRef ::bind ( (field!(this , half).cloned() ).clone() ) , )
            }
        };
    }
}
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
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____ { pub  fn constructor_1_1(this: Ptr<Self>, args: LvalueRef<Const<(Value<Vec<i8>>, Value<std_function_int__int__>) >>, ) { let args = args.const_cast(); field!(this, __base).write(<std___cpp2rust_tree_link >::default() ); Constructor::construct( field_ptr!(this, value) , (((args ).clone()).bind_lvalue_const(),)) ;
} }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____ { pub  fn constructor_1_3(this: Ptr<Self>, args: RvalueRef<(Value<Vec<i8>>, Value<std_function_int__int__>) >, ) { let args = args.as_pointer(); field!(this, __base).write(<std___cpp2rust_tree_link >::default() ); move_keyed_pair( field_ptr!(this, value) , ((args ).clone()).bind_rvalue()) ;
} }
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____ { pub  fn constructor_2_2(this: Ptr<Self>, mut _a0: std___cpp2rust_mapped , key: RvalueRef<Vec<i8> >, ) { let key = key.as_pointer(); field!(this, __base).write(<std___cpp2rust_tree_link >::default() ); { ((field_ptr!(this, value)).with(|__p| __p.0.as_pointer())).write(key.with_mut(|__v: &mut Vec<i8>| __v.take_chars()) ) ;
((field_ptr!(this, value)).with(|__p| __p.1.as_pointer())).write(<std_function_int__int__ >::default() ) ;
} ;
} }
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(72)]
pub struct std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____
{
    #[offset(0)]
    #[byte_size(32)]
    pub __base: std___cpp2rust_tree_link,
    #[offset(32)]
    #[byte_size(40)]
    pub value: (Value<Vec<i8>>, Value<std_function_int__int__>),
}
impl std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____ { pub  fn constructor_5(this: Ptr<Self>, _a0: LvalueRef<Const<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____ >>, ) { let _a0 = _a0.const_cast(); field!(this, __base).write(field!(_a0, __base).cloned() ); Constructor::construct( field_ptr!(this, value) , ((field_ptr!(_a0 , value) ).bind_lvalue_const(),)) ;
} pub  fn constructor_6(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____ >, ) { let _a0 = _a0.as_pointer(); field!(this, __base).write({ (*_a0.upgrade().deref()) . __base .clone() } ); move_keyed_pair( field_ptr!(this, value) , (field_ptr!(_a0 , value) ).bind_rvalue()) ;
} }
pub fn __cpp2rust_tree_next_61(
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
pub fn __cpp2rust_tree_previous_62(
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
pub fn __cpp2rust_tree_replace_63(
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
pub fn __cpp2rust_tree_rotate_left_64(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = field!(link, right).cloned();
    field!(link, right).write(field!(up, left).cloned());
    if !((field!(up, left).cloned()).is_null()) {
        field!(field!(up, left).cloned(), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_63((header).clone(), (link).clone(), (up).clone()) });
    field!(up, left).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_rotate_right_65(
    mut header: Ptr<std___cpp2rust_tree_link>,
    mut link: Ptr<std___cpp2rust_tree_link>,
) {
    let mut up: Ptr<std___cpp2rust_tree_link> = field!(link, left).cloned();
    field!(link, left).write(field!(up, right).cloned());
    if !((field!(up, right).cloned()).is_null()) {
        field!(field!(up, right).cloned(), parent).write((link).clone());
    }
    ({ __cpp2rust_tree_replace_63((header).clone(), (link).clone(), (up).clone()) });
    field!(up, right).write((link).clone());
    field!(link, parent).write((up).clone());
}
pub fn __cpp2rust_tree_insert_66(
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
                    __cpp2rust_tree_rotate_left_64((header).clone(), (parent).clone())
                };
                link = (parent).clone();
                parent = field!(link, parent).cloned();
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            {
                __cpp2rust_tree_rotate_right_65((header).clone(), (grandparent).clone())
            };
        } else {
            if { (link).clone() } == { field!(parent, left).cloned() } {
                {
                    __cpp2rust_tree_rotate_right_65((header).clone(), (parent).clone())
                };
                link = (parent).clone();
                parent = field!(link, parent).cloned();
            }
            field!(parent, red).write(false);
            field!(grandparent, red).write(true);
            {
                __cpp2rust_tree_rotate_left_64((header).clone(), (grandparent).clone())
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
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_ { pub  fn constructor_1(this: Ptr<Self>, ) { this.write(<Self as Default>::default()); } pub  fn constructor_2(this: Ptr<Self>, mut link: Ptr< std___cpp2rust_tree_link > , ) { field!(this, __link_).write((link ).clone() ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<(Value<Vec<i8>>, Value<std_function_int__int__>) > { let this = this.const_cast(); return LvalueRef ::bind ( field_ptr!((field!(this , __link_).cloned() ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____, __base))) , value) ) ;
} pub fn operator_arrow ( this: LvalueRef<Const<Self>> , ) -> Ptr< (Value<Vec<i8>>, Value<std_function_int__int__>) > { let this = this.const_cast(); return   field_ptr!((field!(this , __link_).cloned() ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____, __base))) , value)   ;
} pub fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_ > { let this = this.as_pointer(); let __rhs =   { __cpp2rust_tree_next_61 ( field!(this , __link_).cloned() , ) }   ;
field!(this , __link_) .write( __rhs ) ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_post_inc_7 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_ { let this = this.as_pointer(); let mut old : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_ = (  * this .upgrade().deref()   ).clone() ;
;
;
let __rhs =   { __cpp2rust_tree_next_61 ( field!(this , __link_).cloned() , ) }   ;
field!(this , __link_) .write( __rhs ) ;
return old ;
} }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<std_function_int__int__>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<std_function_int__int__>) > ; type Reference = LvalueRef<(Value<Vec<i8>>, Value<std_function_int__int__>) >; type IteratorCategory = BidirectionalIteratorTag ; }
impl Default for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_ { fn default() -> Self { { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_ { __link_ : Ptr::<std___cpp2rust_tree_link>::null() , } } } }
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____true_ { pub  fn constructor_3_1(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_ >>, ) { let other = other.const_cast(); field!(this, __link_).write(field!(other, __link_).cloned() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____true_
{
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_tree_link>,
}
impl std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____true_ { }
impl IteratorTraits for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____true_ { type DifferenceType = isize ; type ValueType = (Value<Vec<i8>>, Value<std_function_int__int__>) ; type Pointer = Ptr< (Value<Vec<i8>>, Value<std_function_int__int__>) > ; type Reference = LvalueRef<Const<(Value<Vec<i8>>, Value<std_function_int__int__>) >>; type IteratorCategory = BidirectionalIteratorTag ; }
pub fn operator_eq_67(
    a: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_ >>,
    b: LvalueRef<Const<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } == { field!(b, __link_).cloned() };
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_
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
    allocator_: CxxAllocator<(Value<Vec<i8>>, Value<std_function_int__int__>)>,
}
impl std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_ { pub  fn constructor_7(this: Ptr<Self>, values: ParameterObject<CxxInitializerList<(Value<Vec<i8>>, Value<std_function_int__int__>)> >, ) { let values = values.as_pointer(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(<std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ >::default() ); field!(this, allocator_).write(CxxAllocator::zero_init() );   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::insert_43_const_struct_std_pair_const_class_std_basic_string_char___class_std_function_int__int_____ptr_0 ( LvalueRef::bind(this.clone()) ,  { ( *values.upgrade().deref()  ).begin() }  ,  { ( *values.upgrade().deref()  ).end() }  , ) }   ;
} pub  fn constructor_10(this: Ptr<Self>, other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_ >>, ) { let other = other.const_cast(); field!(this, header_).write(Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ); field!(this, size_).write(0_usize ); field!(this, compare_).write(field!(other, compare_).read() );   { __cpp2rust_copied_39 ( field_ptr!(this, allocator_) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} pub  fn constructor_12(this: Ptr<Self>, other: RvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_ >, ) { let other = other.as_pointer(); field!(this, header_).write(field!(other, header_).cloned() ); field!(this, size_).write(field!(other, size_).read() ); field!(this, compare_).write(field!(other, compare_).read() ); field!(this, allocator_).write(Default::default() ); let __rhs = Ptr::alloc( <std___cpp2rust_tree_link >::default() ) ;
field!(other, header_) .write( __rhs ) ;
  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::__reset ( LvalueRef::bind((other ).clone()) , ) }   ;
} pub fn begin_18 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_::constructor_2(__v.as_pointer(), field!(field!(this , header_).cloned() , left).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn end_21 ( this: LvalueRef<Self> , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_ { let this = this.as_pointer(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_::constructor_2(__v.as_pointer(), field!(this , header_).cloned() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn clear ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::__reset ( LvalueRef::bind(this.clone()) , ) }   ;
} pub fn insert_37 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_>, Value<bool>) > , value: LvalueRef<Const<(Value<Vec<i8>>, Value<std_function_int__int__>) >>, ) { let this = this.as_pointer(); let value = value.const_cast(); { let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int___::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ) , ) }   ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::lower_bound_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int___::key ( LvalueRef ::bind ( (value ).clone() ) , ) }   ).const_cast() ) , ) }    )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() ,   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::__new_77_const_struct_std_pair_const_class_std_basic_string_char___class_std_function_int__int_____ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (value ).clone() ) , ) }   , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } pub fn insert_40 ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____true_ , value: LvalueRef<Const<(Value<Vec<i8>>, Value<std_function_int__int__>) >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_ { let this = this.as_pointer(); let value = value.const_cast(); { return { temporary!(__tmp_48: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( *( *temporary!(__tmp_48,   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::insert_37 ( LvalueRef::bind(this.clone()) , __tmp_48.as_pointer() , LvalueRef ::bind ( (value ).clone() ) , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone() } ;
} panic!("ub: non-void function does not return a value") } pub fn find_56 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<i8> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_::constructor_2(__v.as_pointer(),   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::__find_83_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} pub fn lower_bound_60 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<i8> >>, ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_ { let this = this.as_pointer(); let key = key.const_cast(); return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_::constructor_2(__v.as_pointer(),   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::__lower_bound_81_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __delete ( this: LvalueRef<Const<Self>> , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____ > , ) { let this = this.const_cast();   { __cpp2rust_delete_37 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , (node ).clone() , ) }   ;
} fn __take ( this: LvalueRef<Self> , other: LvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_ >, ) { let this = this.as_pointer(); let other = other.as_pointer(); if   { __cpp2rust_same_allocator_41 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   { swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
;
return ;
;
} { let position : Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_ > = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::begin_18 ( LvalueRef::bind((other ).clone()) , ) }   )) ;
;
;
'loop_: while { temporary!(__tmp_49: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));! (   { temporary!(__tmp_49 = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::end_21 ( LvalueRef::bind((other ).clone()) , ) }   ))); operator_eq_67 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_49.as_pointer() ) , ) }   ) } { 'for_body: { { temporary!(__tmp_50: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::__insert_hint ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_50 = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::end_21 ( LvalueRef::bind(this.clone()) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ,   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::__new_77_struct_std_pair_const_class_std_basic_string_char___class_std_function_int__int____ ( LvalueRef::bind(this.clone()) , RvalueRef ::bind ( (  { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_ :: operator_deref ( LvalueRef::bind(position .as_pointer() ) , ) }   ).as_pointer() ) , ) }   , ) }   } ;
} std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_ :: operator_inc_6 ( LvalueRef::bind(position .as_pointer() ) , ) ;
} } ( { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::clear ( LvalueRef::bind((other ).clone()) , ) } ) ;
} fn __key ( mut link : Ptr< std___cpp2rust_tree_link > , ) -> LvalueRef<Const<Vec<i8> >> { return LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int___::key ( LvalueRef ::bind ( field_ptr!((link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____, __base))) , value) ) , ) }   ).const_cast() ) ;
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
left =   { std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::__key ( (link ).clone() , ) }   ).const_cast() ) , ) }   ;
link = if left { field!(link , left).cloned() } else { field!(link , right).cloned() } ;
} let mut previous : Ptr< std___cpp2rust_tree_link > = (parent ).clone() ;
;
;
if left { if  { (parent ).clone() } == { field!(field!(this , header_).cloned() , left).cloned()  }  { return parent ;
} previous =   { __cpp2rust_tree_previous_62 ( (parent ).clone() , ) }   ;
} return if   { std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::__key ( previous , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   { parent } else { Ptr::<std___cpp2rust_tree_link>::null() } ;
} fn __attach ( this: LvalueRef<Self> , mut parent : Ptr< std___cpp2rust_tree_link > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_ { let this = this.as_pointer(); let mut left : bool = (  { (parent ).clone() } == { field!(this , header_).cloned()  }  ) || (   { std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int___::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::__key ( (parent ).clone() , ) }   ).const_cast() ) , ) }   ) ;
;
;
  { __cpp2rust_tree_insert_66 ( field!(this , header_).cloned() , (parent ).clone() , left , (node ).map_non_null(|__p| field_ptr!(__p, __base)) , ) }   ;
field!(this , size_) .with_mut(|__v| { __v. prefix_inc (); }) ;
return { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_::constructor_2(__v.as_pointer(), (node ).map_non_null(|__p| field_ptr!(__p, __base)) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ;
} fn __insert_node ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_>, Value<bool>) > , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____ > , ) { let this = this.as_pointer(); { let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::__unique_parent ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int___::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
if ( parent ).is_null() { let mut position : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_ =   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::lower_bound_60 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (  { std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int___::key ( LvalueRef ::bind ( field_ptr!(node , value) ) , ) }   ).const_cast() ) , ) }   ;
;
;
  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::__delete ( LvalueRef::bind(this.clone()) , (node ).clone() , ) }   ;
__return .write ( (Rc::new(RefCell::new( (position ).clone() )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::__attach ( LvalueRef::bind(this.clone()) , (parent ).clone() , (node ).clone() , ) }    )), Rc::new(RefCell::new( true  ))) ) ;
return ;
;
} panic!("ub: non-void function does not return a value") } fn __insert_hint ( this: LvalueRef<Self> , mut hint : std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____true_ , mut node : Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____ > , ) -> std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_ { let this = this.as_pointer(); { return { temporary!(__tmp_51: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( *( *temporary!(__tmp_51,   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::__insert_node ( LvalueRef::bind(this.clone()) , __tmp_51.as_pointer() , node , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone() } ;
} panic!("ub: non-void function does not return a value") } fn __reset ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); field!(field!(this , header_).cloned() , parent) .write( Ptr::<std___cpp2rust_tree_link>::null() ) ;
field!(field!(this , header_).cloned() , left) .write( field!(this , header_).cloned() ) ;
field!(field!(this , header_).cloned() , right) .write( field!(this , header_).cloned() ) ;
field!(this , size_) .write( 0_usize ) ;
} fn __destroy ( this: LvalueRef<Self> , mut link : Ptr< std___cpp2rust_tree_link > , ) { let this = this.as_pointer(); 'loop_: while ! ( ( link ).is_null() ) {   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::__destroy ( LvalueRef::bind(this.clone()) , field!(link , right).cloned() , ) }   ;
let mut left : Ptr< std___cpp2rust_tree_link > = field!(link , left).cloned() ;
;
;
  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::__delete ( LvalueRef::bind(this.clone()) , (link ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____, __base))) , ) }   ;
link = (left ).clone() ;
} } fn __copy ( this: LvalueRef<Self> , mut from : Ptr< std___cpp2rust_tree_link > , mut parent : Ptr< std___cpp2rust_tree_link > , ) -> Ptr< std___cpp2rust_tree_link > { let this = this.as_pointer(); let mut top : Ptr< std___cpp2rust_tree_link > = Ptr::<std___cpp2rust_tree_link>::null() ;
;
;
'loop_: while ! ( ( from ).is_null() ) { let mut link : Ptr< std___cpp2rust_tree_link > = (  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::__new_77_const_struct_std_pair_const_class_std_basic_string_char___class_std_function_int__int_____ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( field_ptr!((from ).map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____>(offset_of_field!(std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____, __base))) , value) ) , ) }   ).map_non_null(|__p| field_ptr!(__p, __base)) ;
;
;
field!(link , red) .write( field!(from , red).read() ) ;
field!(link , parent) .write( (parent ).clone() ) ;
if ( top ).is_null() { top = (link ).clone() ;
} else { field!(parent , left) .write( (link ).clone() ) ;
} let __rhs =   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::__copy ( LvalueRef::bind(this.clone()) , field!(from , right).cloned() , (link ).clone() , ) }   ;
field!(link , right) .write( __rhs ) ;
parent = (link ).clone() ;
from = field!(from , left).cloned() ;
} return top ;
} fn __copy_from ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_ >>, ) { let this = this.as_pointer(); let other = other.const_cast(); if   field!(other, size_).read() == 0_usize   { ;
return ;
;
} let __rhs =   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::__copy ( LvalueRef::bind(this.clone()) , field!(field!(other, header_).cloned() , parent).cloned() , field!(this , header_).cloned() , ) }   ;
field!(field!(this , header_).cloned() , parent) .write( __rhs ) ;
field!(field!(this , header_).cloned() , left) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , left) .write( field!(field!(field!(this , header_).cloned() , left).cloned() , left).cloned() ) ;
} field!(field!(this , header_).cloned() , right) .write( field!(field!(this , header_).cloned() , parent).cloned() ) ;
'loop_: while ! ( ( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ).is_null() ) { field!(field!(this , header_).cloned() , right) .write( field!(field!(field!(this , header_).cloned() , right).cloned() , right).cloned() ) ;
} field!(this , size_) .write( field!(other, size_).read() ) ;
} pub fn insert_43_const_struct_std_pair_const_class_std_basic_string_char___class_std_function_int__int_____ptr_0 ( this: LvalueRef<Self> , mut first : Ptr< (Value<Vec<i8>>, Value<std_function_int__int__>) > , mut last : Ptr< (Value<Vec<i8>>, Value<std_function_int__int__>) > , ) { let this = this.as_pointer(); 'loop_: while  { (first ).clone() } != { (last ).clone() }  { { { temporary!(__tmp_52: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::insert_40 ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_52 = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::end_21 ( LvalueRef::bind(this.clone()) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , LvalueRef ::bind ( (first ).clone() ) , ) }   } ;
} first . prefix_inc () ;
} } fn __new_77_const_struct_std_pair_const_class_std_basic_string_char___class_std_function_int__int_____ref ( this: LvalueRef<Const<Self>> , args: LvalueRef<Const<(Value<Vec<i8>>, Value<std_function_int__int__>) >>, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____ > { let this = this.const_cast(); let args = args.const_cast(); return   { __cpp2rust_new_node_28 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __new_77_struct_std___cpp2rust_mapped_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , args_0: RvalueRef<std___cpp2rust_mapped >, args_1: RvalueRef<Vec<i8> >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____ > { let this = this.const_cast(); let args_0 = args_0.as_pointer(); let args_1 = args_1.as_pointer(); return   { __cpp2rust_new_node_29 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args_0 ).clone() ) , RvalueRef ::bind ( (args_1 ).clone() ) , ) }   ;
} fn __new_77_struct_std_pair_const_class_std_basic_string_char___class_std_function_int__int____ ( this: LvalueRef<Const<Self>> , args: RvalueRef<(Value<Vec<i8>>, Value<std_function_int__int__>) >, ) -> Ptr< std___cpp2rust_tree_node_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____ > { let this = this.const_cast(); let args = args.as_pointer(); return   { __cpp2rust_new_node_32 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , RvalueRef ::bind ( (args ).clone() ) , ) }   ;
} fn __lower_bound_81_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > = field!(this , header_).cloned() ;
;
;
let mut link : Ptr< std___cpp2rust_tree_link > = field!(field!(this , header_).cloned() , parent).cloned() ;
;
;
'loop_: while ! ( ( link ).is_null() ) { if ! (   { std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::__key ( (link ).clone() , ) }   ).const_cast() ) , LvalueRef ::bind ( (key ).clone() ) , ) }   ) { bound = (link ).clone() ;
link = field!(link , left).cloned() ;
} else { link = field!(link , right).cloned() ;
} } return bound ;
} fn __find_83_class_std_basic_string_char_ ( this: LvalueRef<Const<Self>> , key: LvalueRef<Const<Vec<i8> >>, ) -> Ptr< std___cpp2rust_tree_link > { let this = this.const_cast(); let key = key.const_cast(); let mut bound : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::__lower_bound_81_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (key ).clone() ) , ) }   ;
;
;
return if (  { (bound ).clone() } == { field!(this , header_).cloned()  }  ) || (   { std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_call ( LvalueRef::bind(field_ptr!(this , compare_) ) , LvalueRef ::bind ( (key ).clone() ) , LvalueRef ::bind ( (  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::__key ( (bound ).clone() , ) }   ).const_cast() ) , ) }   ) { field!(this , header_).cloned() } else { (bound ).clone() } ;
} }
impl Destructible for std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_ { fn destroy ( this: LvalueRef<Self> , ) { let this = this.as_pointer();   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::__destroy ( LvalueRef::bind(this.clone()) , field!(field!(this , header_).cloned() , parent).cloned() , ) }   ;
field!(this , header_).cloned() .delete() ;
Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
} }
impl CopyAssignable for std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_ { fn copy_assign ( this: LvalueRef<Self> , other: LvalueRef<Const<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_ >>, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_ > { let this = this.as_pointer(); let other = other.const_cast(); if   this != ( other )   {   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
field!(this , compare_) .write( field!(other, compare_).read() ) ;
  { __cpp2rust_copy_allocator_47 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::__copy_from ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl MoveAssignable for std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_ { fn move_assign ( this: LvalueRef<Self> , other: RvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_ >, ) -> LvalueRef<std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_ > { let this = this.as_pointer(); let other = other.as_pointer(); if   this != ( other )   {   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::clear ( LvalueRef::bind(this.clone()) , ) }   ;
if   { __cpp2rust_takes_memory_43 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   {   { __cpp2rust_move_allocator_45 ( LvalueRef ::bind ( field_ptr!(this , allocator_) ) , LvalueRef ::bind ( field_ptr!(other , allocator_) ) , ) }   ;
swap((field_ptr!(this , header_) ).bind_lvalue(), (field_ptr!(other , header_) ).bind_lvalue()) ;
swap(((field_ptr!(this , size_) ).reinterpret_cast::<u64 >()).bind_lvalue(), ((field_ptr!(other , size_) ).reinterpret_cast::<u64 >()).bind_lvalue()) ;
} else {   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::__take ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (other ).clone() ) , ) }   ;
} field!(this , compare_) .write( field!(other, compare_).read() ) ;
} return LvalueRef ::bind ( (this ).clone() ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_map_std_basic_string_char___std_function_int__int____value_compare {
    #[offset(0)]
    #[byte_size(1)]
    compare_: std_less_std_basic_string_char__std_char_traits_char___std_allocator_char___,
}
impl std_map_std_basic_string_char___std_function_int__int____value_compare {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____ { #[offset(0)] #[byte_size(24)] pub __base : std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_ , }
impl std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____ { pub fn operator_index_5 ( this: LvalueRef<Self> , key: RvalueRef<Vec<i8> >, ) -> LvalueRef<std_function_int__int__ > { let this = this.as_pointer(); let key = key.as_pointer(); return LvalueRef ::bind ( { temporary!(__tmp_54: Value<(Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_>, Value<bool>) > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_53: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(  * ( { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_53 = Rc::new(RefCell::new(( *( *temporary!(__tmp_54,   { std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____::try_emplace_11 ( LvalueRef::bind(this.clone()) , __tmp_54.as_pointer() , RvalueRef ::bind ( (key ).clone() ) , ) }   ) .upgrade().deref()  ).0.borrow()  ).clone())))) , ) } ) .upgrade().deref()   ).1 .as_pointer() } ) ;
} pub fn at_6 ( this: LvalueRef<Self> , key: LvalueRef<Const<Vec<i8> >>, ) -> LvalueRef<std_function_int__int__ > { let this = this.as_pointer(); let key = key.const_cast(); let position : Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_ > = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::find_56 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) }   )) ;
;
;
if { temporary!(__tmp_55: Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_55 = Rc::new(RefCell::new(  { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::end_21 ( LvalueRef::bind(field_ptr!(this , __base) ) , ) }   ))); operator_eq_67 ( LvalueRef ::bind ( position .as_pointer() ) , LvalueRef ::bind ( __tmp_55.as_pointer() ) , ) }   } { std::process::abort() ;
} return LvalueRef ::bind ( (  * ( { std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_ :: operator_arrow ( LvalueRef::bind(position .as_pointer() ) , ) } ) .upgrade().deref()   ).1 .as_pointer() ) ;
} pub  fn constructor_3(this: Ptr<Self>, _a0: LvalueRef<Const<std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____ >>, ) { let _a0 = _a0.const_cast(); std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::constructor_10(field_ptr!(this, __base), LvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::constructor_12(field_ptr!(this, __base), RvalueRef::bind(field_ptr!(_a0 , __base) )) ;
} pub  fn constructor_11(this: Ptr<Self>, __a0: ParameterObject<CxxInitializerList<(Value<Vec<i8>>, Value<std_function_int__int__>)> >, ) { let __a0 = __a0.as_pointer(); std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::constructor_7(field_ptr!(this, __base), ParameterObject::bind(__a0) ) ;
} pub fn try_emplace_11 ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_>, Value<bool>) > , key: RvalueRef<Vec<i8> >, ) { let this = this.as_pointer(); let key = key.as_pointer();   { std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____::__try_emplace_18_class_std_basic_string_char_ ( LvalueRef::bind(this.clone()) , __return.clone() , RvalueRef ::bind ( (key ).clone() ) , ) }   ;
return ;
;
} fn __try_emplace_18_class_std_basic_string_char_ ( this: LvalueRef<Self> , __return: Ptr< (Value<std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_>, Value<bool>) > , key: RvalueRef<Vec<i8> >, ) { let this = this.as_pointer(); let key = key.as_pointer(); let mut parent : Ptr< std___cpp2rust_tree_link > =   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::__unique_parent ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) }   ;
;
;
if ( parent ).is_null() { __return .write ( (Rc::new(RefCell::new(   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::lower_bound_60 ( LvalueRef::bind(field_ptr!(this , __base) ) , LvalueRef ::bind ( (key ).clone() ) , ) }    )), Rc::new(RefCell::new( false  ))) ) ;
return ;
;
} __return .write ( { temporary!(__tmp_56: Value<std___cpp2rust_mapped > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));(Rc::new(RefCell::new(   { std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::__attach ( LvalueRef::bind(field_ptr!(this , __base) ) , (parent ).clone() ,   { temporary!(__tmp_56 = Rc::new(RefCell::new(<std___cpp2rust_mapped >::default() ))); std___cpp2rust_tree_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int______true_::__new_77_struct_std___cpp2rust_mapped_class_std_basic_string_char_ ( LvalueRef::bind(field_ptr!(this , __base) ) , RvalueRef ::bind ( __tmp_56.as_pointer() ) , RvalueRef ::bind ( (key ).clone() ) , ) }   , ) }    )), Rc::new(RefCell::new( true  ))) } ) ;
return ;
;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_string_view_char__std_char_traits_char__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<i8>,
    #[offset(8)]
    size_: usize,
}
impl std_basic_string_view_char__std_char_traits_char__ {
    pub fn constructor_3(this: Ptr<Self>, mut chars: Ptr<i8>, mut n: usize) {
        field!(this, data_).write((chars).clone());
        field!(this, size_).write(n);
    }
    pub fn constructor_4(this: Ptr<Self>, mut chars: Ptr<i8>) {
        field!(this, data_).write((chars).clone());
        field!(this, size_).write({
            std_basic_string_view_char__std_char_traits_char__::__length((chars).clone())
        });
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return field!(this, size_).read();
    }
    pub fn data(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field!(this, data_).cloned();
    }
    pub fn compare_29(
        this: LvalueRef<Const<Self>>,
        mut other: std_basic_string_view_char__std_char_traits_char__,
    ) -> i32 {
        let this = this.const_cast();
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < field!(this, size_).read()) && (i < other.size_) {
                'for_body: {
                    if {
                        char_traits_lt_69(
                            LvalueRef::bind(field!(this, data_).cloned().offset((i) as isize)),
                            LvalueRef::bind(other.data_.offset((i) as isize)),
                        )
                    } {
                        return -1_i32;
                    }
                    if {
                        char_traits_lt_69(
                            LvalueRef::bind(other.data_.offset((i) as isize)),
                            LvalueRef::bind(field!(this, data_).cloned().offset((i) as isize)),
                        )
                    } {
                        return 1;
                    }
                }
                i.prefix_inc();
            }
        }
        return if field!(this, size_).read() < other.size_ {
            -1_i32
        } else {
            if field!(this, size_).read() > other.size_ {
                1
            } else {
                0
            }
        };
    }
    fn __length(mut chars: Ptr<i8>) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_57: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !({
                temporary!(__tmp_57 = Rc::new(RefCell::new(0_i8)));
                char_traits_eq_70(
                    LvalueRef::bind(chars.offset((n) as isize)),
                    LvalueRef::bind(__tmp_57.as_pointer()),
                )
            })
        } {
            n.prefix_inc();
        }
        return n;
    }
}
pub fn operator_eq_48(
    a: std_basic_string_view_char__std_char_traits_char__,
    b: std_basic_string_view_char__std_char_traits_char__,
) -> bool {
    let a: Value<std_basic_string_view_char__std_char_traits_char__> = Rc::new(RefCell::new(a));
    let b: Value<std_basic_string_view_char__std_char_traits_char__> = Rc::new(RefCell::new(b));
    return (({
        std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(a.as_pointer()))
    }) == ({
        std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(b.as_pointer()))
    })) && (({
        std_basic_string_view_char__std_char_traits_char__::compare_29(
            LvalueRef::bind(a.as_pointer()),
            { (*b.borrow()).clone() },
        )
    }) == 0);
}
pub fn operator_cmp_0(
    a: std_basic_string_view_char__std_char_traits_char__,
    mut b: std_basic_string_view_char__std_char_traits_char__,
) -> libcc2rs::StrongOrdering {
    let a: Value<std_basic_string_view_char__std_char_traits_char__> = Rc::new(RefCell::new(a));
    let mut order: i32 = {
        std_basic_string_view_char__std_char_traits_char__::compare_29(
            LvalueRef::bind(a.as_pointer()),
            (b).clone(),
        )
    };
    return if order < 0 {
        *libcc2rs::strong_ordering_less().upgrade().deref()
    } else {
        if order > 0 {
            *libcc2rs::strong_ordering_greater().upgrade().deref()
        } else {
            *libcc2rs::strong_ordering_equivalent().upgrade().deref()
        }
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_Person_ {}
impl std_default_delete_Person_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<Person>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(40usize > 0_usize, "sizeof(T) > 0");;
        {
            let __p = (p).clone();
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
}
impl std___unique_ptr_data_Person_ptr__std_default_delete_Person___true_ {
    pub fn constructor_4_1(
        this: Ptr<Self>,
        mut p: Ptr<Person>,
        _a1: LvalueRef<std___unique_ptr_data_Person_ptr__std_default_delete_Person___true_>,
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
pub struct std___unique_ptr_data_Person_ptr__std_default_delete_Person___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<Person>,
}
impl std___unique_ptr_data_Person_ptr__std_default_delete_Person___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<Person>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<Person>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_Person_> =
            Rc::new(RefCell::new(<std_default_delete_Person_>::default()));
        std_default_delete_Person_::operator_call(
            LvalueRef::bind(deleter.as_pointer()),
            (p).clone(),
        );
    }
    pub fn __reset(this: LvalueRef<Self>, mut p: Ptr<Person>) {
        let this = this.as_pointer();
        let mut old: Ptr<Person> = field!(this, pointer_).cloned();
        field!(this, pointer_).write((p).clone());
        if !((old).is_null()) {
            {
                std___unique_ptr_data_Person_ptr__std_default_delete_Person___true_::__destroy(
                    LvalueRef::bind(this.clone()),
                    (old).clone(),
                )
            };
        }
    }
    pub fn __swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std___unique_ptr_data_Person_ptr__std_default_delete_Person___true_>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        let mut p: Ptr<Person> = field!(this, pointer_).cloned();
        field!(this, pointer_).write(field!(other, pointer_).cloned());
        field!(other, pointer_).write((p).clone());
    }
    pub fn __assign_8_struct_Person_ptr_struct_std_default_delete_struct_Person__1(
        this: LvalueRef<Self>,
        mut p: Ptr<Person>,
        _a1: LvalueRef<std___unique_ptr_data_Person_ptr__std_default_delete_Person___true_>,
    ) {
        let this = this.as_pointer();
        let _a1 = _a1.as_pointer();
        {
            std___unique_ptr_data_Person_ptr__std_default_delete_Person___true_::__reset(
                LvalueRef::bind(this.clone()),
                (p).clone(),
            )
        };
    }
}
impl std_unique_ptr_Person__std_default_delete_Person__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<Person>) {
        std___unique_ptr_data_Person_ptr__std_default_delete_Person___true_::constructor_2(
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
pub struct std_unique_ptr_Person__std_default_delete_Person__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_Person_ptr__std_default_delete_Person___true_,
}
impl std_unique_ptr_Person__std_default_delete_Person__ {
    pub fn constructor_6(
        this: Ptr<Self>,
        other: RvalueRef<std_unique_ptr_Person__std_default_delete_Person__>,
    ) {
        let other = other.as_pointer();
        std___unique_ptr_data_Person_ptr__std_default_delete_Person___true_::constructor_4_1(
            field_ptr!(this, data_),
            {
                std_unique_ptr_Person__std_default_delete_Person__::release(LvalueRef::bind(
                    (other).clone(),
                ))
            },
            LvalueRef::bind(field_ptr!(other, data_)),
            TrueType,
        );
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<Person> {
        let this = this.const_cast();
        return field!(field!(this, data_), pointer_).cloned();
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<Person> {
        let this = this.as_pointer();
        let mut p: Ptr<Person> = field!(field!(this, data_), pointer_).cloned();
        field!(field!(this, data_), pointer_).write(Ptr::<Person>::null());
        return p;
    }
    pub fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_unique_ptr_Person__std_default_delete_Person__>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            std___unique_ptr_data_Person_ptr__std_default_delete_Person___true_::__swap(
                LvalueRef::bind(field_ptr!(this, data_)),
                LvalueRef::bind(field_ptr!(other, data_)),
            )
        };
    }
}
impl Destructible for std_unique_ptr_Person__std_default_delete_Person__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((field!(field!(this, data_), pointer_).cloned()).is_null()) {
            {
                std___unique_ptr_data_Person_ptr__std_default_delete_Person___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    field!(field!(this, data_), pointer_).cloned(),
                )
            };
        }
        field!(field!(this, data_), pointer_).write(Ptr::<Person>::null());
    }
}
impl MoveAssignable for std_unique_ptr_Person__std_default_delete_Person__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unique_ptr_Person__std_default_delete_Person__>,
    ) -> LvalueRef<std_unique_ptr_Person__std_default_delete_Person__> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            std___unique_ptr_data_Person_ptr__std_default_delete_Person___true_::__assign_8_struct_Person_ptr_struct_std_default_delete_struct_Person__1 ( LvalueRef::bind(field_ptr!(this , data_) ) ,   { std_unique_ptr_Person__std_default_delete_Person__::release ( LvalueRef::bind((other ).clone()) , ) }   , LvalueRef ::bind ( field_ptr!(other , data_) ) , )
        };
        return LvalueRef::bind((this).clone());
    }
}
pub fn make_unique_71(
    __return: Ptr<std_unique_ptr_Person__std_default_delete_Person__>,
    args: RvalueRef<Person>,
) {
    let args = args.as_pointer();
    std_unique_ptr_Person__std_default_delete_Person__::constructor_3_1(__return.clone(), {
        let __p = Ptr::alloc(<Person as ZeroInitialization>::zero_init());
        Person::constructor_3(__p.clone(), RvalueRef::bind((args).clone()));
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
pub struct std_priority_queue_Person__std_vector_Person__std_allocator_Person____ByAge_ {
    #[offset(0)]
    #[byte_size(24)]
    c: CxxVector<Person>,
    #[offset(24)]
    #[byte_size(1)]
    comp: ByAge,
}
impl std_priority_queue_Person__std_vector_Person__std_allocator_Person____ByAge_ {
    pub fn constructor_1(this: Ptr<Self>) {
        CxxVector::construct(field_ptr!(this, c), ());
        field!(this, comp).write(<ByAge>::default());
    }
    pub fn top(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Person>> {
        let this = this.const_cast();
        return LvalueRef::bind({ ((*this.upgrade().deref()).c).front() });
    }
    pub fn push_18(this: LvalueRef<Self>, value: RvalueRef<Person>) {
        let this = this.as_pointer();
        let value = value.as_pointer();
        CxxVector::push_back(
            (field_ptr!(this, c)).bind_lvalue(),
            ((value).clone()).bind_rvalue(),
        );
        {
            temporary!(__tmp_58: Value<RandomAccessIterator<Person> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_59: Value<RandomAccessIterator<Person> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_58 = Rc::new(RefCell::new(((*this.upgrade().deref()).c).begin())));
                temporary!(__tmp_59 = Rc::new(RefCell::new(((*this.upgrade().deref()).c).end())));
                push_heap_72(
                    ParameterObject::bind(__tmp_58.as_pointer()),
                    ParameterObject::bind(__tmp_59.as_pointer()),
                    field!(this, comp).read(),
                )
            }
        };
    }
    pub fn constructor_16(
        this: Ptr<Self>,
        _a0: RvalueRef<
            std_priority_queue_Person__std_vector_Person__std_allocator_Person____ByAge_,
        >,
    ) {
        let _a0 = _a0.as_pointer();
        CxxVector::construct(field_ptr!(this, c), ((field_ptr!(_a0, c)).bind_rvalue(),));
        field!(this, comp).write({ (*_a0.upgrade().deref()).comp });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_ranges___detail___box__lambda_at_callback_styles_cpp_71_16__ {
    #[offset(0)]
    #[byte_size(1)]
    _M_value: FnPtr<fn(std_basic_string_view_char__std_char_traits_char__) -> usize>,
}
impl std_ranges___detail___box__lambda_at_callback_styles_cpp_71_16__ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, _M_value).write(FnPtr::<
            fn(std_basic_string_view_char__std_char_traits_char__) -> usize,
        >::new(
            |s: std_basic_string_view_char__std_char_traits_char__| -> usize {
                {
                    let s: Value<std_basic_string_view_char__std_char_traits_char__> =
                        Rc::new(RefCell::new(s));
                    return {
                        std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                            s.as_pointer(),
                        ))
                    };
                }
            },
        ));
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        t_: RvalueRef<FnPtr<fn(std_basic_string_view_char__std_char_traits_char__) -> usize>>,
    ) {
        let t_ = t_.as_pointer();
        field!(this, _M_value).write((*t_.upgrade().deref()).move_from());
    }
    pub fn operator_deref_12(
        this: LvalueRef<Self>,
    ) -> LvalueRef<FnPtr<fn(std_basic_string_view_char__std_char_traits_char__) -> usize>> {
        let this = this.as_pointer();
        return LvalueRef::bind(overlapped_field_ptr!(this, _M_value));
    }
    pub fn operator_deref_13(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<FnPtr<fn(std_basic_string_view_char__std_char_traits_char__) -> usize>>>
    {
        let this = this.const_cast();
        return LvalueRef::bind(overlapped_field_ptr!(this, _M_value));
    }
}
impl std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_callback_styles_cpp_71_16__ { pub  fn constructor_1_1(this: Ptr<Self>, mut _a0: i32 , arg_: LvalueRef<FnPtr<fn(std_basic_string_view_char__std_char_traits_char__ ,) -> usize > >, ) { let arg_ = arg_.as_pointer(); field!(this, __base).write(<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_callback_styles_cpp_71_16___ >::default() ); field!(this, _M_arg).write((*arg_.upgrade().deref()) .copy_from() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_callback_styles_cpp_71_16__ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_callback_styles_cpp_71_16___ , #[offset(0)] #[byte_size(1)] pub _M_arg : FnPtr<fn(std_basic_string_view_char__std_char_traits_char__ ,) -> usize > , }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_callback_styles_cpp_71_16__ { pub fn operator_call_2_class_std_vector_class_std_basic_string_char____ref ( this: LvalueRef<Const<Self>> , r_: LvalueRef<CxxVector<Vec<i8>> >, ) -> std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_callback_styles_cpp_71_16__ { let this = this.const_cast(); let r_ = r_.as_pointer(); return { temporary!(__tmp_60: Value<std_ranges_views__Transform > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_ranges_views__Transform :: operator_call_1_class_std_vector_class_std_basic_string_char____ref_const_class__lambda_at_callback_styles_cpp_71_16__ref ( LvalueRef::bind(temporary!(__tmp_60 = Rc::new(RefCell::new(<std_ranges_views__Transform >::default() )))) , LvalueRef ::bind ( (r_ ).clone() ) , LvalueRef ::bind ( field_ptr!(this , _M_arg) ) , ) }   } ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_callback_styles_cpp_71_16___
{}pub fn operator_bitor_74 ( r_: LvalueRef<CxxVector<Vec<i8>> >, self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_callback_styles_cpp_71_16__ >, ) -> std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_callback_styles_cpp_71_16__{
    let r_ = r_.as_pointer();
    let self__ = self__.as_pointer();
    return {
        std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_callback_styles_cpp_71_16__ :: operator_call_2_class_std_vector_class_std_basic_string_char____ref ( LvalueRef::bind((self__ ).clone()) , LvalueRef ::bind ( (r_ ).clone() ) , )
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Transform_ {}
impl std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Transform_ {
    pub fn operator_call_1_class__lambda_at_callback_styles_cpp_71_16__ref ( this: LvalueRef<Const<Self>> , args_: LvalueRef<FnPtr<fn(std_basic_string_view_char__std_char_traits_char__ ,) -> usize > >, ) -> std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_callback_styles_cpp_71_16__{
        let this = this.const_cast();
        let args_ = args_.as_pointer();
        return {
            let __v: Value<std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_callback_styles_cpp_71_16__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_callback_styles_cpp_71_16__::constructor_1_1(__v.as_pointer(), 0 , LvalueRef::bind((args_ ).clone() )) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
}
impl std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_callback_styles_cpp_71_16__ { }
impl std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ { pub  fn constructor_1_1(this: Ptr<Self>, t_: LvalueRef<CxxVector<Vec<i8>> >, ) { let t_ = t_.as_pointer(); field!(this, __base).write(<std_ranges_view_interface_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ >::default() ); field!(this, _M_r).write( (t_ ).clone()  ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_view_interface_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char______ , #[offset(0)] #[byte_size(8)] _M_r : Ptr< CxxVector<Vec<i8>> > , }
impl std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ { pub fn begin ( this: LvalueRef<Const<Self>> , __return: Ptr< RandomAccessIterator<Vec<i8>> > , ) { let this = this.const_cast(); std_ranges___access__Begin :: operator_call_2_class_std_vector_class_std_basic_string_char____ref ( LvalueRef::bind(begin_1.with(|v| v.as_pointer()) ) , __return.clone() , LvalueRef ::bind ( field!(this , _M_r).cloned() ) , ) ;
return ;
;
} pub fn end ( this: LvalueRef<Const<Self>> , __return: Ptr< RandomAccessIterator<Vec<i8>> > , ) { let this = this.const_cast(); std_ranges___access__End :: operator_call_2_class_std_vector_class_std_basic_string_char____ref ( LvalueRef::bind(end_2.with(|v| v.as_pointer()) ) , __return.clone() , LvalueRef ::bind ( field!(this , _M_r).cloned() ) , ) ;
return ;
;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_callback_styles_cpp_71_16_____iter_cat_false_
{}
impl std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_callback_styles_cpp_71_16_____iter_cat_false_ { fn _S_iter_cat ( ) -> InputIteratorTag { ;
;
;
;
{ return InputIteratorTag ;
} panic!("ub: non-void function does not return a value") } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_callback_styles_cpp_71_16_____iter_cat_true_
{}
impl std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_callback_styles_cpp_71_16_____iter_cat_true_ { fn _S_iter_cat ( ) -> InputIteratorTag { ;
;
;
;
{ return InputIteratorTag ;
} panic!("ub: non-void function does not return a value") } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_callback_styles_cpp_71_16____Sentinel_false_
{
    #[offset(0)]
    #[byte_size(8)]
    _M_end: RandomAccessIterator<Vec<i8>>,
}
impl std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_callback_styles_cpp_71_16____Sentinel_false_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, _M_end).write(RandomAccessIterator::default() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_callback_styles_cpp_71_16____Sentinel_true_
{
    #[offset(0)]
    #[byte_size(8)]
    _M_end: RandomAccessIterator<Vec<i8>>,
}
impl std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_callback_styles_cpp_71_16____Sentinel_true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, _M_end).write(RandomAccessIterator::default() ); } }
pub fn operator_eq_75(
    x_: LvalueRef<Const<std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_callback_styles_cpp_71_16____Iterator_false_ >>,
    y_: LvalueRef<Const<std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_callback_styles_cpp_71_16____Iterator_false_ >>,
) -> bool {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    return Cpp17EqualityComparable::is_equal(
        (field_ptr!(x_, _M_current)).bind_lvalue_const(),
        (field_ptr!(y_, _M_current)).bind_lvalue_const(),
    );
}
pub fn operator_cmp_76(
    x_: LvalueRef<Const<std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_callback_styles_cpp_71_16____Iterator_false_ >>,
    y_: LvalueRef<Const<std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_callback_styles_cpp_71_16____Iterator_false_ >>,
) -> libcc2rs::StrongOrdering {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    return {
        __normal_iterator_operator_Spaceship_77(
            LvalueRef::bind(field_ptr!(x_, _M_current)),
            LvalueRef::bind(field_ptr!(y_, _M_current)),
        )
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_callback_styles_cpp_71_16____Iterator_false_ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_callback_styles_cpp_71_16_____iter_cat_false_ , #[offset(0)] #[byte_size(8)] _M_current : RandomAccessIterator<Vec<i8>> , #[offset(8)] #[byte_size(8)] _M_parent : Ptr< std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_callback_styles_cpp_71_16__ > , }
impl std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_callback_styles_cpp_71_16____Iterator_false_ { fn _S_iter_concept ( ) -> RandomAccessIteratorTag { { return RandomAccessIteratorTag ;
} panic!("ub: non-void function does not return a value") } pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, __base).write(<std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_callback_styles_cpp_71_16_____iter_cat_false_ >::default() ); field!(this, _M_current).write(RandomAccessIterator::default() ); field!(this, _M_parent).write(Ptr::<std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_callback_styles_cpp_71_16__>::null() ); } pub  fn constructor_2(this: Ptr<Self>, mut parent_: Ptr< std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_callback_styles_cpp_71_16__ > , current_: ParameterObject<RandomAccessIterator<Vec<i8>> >, ) { let current_ = current_.as_pointer(); field!(this, __base).write(<std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_callback_styles_cpp_71_16_____iter_cat_false_ >::default() ); Constructor::construct( field_ptr!(this, _M_current) , (((current_ ).clone()).bind_rvalue(),)) ;
field!(this, _M_parent).write((parent_ ).clone() ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> u64 { let this = this.const_cast(); return   { __invoke_13 ( LvalueRef ::bind ( (  { std_ranges___detail___box__lambda_at_callback_styles_cpp_71_16__ :: operator_deref_12 ( LvalueRef::bind(field_ptr!(field!(this , _M_parent).cloned() , _M_fun) ) , ) }   ).as_pointer() ) , LvalueRef ::bind ( (Indirection::indirection((field_ptr!(this , _M_current) ).bind_lvalue_const())).as_pointer() ) , ) }   ;
} pub fn operator_inc_8 ( this: LvalueRef<Self> , ) -> LvalueRef<std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_callback_styles_cpp_71_16____Iterator_false_ > { let this = this.as_pointer(); PrefixIncrement::prefix_increment((field_ptr!(this , _M_current) ).bind_lvalue()).as_pointer() ;
return LvalueRef ::bind ( (this ).clone() ) ;
} }
impl IteratorTraits for std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_callback_styles_cpp_71_16____Iterator_false_ { type DifferenceType = i64 ; type ValueType = u64 ; type Pointer = () ; type Reference = u64 ; type IteratorCategory = InputIteratorTag ; }
pub fn operator_cmp_78(
    x_: LvalueRef<Const<std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_callback_styles_cpp_71_16____Iterator_true_ >>,
    y_: LvalueRef<Const<std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_callback_styles_cpp_71_16____Iterator_true_ >>,
) -> libcc2rs::StrongOrdering {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    return {
        __normal_iterator_operator_Spaceship_77(
            LvalueRef::bind(field_ptr!(x_, _M_current)),
            LvalueRef::bind(field_ptr!(y_, _M_current)),
        )
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_callback_styles_cpp_71_16____Iterator_true_ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_callback_styles_cpp_71_16_____iter_cat_true_ , #[offset(0)] #[byte_size(8)] _M_current : RandomAccessIterator<Vec<i8>> , #[offset(8)] #[byte_size(8)] _M_parent : Ptr< std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_callback_styles_cpp_71_16__ > , }
impl std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_callback_styles_cpp_71_16____Iterator_true_ { fn _S_iter_concept ( ) -> RandomAccessIteratorTag { { return RandomAccessIteratorTag ;
} panic!("ub: non-void function does not return a value") } pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, __base).write(<std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_callback_styles_cpp_71_16_____iter_cat_true_ >::default() ); field!(this, _M_current).write(RandomAccessIterator::default() ); field!(this, _M_parent).write(Ptr::<std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_callback_styles_cpp_71_16__>::null() ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> u64 { let this = this.const_cast(); return   { __invoke_18 ( LvalueRef ::bind ( (  { std_ranges___detail___box__lambda_at_callback_styles_cpp_71_16__ :: operator_deref_13 ( LvalueRef::bind(field_ptr!(field!(this , _M_parent).cloned() , _M_fun) ) , ) }   ).const_cast() ) , LvalueRef ::bind ( (Indirection::indirection((field_ptr!(this , _M_current) ).bind_lvalue_const())).as_pointer() ) , ) }   ;
} }
impl IteratorTraits for std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_callback_styles_cpp_71_16____Iterator_true_ { type DifferenceType = i64 ; type ValueType = u64 ; type Pointer = () ; type Reference = u64 ; type IteratorCategory = InputIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_callback_styles_cpp_71_16__ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_view_interface_std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_callback_styles_cpp_71_16___ , #[offset(0)] #[byte_size(8)] pub _M_base : std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ , #[offset(0)] #[byte_size(1)] _M_fun : std_ranges___detail___box__lambda_at_callback_styles_cpp_71_16__ , }
impl std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_callback_styles_cpp_71_16__ { pub  fn constructor_2(this: Ptr<Self>, mut base_: std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ , fun_: FnPtr<fn(std_basic_string_view_char__std_char_traits_char__ ,) -> usize > , ) { let fun_ : Value<FnPtr<fn(std_basic_string_view_char__std_char_traits_char__ ,) -> usize > >  = Rc::new(RefCell::new(fun_)) ;
field!(this, __base).write(<std_ranges_view_interface_std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_callback_styles_cpp_71_16___ >::default() ); field!(this, _M_base).write((base_ ).clone() ); std_ranges___detail___box__lambda_at_callback_styles_cpp_71_16__::constructor_3(field_ptr!(this, _M_fun), RvalueRef::bind(fun_ .as_pointer() )) ;
} pub fn begin_5 ( this: LvalueRef<Self> , ) -> std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_callback_styles_cpp_71_16____Iterator_false_ { let this = this.as_pointer(); { temporary!(__tmp_61: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));return { let __v: Value<std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_callback_styles_cpp_71_16____Iterator_false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_callback_styles_cpp_71_16____Iterator_false_::constructor_2(__v.as_pointer(), (this ).clone() , ParameterObject::bind(temporary!(__tmp_61, std_ranges___access__Begin :: operator_call_2_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char______ref ( LvalueRef::bind(begin_1.with(|v| v.as_pointer()) ) , __tmp_61.as_pointer() , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) )) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } } ;
} pub fn end_8 ( this: LvalueRef<Self> , ) -> std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_callback_styles_cpp_71_16____Iterator_false_ { let this = this.as_pointer(); { temporary!(__tmp_62: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));return { let __v: Value<std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_callback_styles_cpp_71_16____Iterator_false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_callback_styles_cpp_71_16____Iterator_false_::constructor_2(__v.as_pointer(), (this ).clone() , ParameterObject::bind(temporary!(__tmp_62, std_ranges___access__End :: operator_call_2_class_std_ranges_ref_view_class_std_vector_class_std_basic_string_char______ref ( LvalueRef::bind(end_2.with(|v| v.as_pointer()) ) , __tmp_62.as_pointer() , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) )) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } } ;
} }
thread_local!(
    pub static _S_arity_79: Value<i32> = Rc::new(RefCell::new(2));
);
thread_local!(
    pub static _S_has_simple_extra_args_80: Value<bool> = Rc::new(RefCell::new(true));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views__Transform {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Transform_,
}
impl std_ranges_views__Transform {
    pub fn operator_call_1_class_std_vector_class_std_basic_string_char____ref_const_class__lambda_at_callback_styles_cpp_71_16__ref ( this: LvalueRef<Const<Self>> , r_: LvalueRef<CxxVector<Vec<i8>> >, f_: LvalueRef<Const<FnPtr<fn(std_basic_string_view_char__std_char_traits_char__ ,) -> usize > >>, ) -> std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_callback_styles_cpp_71_16__{
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        let f_ = f_.const_cast();
        return {
            let __v: Value<std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_callback_styles_cpp_71_16__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_callback_styles_cpp_71_16__::constructor_2(__v.as_pointer(), { let __v: Value<std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char_____::constructor_1_1(__v.as_pointer(), LvalueRef::bind((r_ ).clone() )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , { (*f_.upgrade().deref()) .copy_from()  }) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
}
thread_local!(
    pub static transform_81: Value<std_ranges_views__Transform> =
        Rc::new(RefCell::new(<std_ranges_views__Transform>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct Person {
    #[offset(0)]
    #[byte_size(32)]
    pub name: Vec<i8>,
    #[offset(32)]
    pub age: i32,
}
impl Person {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Person>) {
        let _a0 = _a0.as_pointer();
        field!(this, name).write(field!(_a0, name).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        field!(this, age).write({ (*_a0.upgrade().deref()).age });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, name).write(vec![0]);
        field!(this, age).write(0_i32);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct ByAge {}
impl ByAge {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Person>>,
        b: LvalueRef<Const<Person>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return { field!(a, age).read() } < { field!(b, age).read() };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Hash {}
impl Hash {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        s: std_basic_string_view_char__std_char_traits_char__,
    ) -> usize {
        let this = this.const_cast();
        let s: Value<std_basic_string_view_char__std_char_traits_char__> = Rc::new(RefCell::new(s));
        return {
            temporary!(__tmp_63: Value<std_hash_std_basic_string_view_char__std_char_traits_char___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_hash_std_basic_string_view_char__std_char_traits_char___::operator_call(
                    LvalueRef::bind(temporary!(
                        __tmp_63 = Rc::new(RefCell::new(
                            <std_hash_std_basic_string_view_char__std_char_traits_char___>::default(
                            )
                        ))
                    )),
                    LvalueRef::bind(s.as_pointer()),
                )
            }
        };
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(
        v,
        CxxVector<std_unique_ptr_Person__std_default_delete_Person__>,
        |v| CxxVector::construct(v.clone(), ())
    );
    {
        temporary!(__tmp_65: Value<Person > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_64: Value<std_unique_ptr_Person__std_default_delete_Person__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back(
            (v.as_pointer()).bind_lvalue(),
            (temporary!(__tmp_64, {
                temporary!(
                    __tmp_65 = Rc::new(RefCell::new(Person {
                        name: {
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"zoe")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        },
                        age: 30,
                    }))
                );
                make_unique_71(
                    __tmp_64.as_pointer(),
                    RvalueRef::bind(__tmp_65.as_pointer()),
                )
            }))
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_67: Value<Person > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_66: Value<std_unique_ptr_Person__std_default_delete_Person__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back(
            (v.as_pointer()).bind_lvalue(),
            (temporary!(__tmp_66, {
                temporary!(
                    __tmp_67 = Rc::new(RefCell::new(Person {
                        name: {
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"al")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        },
                        age: 20,
                    }))
                );
                make_unique_71(
                    __tmp_66.as_pointer(),
                    RvalueRef::bind(__tmp_67.as_pointer()),
                )
            }))
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_68: Value<RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_69: Value<RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_68 = Rc::new(RefCell::new((*v.borrow()).begin())));
            temporary!(__tmp_69 = Rc::new(RefCell::new((*v.borrow()).end())));
            sort_82(
                ParameterObject::bind(__tmp_68.as_pointer()),
                ParameterObject::bind(__tmp_69.as_pointer()),
                lambda!(Generic, {}, |a: LvalueRef<
                    Const<std_unique_ptr_Person__std_default_delete_Person__>,
                >,
                                      b: LvalueRef<
                    Const<std_unique_ptr_Person__std_default_delete_Person__>,
                >|
                 -> bool {
                    let a = a.const_cast();
                    let b = b.const_cast();
                    return {
                        field!(
                            {
                                std_unique_ptr_Person__std_default_delete_Person__::operator_arrow(
                                    LvalueRef::bind((a).clone()),
                                )
                            },
                            age
                        )
                        .read()
                    } < {
                        field!(
                            {
                                std_unique_ptr_Person__std_default_delete_Person__::operator_arrow(
                                    LvalueRef::bind((b).clone()),
                                )
                            },
                            age
                        )
                        .read()
                    };
                }),
            )
        }
    };
    printf!(
        b"%s\n",
        field_ref!(
            {
                std_unique_ptr_Person__std_default_delete_Person__::operator_arrow(LvalueRef::bind(
                    { (*v.borrow()).element(0_usize) },
                ))
            },
            name
        )
        .decay()
    );
    {
        let __v: Value<RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_ranges___sort_fn :: operator_call_2_class_std_vector_class_std_unique_ptr_struct_Person____ref_struct_std_greater_void__class__lambda_at_callback_styles_cpp_45_21_ ( LvalueRef::bind(sort_23.with(|v| v.as_pointer()) ) , __v.as_pointer() , LvalueRef ::bind ( v .as_pointer() ) , <std_greater_void_ >::default() , FnPtr::<fn(LvalueRef<Const<std_unique_ptr_Person__std_default_delete_Person__ >>,) -> i32 >::new ( | p: LvalueRef<Const<std_unique_ptr_Person__std_default_delete_Person__ >>, | -> i32 { { let p = p.const_cast(); return field!(  { std_unique_ptr_Person__std_default_delete_Person__ :: operator_arrow ( LvalueRef::bind((p ).clone()) , ) }   , age).read() ;
} } ) , ) ;
    };
    printf!(
        b"%s\n",
        field_ref!(
            {
                std_unique_ptr_Person__std_default_delete_Person__::operator_arrow(LvalueRef::bind(
                    { (*v.borrow()).element(0_usize) },
                ))
            },
            name
        )
        .decay()
    );
    {
        let __v: Value<RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__>> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_ranges___sort_fn :: operator_call_2_class_std_vector_class_std_unique_ptr_struct_Person____ref_struct_std_ranges_less_class__lambda_at_callback_styles_cpp_48_21_ ( LvalueRef::bind(sort_23.with(|v| v.as_pointer()) ) , __v.as_pointer() , LvalueRef ::bind ( v .as_pointer() ) , <std_ranges_less >::default() , lambda! ( Generic , { } , | p: LvalueRef<Const<std_unique_ptr_Person__std_default_delete_Person__ >>, | -> std_basic_string_view_char__std_char_traits_char__ { let p = p.const_cast(); return   { basic_string_convert_14 ( LvalueRef ::bind ( field_ref!(  { std_unique_ptr_Person__std_default_delete_Person__ :: operator_arrow ( LvalueRef::bind((p ).clone()) , ) }   , name).as_pointer() ) , ) }   ;
} ) , ) ;
    };
    printf!(
        b"%s\n",
        field_ref!(
            {
                std_unique_ptr_Person__std_default_delete_Person__::operator_arrow(LvalueRef::bind(
                    { (*v.borrow()).element(0_usize) },
                ))
            },
            name
        )
        .decay()
    );
    object!(
        q,
        std_priority_queue_Person__std_vector_Person__std_allocator_Person____ByAge_::constructor_1(
        )
    );
    {
        temporary!(__tmp_70: Value<Person > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_70 = Rc::new(RefCell::new(Person {
                    name: {
                        let mut __bytes = (Ptr::<i8>::from_string_literal(b"a")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    },
                    age: 1,
                }))
            );
            std_priority_queue_Person__std_vector_Person__std_allocator_Person____ByAge_::push_18(
                LvalueRef::bind(q.as_pointer()),
                RvalueRef::bind(__tmp_70.as_pointer()),
            )
        }
    };
    {
        temporary!(__tmp_71: Value<Person > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_71 = Rc::new(RefCell::new(Person {
                    name: {
                        let mut __bytes = (Ptr::<i8>::from_string_literal(b"b")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    },
                    age: 5,
                }))
            );
            std_priority_queue_Person__std_vector_Person__std_allocator_Person____ByAge_::push_18(
                LvalueRef::bind(q.as_pointer()),
                RvalueRef::bind(__tmp_71.as_pointer()),
            )
        }
    };
    {
        temporary!(__tmp_72: Value<Person > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_72 = Rc::new(RefCell::new(Person {
                    name: {
                        let mut __bytes = (Ptr::<i8>::from_string_literal(b"c")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    },
                    age: 3,
                }))
            );
            std_priority_queue_Person__std_vector_Person__std_allocator_Person____ByAge_::push_18(
                LvalueRef::bind(q.as_pointer()),
                RvalueRef::bind(__tmp_72.as_pointer()),
            )
        }
    };
    printf!(
        b"%s\n",
        field_ref!(
            ({
                std_priority_queue_Person__std_vector_Person__std_allocator_Person____ByAge_::top(
                    LvalueRef::bind(q.as_pointer()),
                )
            })
            .const_cast(),
            name
        )
        .decay()
    );
    object!(l,  std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____  , |l| { temporary!(__tmp_74: Value<Box<[ Vec<i8> ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));temporary!(__tmp_73: Value<CxxInitializerList<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_75: Value<CxxAllocator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::constructor_6(l.clone(), ParameterObject::bind(temporary!(__tmp_73 = Rc::new(RefCell::new(CxxInitializerList::new( temporary!(__tmp_74 = Rc::new(RefCell::new(Box::<[_]>::from( [ {let mut __bytes = (Ptr::<i8 >::from_string_literal(b"bb" ) ).to_c_bytes(); __bytes.push(0); __bytes} , {let mut __bytes = (Ptr::<i8 >::from_string_literal(b"a" ) ).to_c_bytes(); __bytes.push(0); __bytes} , {let mut __bytes = (Ptr::<i8 >::from_string_literal(b"ccc" ) ).to_c_bytes(); __bytes.push(0); __bytes} , ] ) ))).decay()  , 3) )))) , LvalueRef::bind(temporary!(__tmp_75 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) ))  });
    {
        std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::sort_73_class__lambda_at_callback_styles_cpp_56_10_ ( LvalueRef::bind(l .as_pointer() ) , FnPtr::<fn(std_basic_string_view_char__std_char_traits_char__ ,std_basic_string_view_char__std_char_traits_char__ ,) -> bool >::new ( | a : std_basic_string_view_char__std_char_traits_char__ , b : std_basic_string_view_char__std_char_traits_char__ , | -> bool { { let a : Value<std_basic_string_view_char__std_char_traits_char__ >  = Rc::new(RefCell::new(a)) ;
let b : Value<std_basic_string_view_char__std_char_traits_char__ >  = Rc::new(RefCell::new(b)) ;
return   ( { std_basic_string_view_char__std_char_traits_char__::size ( LvalueRef::bind(a .as_pointer() ) , ) } ) < ( { std_basic_string_view_char__std_char_traits_char__::size ( LvalueRef::bind(b .as_pointer() ) , ) } )   ;
} } ) , )
    };
    printf!( b"%s\n" ,  (  { std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::front_36 ( LvalueRef::bind(l .as_pointer() ) , ) }   ).as_pointer() .decay()  );
    {
        std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::remove_if_65_class__lambda_at_callback_styles_cpp_60_15_ ( LvalueRef::bind(l .as_pointer() ) , FnPtr::<fn(std_basic_string_view_char__std_char_traits_char__ ,) -> bool >::new ( | mut s : std_basic_string_view_char__std_char_traits_char__ , | -> bool { { return   { operator_eq_48 ( s , { let __v: Value<std_basic_string_view_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_basic_string_view_char__std_char_traits_char__::constructor_4(__v.as_pointer(), Ptr::<i8 >::from_string_literal(b"a" ) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , ) }   ;
} } ) , )
    };
    printf!(b"%zu\n", {
        std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::size ( LvalueRef::bind(l .as_pointer() ) , )
    });
    object!(
        d,
        std_deque_const_char_ptr__std_allocator_const_char_ptr__,
        |d| {
            temporary!(__tmp_77: Value<Box<[ Ptr< i8 > ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
            temporary!(__tmp_76: Value<CxxInitializerList<Ptr< i8 >> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_78: Value<CxxAllocator<Ptr< i8 >> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_deque_const_char_ptr__std_allocator_const_char_ptr__::constructor_6(
                d.clone(),
                ParameterObject::bind(temporary!(
                    __tmp_76 = Rc::new(RefCell::new(CxxInitializerList::new(
                        temporary!(
                            __tmp_77 = Rc::new(RefCell::new(Box::<[_]>::from([
                                Ptr::<i8>::from_string_literal(b"q"),
                                Ptr::<i8>::from_string_literal(b"p"),
                            ])))
                        )
                        .decay(),
                        2
                    )))
                )),
                LvalueRef::bind(temporary!(
                    __tmp_78 = Rc::new(RefCell::new(CxxAllocator::zero_init()))
                )),
            )
        }
    );
    {
        sort_83(
            {
                std_deque_const_char_ptr__std_allocator_const_char_ptr__::begin_19(LvalueRef::bind(
                    d.as_pointer(),
                ))
            },
            {
                std_deque_const_char_ptr__std_allocator_const_char_ptr__::end_22(LvalueRef::bind(
                    d.as_pointer(),
                ))
            },
            FnPtr::<
                fn(
                    std_basic_string_view_char__std_char_traits_char__,
                    std_basic_string_view_char__std_char_traits_char__,
                ) -> bool,
            >::new(
                |mut a: std_basic_string_view_char__std_char_traits_char__,
                 mut b: std_basic_string_view_char__std_char_traits_char__|
                 -> bool {
                    {
                        return libcc2rs::is_lt({ operator_cmp_0(a, b) });
                    }
                },
            ),
        )
    };
    printf!(
        b"%s\n",
        ({
            std_deque_const_char_ptr__std_allocator_const_char_ptr__::operator_index_37(
                LvalueRef::bind(d.as_pointer()),
                0_usize,
            )
        })
        .as_pointer()
        .read()
    );
    object!(um,  std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___  , |um| { temporary!(__tmp_80: Value<Box<[ (Value<Vec<i8>>, Value<i32>) ]> > = Rc::new(RefCell::new((0..1).map(|_| ZeroInitialization::zero_init()).collect())));temporary!(__tmp_79: Value<CxxInitializerList<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_81: Value<Hash > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_82: Value<std_equal_to_void_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_83: Value<CxxAllocator<(Value<Vec<i8>>, Value<i32>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_unordered_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int__Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___::constructor_13(um.clone(), ParameterObject::bind(temporary!(__tmp_79 = Rc::new(RefCell::new(CxxInitializerList::new( temporary!(__tmp_80 = Rc::new(RefCell::new(Box::<[_]>::from( [ (Rc::new(RefCell::new( {let mut __bytes = (Ptr::<i8 >::from_string_literal(b"x" ) ).to_c_bytes(); __bytes.push(0); __bytes}  )), Rc::new(RefCell::new( 1  ))) , ] ) ))).decay()  , 1) )))) , 0_usize , LvalueRef::bind(temporary!(__tmp_81 = Rc::new(RefCell::new(<Hash >::default() ))) ), LvalueRef::bind(temporary!(__tmp_82 = Rc::new(RefCell::new(<std_equal_to_void_ >::default() ))) ), LvalueRef::bind(temporary!(__tmp_83 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) ))  });
    {
        temporary!(__tmp_85: Value<std_basic_string_view_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_84: Value<std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!( b"%d\n" ,  *(  * ( { std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ :: operator_arrow ( LvalueRef::bind(temporary!(__tmp_84 = Rc::new(RefCell::new(  { let __object = field_ptr!(um .as_pointer() , __base) ; temporary!(__tmp_85, std_basic_string_view_char__std_char_traits_char__::constructor_4(__tmp_85.as_pointer(), Ptr::<i8 >::from_string_literal(b"x" ) ) ); std___cpp2rust_hash_table_std_basic_string_char__std_char_traits_char___std_allocator_char____std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___std___cpp2rust_key_of_map_std_basic_string_char__std_char_traits_char___std_allocator_char____int___Hash__std_equal_to_void___std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int____true_::find_66_class_std_basic_string_view_char__struct_Hash_struct_std_equal_to_void__void_struct_std___is_transparent ( LvalueRef::bind(__object) , LvalueRef ::bind ( __tmp_85.as_pointer() ) , ) }   )))) , ) } ) .upgrade().deref()   ).1.borrow()  )
    };
    object!(ops,  std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____  , |ops| { temporary!(__tmp_88: Value<FnPtr<fn(i64 ,) -> i64 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_89: Value<std_negate_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_87: Value<Box<[ (Value<Vec<i8>>, Value<std_function_int__int__>) ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));temporary!(__tmp_86: Value<CxxInitializerList<(Value<Vec<i8>>, Value<std_function_int__int__>)> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____::constructor_11(ops.clone(), ParameterObject::bind(temporary!(__tmp_86 = Rc::new(RefCell::new(CxxInitializerList::new( temporary!(__tmp_87, {   { temporary!(__tmp_88 = Rc::new(RefCell::new(FnPtr::<fn(i64 ,) -> i64 >::new ( | mut x : i64 , | -> i64 { { return   x + 1_i64   ;
} } ) ))); pair_construct_84 ( __tmp_87.as_pointer().decay().offset(0) , Ptr::<i8 >::from_string_literal(b"inc" ) , RvalueRef ::bind ( __tmp_88.as_pointer() ) , ) }   ;
  { temporary!(__tmp_89 = Rc::new(RefCell::new(<std_negate_int_ >::default() ))); pair_construct_85 ( __tmp_87.as_pointer().decay().offset(1) , Ptr::<i8 >::from_string_literal(b"neg" ) , RvalueRef ::bind ( __tmp_89.as_pointer() ) , ) }   ;
} ).decay()  , 2) )))) )  });
    {
        temporary!(__tmp_90: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_91: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d %d\n",
            {
                std_function_int__int__ :: operator_call ( LvalueRef::bind((  { temporary!(__tmp_90 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"inc" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))); std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____ :: operator_index_5 ( LvalueRef::bind(ops .as_pointer() ) , RvalueRef ::bind ( __tmp_90.as_pointer() ) , ) }   ).as_pointer() ) , 1 , )
            },
            {
                std_function_int__int__ :: operator_call ( LvalueRef::bind((  { temporary!(__tmp_91 = Rc::new(RefCell::new({let mut __bytes = (Ptr::<i8 >::from_string_literal(b"neg" ) ).to_c_bytes(); __bytes.push(0); __bytes} ))); std_map_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int____std_less_std_basic_string_char__std_char_traits_char___std_allocator_char_____std_allocator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____::at_6 ( LvalueRef::bind(ops .as_pointer() ) , LvalueRef ::bind ( __tmp_91.as_pointer() ) , ) }   ).as_pointer() ) , 2 , )
            }
        )
    };
    let byLen: Value<FnPtr<fn(std_basic_string_view_char__std_char_traits_char__) -> usize>> =
        Rc::new(RefCell::new(FnPtr::<
            fn(std_basic_string_view_char__std_char_traits_char__) -> usize,
        >::new(
            |s: std_basic_string_view_char__std_char_traits_char__| -> usize {
                {
                    let s: Value<std_basic_string_view_char__std_char_traits_char__> =
                        Rc::new(RefCell::new(s));
                    return {
                        std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                            s.as_pointer(),
                        ))
                    };
                }
            },
        )));
    object!(w, CxxVector<Vec<i8>>, |w| {
        temporary!(__tmp_92: Value<Box<[ Vec<i8> ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));
        CxxVector::construct(
            w.clone(),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                temporary!(
                    __tmp_92 = Rc::new(RefCell::new(Box::<[_]>::from([
                        {
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"one")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        },
                        {
                            let mut __bytes =
                                (Ptr::<i8>::from_string_literal(b"three")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        },
                        {
                            let mut __bytes =
                                (Ptr::<i8>::from_string_literal(b"four")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        },
                    ])))
                )
                .decay(),
                3,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        )
    });
    {
        temporary!(__tmp_93: Value<std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_callback_styles_cpp_71_16__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1 : Ptr< std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_callback_styles_cpp_71_16__ > = { temporary!(__tmp_94: Value<std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_callback_styles_cpp_71_16__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_93 = Rc::new(RefCell::new(  { temporary!(__tmp_94 = Rc::new(RefCell::new(  { std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Transform_ :: operator_call_1_class__lambda_at_callback_styles_cpp_71_16__ref ( LvalueRef::bind(field_ptr!(transform_81.with(|v| v.as_pointer()) , __base) ) , LvalueRef ::bind ( byLen .as_pointer() ) , ) }   ))); operator_bitor_74 ( LvalueRef ::bind ( w .as_pointer() ) , RvalueRef ::bind ( __tmp_94.as_pointer() ) , ) }   ))) } ;
        let __begin1 : Value<std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_callback_styles_cpp_71_16____Iterator_false_ > = Rc::new(RefCell::new(  { std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_callback_styles_cpp_71_16__::begin_5 ( LvalueRef::bind((__range1 ).clone()) , ) }   )) ;
        let __end1 : Value<std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_callback_styles_cpp_71_16____Iterator_false_ > = Rc::new(RefCell::new(  { std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char________lambda_at_callback_styles_cpp_71_16__::end_8 ( LvalueRef::bind((__range1 ).clone()) , ) }   )) ;
        'loop_: while !({
            operator_eq_75(
                LvalueRef::bind(__begin1.as_pointer()),
                LvalueRef::bind(__end1.as_pointer()),
            )
        }) {
            'for_body: {
                let mut n: usize = ({
                    std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_callback_styles_cpp_71_16____Iterator_false_ :: operator_deref ( LvalueRef::bind(__begin1 .as_pointer() ) , )
                }) as usize;
                printf!(b"%zu ", n);
            }
            std_ranges_transform_view_std_ranges_ref_view_std_vector_std_basic_string_char______lambda_at_callback_styles_cpp_71_16____Iterator_false_ :: operator_inc_8 ( LvalueRef::bind(__begin1 .as_pointer() ) , ) ;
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
    {
        temporary!(__tmp_95: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!( b"%s\n" ,  Indirection::indirection((temporary!(__tmp_95, std_ranges___max_element_fn :: operator_call_2_class_std_vector_class_std_basic_string_char____ref_class__lambda_at_callback_styles_cpp_71_16__struct_std_ranges_less ( LvalueRef::bind(max_element_24.with(|v| v.as_pointer()) ) , __tmp_95.as_pointer() , LvalueRef ::bind ( w .as_pointer() ) , <std_ranges_less >::default() , { (*byLen.borrow()) .copy_from()  } , ) )).bind_lvalue_const()).as_pointer() .decay()  )
    };
    0
}
pub fn heap_rise_86(
    first: ParameterObject<RandomAccessIterator<Person>>,
    mut hole: i64,
    mut top: i64,
    value: LvalueRef<Person>,
    comp: ByAge,
) {
    let first = first.as_pointer();
    let value = value.as_pointer();
    let comp: Value<ByAge> = Rc::new(RefCell::new(comp));
    'loop_: while hole > top {
        let mut parent: i64 = (hole - 1_i64) / 2_i64;
        if !({
            ByAge::operator_call(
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
        assign!(
            *{
                let __n: Value<isize> = Rc::new(RefCell::new(hole as isize));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            } = RvalueRef(*{
                let __n: Value<isize> = Rc::new(RefCell::new(parent as isize));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            })
        );
        hole = parent;
    }
    assign!(
        *{
            let __n: Value<isize> = Rc::new(RefCell::new(hole as isize));
            Subscripting::subscripting(
                ((first).clone()).bind_lvalue_const(),
                __n.as_pointer().bind_lvalue_const(),
            )
            .as_pointer()
        } = RvalueRef(value)
    );
}
pub fn push_heap_72(
    first: ParameterObject<RandomAccessIterator<Person>>,
    last: ParameterObject<RandomAccessIterator<Person>>,
    mut comp: ByAge,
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
        object!(
            value,
            Person::constructor_3(RvalueRef::bind({
                let __n: Value<isize> = Rc::new(RefCell::new(n - 1_isize));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            }))
        );
        {
            temporary!(__tmp_96: Value<RandomAccessIterator<Person> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_96,
                    Constructor::construct(
                        __tmp_96.as_pointer(),
                        (((first).clone()).bind_lvalue_const(),)
                    )
                );
                heap_rise_86(
                    ParameterObject::bind(__tmp_96.as_pointer()),
                    (n - 1_isize) as i64,
                    (n - n) as i64,
                    LvalueRef::bind(value.as_pointer()),
                    comp,
                )
            }
        };
    }
}
pub fn sort_21(
    first: ParameterObject<
        RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__>,
    >,
    last: ParameterObject<RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__>>,
    comp: FnPtr<Generic>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let comp: Value<FnPtr<Generic>> = Rc::new(RefCell::new(comp));
    {
        temporary!(__tmp_97: Value<RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_98: Value<RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_97,
                Constructor::construct(
                    __tmp_97.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_98,
                Constructor::construct(
                    __tmp_98.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            stable_sort_generic_87(
                ParameterObject::bind(__tmp_97.as_pointer()),
                ParameterObject::bind(__tmp_98.as_pointer()),
                { (*comp.borrow()).copy_from() },
            )
        }
    };
}
pub fn sort_22(
    first: ParameterObject<
        RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__>,
    >,
    last: ParameterObject<RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__>>,
    comp: FnPtr<Generic>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let comp: Value<FnPtr<Generic>> = Rc::new(RefCell::new(comp));
    {
        temporary!(__tmp_99: Value<RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_100: Value<RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_99,
                Constructor::construct(
                    __tmp_99.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_100,
                Constructor::construct(
                    __tmp_100.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            stable_sort_generic_88(
                ParameterObject::bind(__tmp_99.as_pointer()),
                ParameterObject::bind(__tmp_100.as_pointer()),
                { (*comp.borrow()).copy_from() },
            )
        }
    };
}
pub fn sort_82(
    first: ParameterObject<
        RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__>,
    >,
    last: ParameterObject<RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__>>,
    comp: FnPtr<Generic>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let comp: Value<FnPtr<Generic>> = Rc::new(RefCell::new(comp));
    {
        temporary!(__tmp_101: Value<RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_102: Value<RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_101,
                Constructor::construct(
                    __tmp_101.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_102,
                Constructor::construct(
                    __tmp_102.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            stable_sort_generic_89(
                ParameterObject::bind(__tmp_101.as_pointer()),
                ParameterObject::bind(__tmp_102.as_pointer()),
                { (*comp.borrow()).copy_from() },
            )
        }
    };
}
pub fn sort_83(
    mut first: std___cpp2rust_deque_iterator_const_char_ptr__false_,
    mut last: std___cpp2rust_deque_iterator_const_char_ptr__false_,
    comp: FnPtr<
        fn(
            std_basic_string_view_char__std_char_traits_char__,
            std_basic_string_view_char__std_char_traits_char__,
        ) -> bool,
    >,
) {
    let comp: Value<
        FnPtr<
            fn(
                std_basic_string_view_char__std_char_traits_char__,
                std_basic_string_view_char__std_char_traits_char__,
            ) -> bool,
        >,
    > = Rc::new(RefCell::new(comp));
    {
        stable_sort_generic_90((first).clone(), (last).clone(), {
            (*comp.borrow()).copy_from()
        })
    };
}
pub fn stable_sort_generic_87(
    first: ParameterObject<
        RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__>,
    >,
    last: ParameterObject<RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__>>,
    comp: FnPtr<Generic>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let comp: Value<FnPtr<Generic>> = Rc::new(RefCell::new(comp));
    {
        temporary!(__tmp_103: Value<RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_104: Value<RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        stable_sort((temporary!(__tmp_103, Constructor::construct( __tmp_103.as_pointer() , (((first ).clone()).bind_lvalue_const(),)) )).bind_parameter_object(), (temporary!(__tmp_104, Constructor::construct( __tmp_104.as_pointer() , (((last ).clone()).bind_lvalue_const(),)) )).bind_parameter_object(), ((Rc::new(RefCell::new(lambda! ( { let comp : Ptr< FnPtr<Generic> > = comp .as_pointer() ;
} , | a: LvalueRef<Const<std_unique_ptr_Person__std_default_delete_Person__ >>, b: LvalueRef<Const<std_unique_ptr_Person__std_default_delete_Person__ >>, | -> bool { let a = a.const_cast(); let b = b.const_cast(); return   { (*comp.upgrade().deref()) .spec::<fn(LvalueRef<Const<std_unique_ptr_Person__std_default_delete_Person__ >>,LvalueRef<Const<std_unique_ptr_Person__std_default_delete_Person__ >>,) -> bool >(3) .call ( LvalueRef ::bind ( (a ).clone() ) , LvalueRef ::bind ( (b ).clone() ) , ) }   ;
} ) ))).as_pointer()).bind_parameter_object())
    };
}
pub fn stable_sort_generic_88(
    first: ParameterObject<
        RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__>,
    >,
    last: ParameterObject<RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__>>,
    comp: FnPtr<Generic>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let comp: Value<FnPtr<Generic>> = Rc::new(RefCell::new(comp));
    {
        temporary!(__tmp_105: Value<RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_106: Value<RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        stable_sort((temporary!(__tmp_105, Constructor::construct( __tmp_105.as_pointer() , (((first ).clone()).bind_lvalue_const(),)) )).bind_parameter_object(), (temporary!(__tmp_106, Constructor::construct( __tmp_106.as_pointer() , (((last ).clone()).bind_lvalue_const(),)) )).bind_parameter_object(), ((Rc::new(RefCell::new(lambda! ( { let comp : Ptr< FnPtr<Generic> > = comp .as_pointer() ;
} , | a: LvalueRef<Const<std_unique_ptr_Person__std_default_delete_Person__ >>, b: LvalueRef<Const<std_unique_ptr_Person__std_default_delete_Person__ >>, | -> bool { let a = a.const_cast(); let b = b.const_cast(); return   { (*comp.upgrade().deref()) .spec::<fn(LvalueRef<Const<std_unique_ptr_Person__std_default_delete_Person__ >>,LvalueRef<Const<std_unique_ptr_Person__std_default_delete_Person__ >>,) -> bool >(3) .call ( LvalueRef ::bind ( (a ).clone() ) , LvalueRef ::bind ( (b ).clone() ) , ) }   ;
} ) ))).as_pointer()).bind_parameter_object())
    };
}
pub fn stable_sort_generic_89(
    first: ParameterObject<
        RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__>,
    >,
    last: ParameterObject<RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__>>,
    comp: FnPtr<Generic>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let comp: Value<FnPtr<Generic>> = Rc::new(RefCell::new(comp));
    {
        temporary!(__tmp_107: Value<RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_108: Value<RandomAccessIterator<std_unique_ptr_Person__std_default_delete_Person__> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        stable_sort((temporary!(__tmp_107, Constructor::construct( __tmp_107.as_pointer() , (((first ).clone()).bind_lvalue_const(),)) )).bind_parameter_object(), (temporary!(__tmp_108, Constructor::construct( __tmp_108.as_pointer() , (((last ).clone()).bind_lvalue_const(),)) )).bind_parameter_object(), ((Rc::new(RefCell::new(lambda! ( { let comp : Ptr< FnPtr<Generic> > = comp .as_pointer() ;
} , | a: LvalueRef<Const<std_unique_ptr_Person__std_default_delete_Person__ >>, b: LvalueRef<Const<std_unique_ptr_Person__std_default_delete_Person__ >>, | -> bool { let a = a.const_cast(); let b = b.const_cast(); return   { (*comp.upgrade().deref()) .spec::<fn(LvalueRef<Const<std_unique_ptr_Person__std_default_delete_Person__ >>,LvalueRef<Const<std_unique_ptr_Person__std_default_delete_Person__ >>,) -> bool >(0) .call ( LvalueRef ::bind ( (a ).clone() ) , LvalueRef ::bind ( (b ).clone() ) , ) }   ;
} ) ))).as_pointer()).bind_parameter_object())
    };
}
pub fn stable_sort_generic_90(
    mut first: std___cpp2rust_deque_iterator_const_char_ptr__false_,
    mut last: std___cpp2rust_deque_iterator_const_char_ptr__false_,
    comp: FnPtr<
        fn(
            std_basic_string_view_char__std_char_traits_char__,
            std_basic_string_view_char__std_char_traits_char__,
        ) -> bool,
    >,
) {
    let comp: Value<
        FnPtr<
            fn(
                std_basic_string_view_char__std_char_traits_char__,
                std_basic_string_view_char__std_char_traits_char__,
            ) -> bool,
        >,
    > = Rc::new(RefCell::new(comp));
    stable_sort(
        ((Rc::new(RefCell::new((first).clone()))).as_pointer()).bind_parameter_object(),
        ((Rc::new(RefCell::new((last).clone()))).as_pointer()).bind_parameter_object(),
        ((Rc::new(RefCell::new(lambda!(
            {
                let comp: Ptr<
                    FnPtr<
                        fn(
                            std_basic_string_view_char__std_char_traits_char__,
                            std_basic_string_view_char__std_char_traits_char__,
                        ) -> bool,
                    >,
                > = comp.as_pointer();
            },
            |a: LvalueRef<Const<Ptr<i8>>>, b: LvalueRef<Const<Ptr<i8>>>| -> bool {
                let a = a.const_cast();
                let b = b.const_cast();
                return {
                    (*comp.upgrade().deref()).call(
                        {
                            let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            std_basic_string_view_char__std_char_traits_char__::constructor_4(
                                __v.as_pointer(),
                                a.read(),
                            );
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        },
                        {
                            let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            std_basic_string_view_char__std_char_traits_char__::constructor_4(
                                __v.as_pointer(),
                                b.read(),
                            );
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        },
                    )
                };
            }
        ))))
        .as_pointer())
        .bind_parameter_object(),
    );
}
pub fn type_info_of_52(mut name: Ptr<i8>) -> LvalueRef<Const<std_type_info>> {
    if (name).is_null() {
        std::process::abort();
    }
    {
        let mut node: Ptr<Node_91> = (*first_92.with(Value::clone).borrow()).clone();
        'loop_: while !((node).is_null()) {
            'for_body: {
                if {
                    let mut __it1 =
                        ({ std_type_info::name(LvalueRef::bind(field_ptr!(node, info))) })
                            .to_c_string_iterator();
                    let mut __it2 = (name).to_c_string_iterator();
                    loop {
                        let __c1 = __it1.next();
                        let __c2 = __it2.next();
                        if __c1 != __c2 {
                            break (__c1.unwrap_or(0) as u8 as i32)
                                - (__c2.unwrap_or(0) as u8 as i32);
                        }
                        if __c1.is_none() {
                            break 0;
                        }
                    }
                } == 0
                {
                    return LvalueRef::bind(field_ptr!(node, info));
                }
            }
            node = field!(node, next).cloned();
        }
    }
    let __rhs = {
        let __p = Ptr::alloc(<Node_91 as ZeroInitialization>::zero_init());
        {
            std_type_info::constructor_1(field_ptr!(__p.clone(), info), (name).clone());
            (field_ptr!(__p.clone(), next)).write((*first_92.with(Value::clone).borrow()).clone());
        };
        __p
    };
    first_92.with(|rc| *rc.borrow_mut() = __rhs);
    return LvalueRef::bind(field_ptr!(*first_92.with(Value::clone).borrow(), info));
}
pub fn __normal_iterator_operator_Spaceship_77(
    a: LvalueRef<Const<RandomAccessIterator<Vec<i8>>>>,
    b: LvalueRef<Const<RandomAccessIterator<Vec<i8>>>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
        &({
            let __r: Value<isize> = Rc::new(RefCell::new(0));
            Subtraction::subtraction(
                __r.as_pointer(),
                ((a).clone()).bind_lvalue_const(),
                ((b).clone()).bind_lvalue_const(),
            );
            __r.as_pointer().read()
        }),
        &(0_isize),
    ));
}
pub fn allocator_operator_EqualEqual_93(
    _a0: LvalueRef<Const<CxxAllocator<Person>>>,
    _a1: LvalueRef<Const<CxxAllocator<Person>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
pub fn pair_construct_84(
    __return: Ptr<(Value<Vec<i8>>, Value<std_function_int__int__>)>,
    first: Ptr<i8>,
    second: RvalueRef<FnPtr<fn(i64) -> i64>>,
) {
    let second = second.as_pointer();
    {
        ((__return.clone()).with(|__p| __p.0.as_pointer())).write({
            let mut __bytes = (first).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
        std_function_int__int__::constructor_5_1(
            (__return.clone()).with(|__p| __p.1.as_pointer()),
            RvalueRef::bind((second).clone()),
        );
    };
    return;
}
pub fn pair_construct_85(
    __return: Ptr<(Value<Vec<i8>>, Value<std_function_int__int__>)>,
    first: Ptr<i8>,
    second: RvalueRef<std_negate_int_>,
) {
    let second = second.as_pointer();
    {
        ((__return.clone()).with(|__p| __p.0.as_pointer())).write({
            let mut __bytes = (first).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
        std_function_int__int__::constructor_5_2(
            (__return.clone()).with(|__p| __p.1.as_pointer()),
            RvalueRef::bind((second).clone()),
        );
    };
    return;
}
pub fn basic_string_convert_14(
    self_: LvalueRef<Const<Vec<i8>>>,
) -> std_basic_string_view_char__std_char_traits_char__ {
    let self_ = self_.const_cast();
    return {
        let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_basic_string_view_char__std_char_traits_char__::constructor_3(
            __v.as_pointer(),
            self_.decay(),
            { (*self_.upgrade().deref()).len() - 1 },
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn char_traits_eq_70(a: LvalueRef<Const<i8>>, b: LvalueRef<Const<i8>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { (a.read()) as i32 } == { (b.read()) as i32 };
}
pub fn char_traits_lt_69(a: LvalueRef<Const<i8>>, b: LvalueRef<Const<i8>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return { ((a.read()) as u8) as i32 } < { ((b.read()) as u8) as i32 };
    }
    panic!("ub: non-void function does not return a value")
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct Node_91 {
    #[offset(0)]
    #[byte_size(8)]
    pub info: std_type_info,
    #[offset(8)]
    #[byte_size(8)]
    pub next: Ptr<Node_91>,
}
thread_local!(
    static first_92: Value<Ptr<Node_91>> = Rc::new(RefCell::new(Ptr::<Node_91>::null()));
);
impl Swappable for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = t.as_pointer(); let u = u.as_pointer(); swap(((t ).clone()).bind_lvalue(), ((u ).clone()).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { type IndirectionResult = LvalueRef<(Value<Vec<i8>>, Value<i32>) >; fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(Value<Vec<i8>>, Value<i32>) > { let a = a.const_cast(); LvalueRef ::bind ( (  { Self :: operator_deref ( LvalueRef::bind((a ).clone()) , ) }   ).as_pointer() ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { type PrefixIncrementResult = LvalueRef<Self >; fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = a.as_pointer(); LvalueRef ::bind ( (  { Self :: operator_inc_6 ( LvalueRef::bind((a ).clone()) , ) }   ).as_pointer() ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { type PostfixIncrementResult = Self ; fn postfix_increment ( __return: Ptr< Self > , a: LvalueRef<Self >, ) { let a = a.as_pointer(); __return .write (   { Self :: operator_post_inc_7 ( LvalueRef::bind((a ).clone()) , 0 , ) }   ) ;
} }
impl Swappable for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_ { fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = t.as_pointer(); let u = u.as_pointer(); swap(((t ).clone()).bind_lvalue(), ((u ).clone()).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_ { type IndirectionResult = LvalueRef<(Value<Vec<i8>>, Value<std_function_int__int__>) >; fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<(Value<Vec<i8>>, Value<std_function_int__int__>) > { let a = a.const_cast(); LvalueRef ::bind ( (  { Self :: operator_deref ( LvalueRef::bind((a ).clone()) , ) }   ).as_pointer() ) } }
impl PrefixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_ { type PrefixIncrementResult = LvalueRef<Self >; fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = a.as_pointer(); LvalueRef ::bind ( (  { Self :: operator_inc_6 ( LvalueRef::bind((a ).clone()) , ) }   ).as_pointer() ) } }
impl PostfixIncrement<LvalueRef<Self >> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_ { type PostfixIncrementResult = Self ; fn postfix_increment ( __return: Ptr< Self > , a: LvalueRef<Self >, ) { let a = a.as_pointer(); __return .write (   { Self :: operator_post_inc_7 ( LvalueRef::bind((a ).clone()) , 0 , ) }   ) ;
} }
impl Constructor<(RvalueRef<Self>,)> for Hash {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_equal_to_void_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std_function_int__int__ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        std_function_int__int__::constructor_3(__return.clone(), LvalueRef::bind((args).clone()));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_function_int__int__ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        std_function_int__int__::constructor_4(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
impl AdditionAssignment<isize, LvalueRef<Self>, LvalueRef<Const<isize>>>
    for std___cpp2rust_deque_iterator_const_char_ptr__false_
{
    type AdditionAssignmentResult = LvalueRef<Self>;
    fn addition_assignment(a: LvalueRef<Self>, b: LvalueRef<Const<isize>>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        let b = b.const_cast();
        LvalueRef::bind(
            ({ Self::operator_add_assign(LvalueRef::bind((a).clone()), (b.read()) as isize) })
                .as_pointer(),
        )
    }
}
impl SubtractionAssignment<isize, LvalueRef<Self>, LvalueRef<Const<isize>>>
    for std___cpp2rust_deque_iterator_const_char_ptr__false_
{
    type SubtractionAssignmentResult = LvalueRef<Self>;
    fn subtraction_assignment(a: LvalueRef<Self>, b: LvalueRef<Const<isize>>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        let b = b.const_cast();
        LvalueRef::bind(
            ({ Self::operator_sub_assign(LvalueRef::bind((a).clone()), (b.read()) as isize) })
                .as_pointer(),
        )
    }
}
impl Addition<isize, LvalueRef<Const<Self>>, LvalueRef<Const<isize>>>
    for std___cpp2rust_deque_iterator_const_char_ptr__false_
{
    type AdditionResult = Self;
    fn addition(__return: Ptr<Self>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<isize>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return.write({ Self::operator_add(LvalueRef::bind((a).clone()), (b.read()) as isize) });
    }
}
impl Subtraction<isize, LvalueRef<Const<Self>>, LvalueRef<Const<isize>>>
    for std___cpp2rust_deque_iterator_const_char_ptr__false_
{
    type SubtractionResult = Self;
    fn subtraction(__return: Ptr<Self>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<isize>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return.write({ Self::operator_sub(LvalueRef::bind((a).clone()), (b.read()) as isize) });
    }
}
impl Subtraction<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std___cpp2rust_deque_iterator_const_char_ptr__false_
{
    type SubtractionResult = isize;
    fn subtraction(__return: Ptr<isize>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return
            .write({ operator_sub_49(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) });
    }
}
impl Subscripting<isize, LvalueRef<Const<Self>>, LvalueRef<Const<isize>>>
    for std___cpp2rust_deque_iterator_const_char_ptr__false_
{
    type SubscriptingResult = LvalueRef<Ptr<i8>>;
    fn subscripting(a: LvalueRef<Const<Self>>, b: LvalueRef<Const<isize>>) -> LvalueRef<Ptr<i8>> {
        let a = a.const_cast();
        let b = b.const_cast();
        LvalueRef::bind(
            ({ Self::operator_index(LvalueRef::bind((a).clone()), (b.read()) as isize) })
                .as_pointer(),
        )
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( args.read() ) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( args.read() ) ;
} }
impl Constructor<(RvalueRef<Self>,)> for Person {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        Person::constructor_3(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Person {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write({ (*args.upgrade().deref()).clone() });
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_unique_ptr_Person__std_default_delete_Person__ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        std_unique_ptr_Person__std_default_delete_Person__::constructor_6(
            __return.clone(),
            RvalueRef::bind((args).clone()),
        );
    }
}
impl PrefixDecrement<LvalueRef<Self>> for std___cpp2rust_deque_iterator_const_char_ptr__false_ {
    type PrefixDecrementResult = LvalueRef<Self>;
    fn prefix_decrement(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_dec_9(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixDecrement<LvalueRef<Self>> for std___cpp2rust_deque_iterator_const_char_ptr__false_ {
    type PostfixDecrementResult = Self;
    fn postfix_decrement(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write({ Self::operator_post_dec_10(LvalueRef::bind((a).clone()), 0) });
    }
}
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_hash_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____int___false_ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_tree_iterator_std_pair_const_std_basic_string_char__std_char_traits_char___std_allocator_char____std_function_int__int_____false_ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std___cpp2rust_deque_iterator_const_char_ptr__false_
{
    type Result = bool;
    fn less(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return.write(libcc2rs::is_lt({
            operator_cmp_51(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
        }));
    }
}
impl GreaterThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std___cpp2rust_deque_iterator_const_char_ptr__false_
{
    type GreaterResult = bool;
    fn greater(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return.write(libcc2rs::is_gt({
            operator_cmp_51(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
        }));
    }
}
impl LessEqualComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std___cpp2rust_deque_iterator_const_char_ptr__false_
{
    type LessEqualResult = bool;
    fn less_equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return.write(libcc2rs::is_lteq({
            operator_cmp_51(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
        }));
    }
}
impl GreaterEqualComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std___cpp2rust_deque_iterator_const_char_ptr__false_
{
    type GreaterEqualResult = bool;
    fn greater_equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return.write(libcc2rs::is_gteq({
            operator_cmp_51(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
        }));
    }
}
impl Constructor<()> for std___cpp2rust_deque_iterator_const_char_ptr__false_ {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Cpp17EqualityComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std___cpp2rust_deque_iterator_const_char_ptr__false_
{
    type EqualResult = bool;
    fn equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return
            .write({ operator_eq_50(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) });
    }
}
impl NotEqualComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std___cpp2rust_deque_iterator_const_char_ptr__false_
{
    type NotEqualResult = bool;
    fn not_equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return.write(
            !({ operator_eq_50(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        );
    }
}
impl Swappable for std___cpp2rust_deque_iterator_const_char_ptr__false_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std___cpp2rust_deque_iterator_const_char_ptr__false_ {
    type IndirectionResult = LvalueRef<Ptr<i8>>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Ptr<i8>> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_deque_iterator_const_char_ptr__false_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_7(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_deque_iterator_const_char_ptr__false_ {
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write({ Self::operator_post_inc_8(LvalueRef::bind((a).clone()), 0) });
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_deque_iterator_const_char_ptr__false_
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_deque_iterator_const_char_ptr__false_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl CopyAssignable for std_deque_const_char_ptr__std_allocator_const_char_ptr__ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_deque_const_char_ptr__std_allocator_const_char_ptr__::copy_assign is never defined"
        )
    }
}
impl MoveAssignable for std_deque_const_char_ptr__std_allocator_const_char_ptr__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_deque_const_char_ptr__std_allocator_const_char_ptr__::move_assign is never defined"
        )
    }
}
impl CopyAssignable for std_function_int__int__ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_function_int__int__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_function_int__int__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_function_int__int__::move_assign is never defined")
    }
}
impl CopyAssignable for std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::copy_assign is never defined") } }
impl MoveAssignable for std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____ { fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_list_std_basic_string_char__std_char_traits_char___std_allocator_char____std_allocator_std_basic_string_char__std_char_traits_char___std_allocator_char____::move_assign is never defined") } }
pub fn __cpp2rust_init_globals() {
    let _ = begin_1.with(|_| ());
    let _ = end_2.with(|_| ());
    let _ = size_3.with(|_| ());
    let _ = empty_4.with(|_| ());
    let _ = data_5.with(|_| ());
    let _ = advance_6.with(|_| ());
    let _ = next_7.with(|_| ());
    let _ = prev_8.with(|_| ());
    let _ = sort_23.with(|_| ());
    let _ = max_element_24.with(|_| ());
    let _ = _S_arity_79.with(|_| ());
    let _ = _S_has_simple_extra_args_80.with(|_| ());
    let _ = transform_81.with(|_| ());
}
