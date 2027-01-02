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
pub fn __invoke_0(f: LvalueRef<FnPtr<fn(i32) -> P>>, args: LvalueRef<i32>) -> P {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        return { ({ (*f.upgrade().deref()).clone() }).call(args.read()) };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_1(__return: Ptr<CxxVector<P>>, f: LvalueRef<FnPtr<Generic>>) {
    let f = f.as_pointer();
    {
        {
            ({ (*f.upgrade().deref()).clone() })
                .spec::<fn(Ptr<CxxVector<P>>)>(0)
                .call(__return.clone())
        };
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __invoke_2(f: LvalueRef<Const<FnPtr<fn(i32) -> P>>>, args: LvalueRef<i32>) -> P {
    let f = f.const_cast();
    let args = args.as_pointer();
    {
        return { ({ (*f.upgrade().deref()).clone() }).call(args.read()) };
    }
    panic!("ub: non-void function does not return a value")
}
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
pub struct std___cpp2rust_indices__ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_tuple__ {}
impl std_tuple__ {
    pub fn swap_4(this: LvalueRef<Self>, _a0: LvalueRef<std_tuple__>) {
        let this = this.as_pointer();
        let _a0 = _a0.as_pointer();
    }
    pub fn swap_5(this: LvalueRef<Const<Self>>, _a0: LvalueRef<Const<std_tuple__>>) {
        let this = this.const_cast();
        let _a0 = _a0.const_cast();
    }
}
pub fn __cpp2rust_apply_3(
    __return: Ptr<CxxVector<P>>,
    f: LvalueRef<FnPtr<Generic>>,
    t: RvalueRef<std_tuple__>,
    mut _a2: std___cpp2rust_indices__,
) {
    let f = f.as_pointer();
    let t = t.as_pointer();
    {
        __invoke_1(__return.clone(), LvalueRef::bind((f).clone()))
    };
    return;
}
pub fn apply_4(
    __return: Ptr<CxxVector<P>>,
    f: LvalueRef<FnPtr<Generic>>,
    t: RvalueRef<std_tuple__>,
) {
    let f = f.as_pointer();
    let t = t.as_pointer();
    {
        __cpp2rust_apply_3(
            __return.clone(),
            LvalueRef::bind((f).clone()),
            RvalueRef::bind((t).clone()),
            <std___cpp2rust_indices__>::default(),
        )
    };
    return;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___access__Begin {}
impl std_ranges___access__Begin {
    fn _S_noexcept_1_class_std_vector_int__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_ref_view_class_std_vector_int____ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_vector_struct_P__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class_std_ranges_ref_view_class_std_vector_int____ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_transform_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_to_of_temporaries_cpp_17_38___ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_basic_string_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_vector_int__ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i32>>,
        t_: LvalueRef<CxxVector<i32>>,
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
    pub fn operator_call_2_class_std_ranges_ref_view_class_std_vector_int____ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i32>>,
        t_: LvalueRef<std_ranges_ref_view_std_vector_int__std_allocator_int___>,
    ) {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                {
                    std_ranges_ref_view_std_vector_int__std_allocator_int___::begin(
                        LvalueRef::bind((t_).clone()),
                        __return.clone(),
                    )
                };
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_vector_struct_P__ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<P>>,
        t_: LvalueRef<CxxVector<P>>,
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
    pub fn operator_call_2_const_class_std_ranges_ref_view_class_std_vector_int____ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i32>>,
        t_: LvalueRef<Const<std_ranges_ref_view_std_vector_int__std_allocator_int___>>,
    ) {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                {
                    std_ranges_ref_view_std_vector_int__std_allocator_int___::begin(
                        LvalueRef::bind((t_).clone()),
                        __return.clone(),
                    )
                };
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub fn operator_call_2_class_std_ranges_transform_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_to_of_temporaries_cpp_17_38___ref ( this: LvalueRef<Const<Self>> , t_: LvalueRef<std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_to_of_temporaries_cpp_17_38__ >, ) -> std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_{
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return {
                    std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_to_of_temporaries_cpp_17_38__::begin_5 ( LvalueRef::bind((t_ ).clone()) , )
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i8>>,
        t_: LvalueRef<Vec<i8>>,
    ) {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                __return.write(RandomAccessIterator::Vec(t_.decay()));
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
    fn _S_noexcept_1_class_std_vector_int__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_ref_view_class_std_vector_int____ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_vector_struct_P__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_const_class_std_ranges_ref_view_class_std_vector_int____ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_ranges_transform_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_to_of_temporaries_cpp_17_38___ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    fn _S_noexcept_1_class_std_basic_string_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_vector_int__ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i32>>,
        t_: LvalueRef<CxxVector<i32>>,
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
    pub fn operator_call_2_class_std_ranges_ref_view_class_std_vector_int____ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i32>>,
        t_: LvalueRef<std_ranges_ref_view_std_vector_int__std_allocator_int___>,
    ) {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                {
                    std_ranges_ref_view_std_vector_int__std_allocator_int___::end(
                        LvalueRef::bind((t_).clone()),
                        __return.clone(),
                    )
                };
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_vector_struct_P__ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<P>>,
        t_: LvalueRef<CxxVector<P>>,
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
    pub fn operator_call_2_const_class_std_ranges_ref_view_class_std_vector_int____ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i32>>,
        t_: LvalueRef<Const<std_ranges_ref_view_std_vector_int__std_allocator_int___>>,
    ) {
        let this = this.const_cast();
        let t_ = t_.const_cast();
        {
            {
                {
                    std_ranges_ref_view_std_vector_int__std_allocator_int___::end(
                        LvalueRef::bind((t_).clone()),
                        __return.clone(),
                    )
                };
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub fn operator_call_2_class_std_ranges_transform_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_to_of_temporaries_cpp_17_38___ref ( this: LvalueRef<Const<Self>> , t_: LvalueRef<std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_to_of_temporaries_cpp_17_38__ >, ) -> std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_{
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return {
                    std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_to_of_temporaries_cpp_17_38__::end_8 ( LvalueRef::bind((t_ ).clone()) , )
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<RandomAccessIterator<i8>>,
        t_: LvalueRef<Vec<i8>>,
    ) {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                __return.write(RandomAccessIterator::Vec((t_.decay()).to_last()));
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
impl std_ranges___access__Size {
    fn _S_noexcept_1_class_std_basic_string_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Vec<i8>>,
    ) -> usize {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            {
                return (*t_.upgrade().deref()).len() - 1;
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
pub struct std_ranges___access__Empty {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___access__Data {}
impl std_ranges___access__Data {
    fn _S_noexcept_1_class_std_basic_string_char__ref() -> bool {
        {
            return true;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_2_class_std_basic_string_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Vec<i8>>,
    ) -> Ptr<i8> {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        {
            return t_.decay();
        }
        panic!("ub: non-void function does not return a value")
    }
}
thread_local!(
    pub static begin_5: Value<std_ranges___access__Begin> =
        Rc::new(RefCell::new(<std_ranges___access__Begin>::default()));
);
thread_local!(
    pub static end_6: Value<std_ranges___access__End> =
        Rc::new(RefCell::new(<std_ranges___access__End>::default()));
);
thread_local!(
    pub static size_7: Value<std_ranges___access__Size> =
        Rc::new(RefCell::new(<std_ranges___access__Size>::default()));
);
thread_local!(
    pub static empty_8: Value<std_ranges___access__Empty> =
        Rc::new(RefCell::new(<std_ranges___access__Empty>::default()));
);
thread_local!(
    pub static data_9: Value<std_ranges___access__Data> =
        Rc::new(RefCell::new(<std_ranges___access__Data>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_ref_view_std_vector_int__std_allocator_int____ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_view_interface_std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_to_of_temporaries_cpp_17_38___
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___access__CBegin {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___access__CEnd {}
thread_local!(
    pub static cbegin_10: Value<std_ranges___access__CBegin> =
        Rc::new(RefCell::new(<std_ranges___access__CBegin>::default()));
);
thread_local!(
    pub static cend_11: Value<std_ranges___access__CEnd> =
        Rc::new(RefCell::new(<std_ranges___access__CEnd>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___advance_fn {}
thread_local!(
    pub static advance_12: Value<std_ranges___advance_fn> =
        Rc::new(RefCell::new(<std_ranges___advance_fn>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___prev_fn {}
thread_local!(
    pub static prev_13: Value<std_ranges___prev_fn> =
        Rc::new(RefCell::new(<std_ranges___prev_fn>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_ranges___detail___box__lambda_at_ranges_to_of_temporaries_cpp_17_38__ {
    #[offset(0)]
    #[byte_size(1)]
    _M_value: FnPtr<fn(i32) -> P>,
}
impl std_ranges___detail___box__lambda_at_ranges_to_of_temporaries_cpp_17_38__ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, _M_value).write(FnPtr::<fn(i32) -> P>::new(|mut x: i32| -> P {
            {
                return P { a: x };
            }
        }));
    }
    pub fn constructor_3(this: Ptr<Self>, t_: RvalueRef<FnPtr<fn(i32) -> P>>) {
        let t_ = t_.as_pointer();
        field!(this, _M_value).write((*t_.upgrade().deref()).move_from());
    }
    pub fn operator_deref_12(this: LvalueRef<Self>) -> LvalueRef<FnPtr<fn(i32) -> P>> {
        let this = this.as_pointer();
        return LvalueRef::bind(overlapped_field_ptr!(this, _M_value));
    }
    pub fn operator_deref_13(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<FnPtr<fn(i32) -> P>>> {
        let this = this.const_cast();
        return LvalueRef::bind(overlapped_field_ptr!(this, _M_value));
    }
}
impl std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_to_of_temporaries_cpp_17_38__ { pub  fn constructor_1_1(this: Ptr<Self>, mut _a0: i32 , arg_: RvalueRef<FnPtr<fn(i32 ,) -> P > >, ) { let arg_ = arg_.as_pointer(); field!(this, __base).write(<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_to_of_temporaries_cpp_17_38___ >::default() ); field!(this, _M_arg).write((*arg_.upgrade().deref()) .move_from() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_to_of_temporaries_cpp_17_38__ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_to_of_temporaries_cpp_17_38___ , #[offset(0)] #[byte_size(1)] pub _M_arg : FnPtr<fn(i32 ,) -> P > , }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_to_of_temporaries_cpp_17_38__ { pub fn operator_call_2_class_std_vector_int__ref ( this: LvalueRef<Const<Self>> , r_: LvalueRef<CxxVector<i32> >, ) -> std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_to_of_temporaries_cpp_17_38__ { let this = this.const_cast(); let r_ = r_.as_pointer(); return { temporary!(__tmp_0: Value<std_ranges_views__Transform > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { std_ranges_views__Transform :: operator_call_1_class_std_vector_int__ref_const_class__lambda_at_ranges_to_of_temporaries_cpp_17_38__ref ( LvalueRef::bind(temporary!(__tmp_0 = Rc::new(RefCell::new(<std_ranges_views__Transform >::default() )))) , LvalueRef ::bind ( (r_ ).clone() ) , LvalueRef ::bind ( field_ptr!(this , _M_arg) ) , ) }   } ;
} }
impl std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_P__std_allocator_P____ {
    pub fn constructor_1_1(this: Ptr<Self>, mut _a0: i32) {
        field!(this, __base).write(<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_P__std_allocator_P_____ >::default() );
        field!(this, _M_args).write(<std_tuple__>::default());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_P__std_allocator_P____ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_P__std_allocator_P_____ , #[offset(0)] #[byte_size(1)] pub _M_args : std_tuple__ , }
impl std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_P__std_allocator_P____ {
    pub fn operator_call_2_struct_std_ranges_views___adaptor__Partial_struct_std_ranges___detail__To_class_std_vector_struct_P______class_std_ranges_transform_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_to_of_temporaries_cpp_17_38__(
        __return: Ptr<CxxVector<P>>,
        self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_P__std_allocator_P____ >,
        r_: RvalueRef<std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_to_of_temporaries_cpp_17_38__ >,
    ) {
        let self__ = self__.as_pointer();
        let r_ = r_.as_pointer();
        let forwarder_: Value<FnPtr<Generic>> = Rc::new(RefCell::new(lambda!(
            Generic,
            {
                let r_ : Ptr< std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_to_of_temporaries_cpp_17_38__ > = (r_ ).clone() ;
            },
            |__return: Ptr<CxxVector<P>>| {
                {
                    temporary!(__tmp_1: Value<std_ranges___detail__To_std_vector_P__std_allocator_P___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    std_ranges___detail__To_std_vector_P__std_allocator_P___ :: operator_call_1_class_std_ranges_transform_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_to_of_temporaries_cpp_17_38__ ( LvalueRef::bind(temporary!(__tmp_1 = Rc::new(RefCell::new(<std_ranges___detail__To_std_vector_P__std_allocator_P___ >::default() )))) , __return.clone() , RvalueRef ::bind ( (r_ ).clone() ) , )
                };
                return;
            }
        )));
        {
            apply_4(
                __return.clone(),
                LvalueRef::bind(forwarder_.as_pointer()),
                RvalueRef::bind(field_ptr!(self__, _M_args)),
            )
        };
        return;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_to_of_temporaries_cpp_17_38___
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_P__std_allocator_P_____
{}pub fn operator_bitor_15 ( r_: LvalueRef<CxxVector<i32> >, self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_to_of_temporaries_cpp_17_38__ >, ) -> std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_to_of_temporaries_cpp_17_38__{
    let r_ = r_.as_pointer();
    let self__ = self__.as_pointer();
    return {
        std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_to_of_temporaries_cpp_17_38__ :: operator_call_2_class_std_vector_int__ref ( LvalueRef::bind((self__ ).clone()) , LvalueRef ::bind ( (r_ ).clone() ) , )
    };
}
pub fn operator_bitor_16(
    __return: Ptr<CxxVector<P>>,
    r_: RvalueRef<std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_to_of_temporaries_cpp_17_38__ >,
    self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_P__std_allocator_P____ >,
) {
    let r_ = r_.as_pointer();
    let self__ = self__.as_pointer();
    std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_P__std_allocator_P____ :: operator_call_2_struct_std_ranges_views___adaptor__Partial_struct_std_ranges___detail__To_class_std_vector_struct_P______class_std_ranges_transform_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_to_of_temporaries_cpp_17_38__ ( __return.clone() , RvalueRef ::bind ( (self__ ).clone() ) , RvalueRef ::bind ( (r_ ).clone() ) , ) ;
    return;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Transform_ {}
impl std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Transform_ {
    pub fn operator_call_1_class__lambda_at_ranges_to_of_temporaries_cpp_17_38_ ( this: LvalueRef<Const<Self>> , args_: RvalueRef<FnPtr<fn(i32 ,) -> P > >, ) -> std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_to_of_temporaries_cpp_17_38__{
        let this = this.const_cast();
        let args_ = args_.as_pointer();
        return {
            let __v: Value<std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_to_of_temporaries_cpp_17_38__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_to_of_temporaries_cpp_17_38__::constructor_1_1(__v.as_pointer(), 0 , RvalueRef::bind((args_ ).clone() )) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
}
impl std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_to_of_temporaries_cpp_17_38__ { }
impl std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_P__std_allocator_P____ {}
impl std_ranges_ref_view_std_vector_int__std_allocator_int___ {
    pub fn constructor_1_1(this: Ptr<Self>, t_: LvalueRef<CxxVector<i32>>) {
        let t_ = t_.as_pointer();
        field!(this, __base).write(<std_ranges_view_interface_std_ranges_ref_view_std_vector_int__std_allocator_int____ >::default() );
        field!(this, _M_r).write((t_).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_ranges_ref_view_std_vector_int__std_allocator_int___ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std_ranges_view_interface_std_ranges_ref_view_std_vector_int__std_allocator_int____,
    #[offset(0)]
    #[byte_size(8)]
    _M_r: Ptr<CxxVector<i32>>,
}
impl std_ranges_ref_view_std_vector_int__std_allocator_int___ {
    pub fn begin(this: LvalueRef<Const<Self>>, __return: Ptr<RandomAccessIterator<i32>>) {
        let this = this.const_cast();
        std_ranges___access__Begin::operator_call_2_class_std_vector_int__ref(
            LvalueRef::bind(begin_5.with(|v| v.as_pointer())),
            __return.clone(),
            LvalueRef::bind(field!(this, _M_r).cloned()),
        );
        return;
    }
    pub fn end(this: LvalueRef<Const<Self>>, __return: Ptr<RandomAccessIterator<i32>>) {
        let this = this.const_cast();
        std_ranges___access__End::operator_call_2_class_std_vector_int__ref(
            LvalueRef::bind(end_6.with(|v| v.as_pointer())),
            __return.clone(),
            LvalueRef::bind(field!(this, _M_r).cloned()),
        );
        return;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38_____iter_cat_false_
{}
impl std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38_____iter_cat_false_ { fn _S_iter_cat ( ) -> InputIteratorTag { ;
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
pub struct std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38_____iter_cat_true_
{}
impl std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38_____iter_cat_true_ { fn _S_iter_cat ( ) -> InputIteratorTag { ;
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
pub struct std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Sentinel_false_
{
    #[offset(0)]
    #[byte_size(8)]
    _M_end: RandomAccessIterator<i32>,
}
impl std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Sentinel_false_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, _M_end).write(RandomAccessIterator::default() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Sentinel_true_
{
    #[offset(0)]
    #[byte_size(8)]
    _M_end: RandomAccessIterator<i32>,
}
impl std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Sentinel_true_ { pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, _M_end).write(RandomAccessIterator::default() ); } }
pub fn operator_eq_17(
    x_: LvalueRef<Const<std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_ >>,
    y_: LvalueRef<Const<std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_ >>,
) -> bool {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    return Cpp17EqualityComparable::is_equal(
        (field_ptr!(x_, _M_current)).bind_lvalue_const(),
        (field_ptr!(y_, _M_current)).bind_lvalue_const(),
    );
}
pub fn operator_cmp_18(
    x_: LvalueRef<Const<std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_ >>,
    y_: LvalueRef<Const<std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_ >>,
) -> libcc2rs::StrongOrdering {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    return {
        __normal_iterator_operator_Spaceship_19(
            LvalueRef::bind(field_ptr!(x_, _M_current)),
            LvalueRef::bind(field_ptr!(y_, _M_current)),
        )
    };
}
pub fn iter_move_20(
    i_: LvalueRef<Const<std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_ >>,
) -> P {
    let i_ = i_.const_cast();
    {
        return {
            std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_ :: operator_deref ( LvalueRef::bind((i_ ).clone()) , )
        };
    }
    panic!("ub: non-void function does not return a value")
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38_____iter_cat_false_ , #[offset(0)] #[byte_size(8)] _M_current : RandomAccessIterator<i32> , #[offset(8)] #[byte_size(8)] _M_parent : Ptr< std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_to_of_temporaries_cpp_17_38__ > , }
impl std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_ { fn _S_iter_concept ( ) -> RandomAccessIteratorTag { { return RandomAccessIteratorTag ;
} panic!("ub: non-void function does not return a value") } pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, __base).write(<std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38_____iter_cat_false_ >::default() ); field!(this, _M_current).write(RandomAccessIterator::default() ); field!(this, _M_parent).write(Ptr::<std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_to_of_temporaries_cpp_17_38__>::null() ); } pub  fn constructor_2(this: Ptr<Self>, mut parent_: Ptr< std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_to_of_temporaries_cpp_17_38__ > , current_: ParameterObject<RandomAccessIterator<i32> >, ) { let current_ = current_.as_pointer(); field!(this, __base).write(<std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38_____iter_cat_false_ >::default() ); Constructor::construct( field_ptr!(this, _M_current) , (((current_ ).clone()).bind_rvalue(),)) ;
field!(this, _M_parent).write((parent_ ).clone() ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> P { let this = this.const_cast(); return   { __invoke_0 ( LvalueRef ::bind ( (  { std_ranges___detail___box__lambda_at_ranges_to_of_temporaries_cpp_17_38__ :: operator_deref_12 ( LvalueRef::bind(field_ptr!(field!(this , _M_parent).cloned() , _M_fun) ) , ) }   ).as_pointer() ) , LvalueRef ::bind ( (Indirection::indirection((field_ptr!(this , _M_current) ).bind_lvalue_const())).as_pointer() ) , ) }   ;
} pub fn operator_inc_8 ( this: LvalueRef<Self> , ) -> LvalueRef<std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_ > { let this = this.as_pointer(); PrefixIncrement::prefix_increment((field_ptr!(this , _M_current) ).bind_lvalue()).as_pointer() ;
return LvalueRef ::bind ( (this ).clone() ) ;
} pub fn operator_post_inc_10 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_ { let this = this.as_pointer(); let mut tmp_ : std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_ = (  * this .upgrade().deref()   ).clone() ;
;
;
std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_ :: operator_inc_8 ( LvalueRef::bind((this ).clone()) , ) ;
return tmp_ ;
} }
impl IteratorTraits for std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_ { type DifferenceType = i64 ; type ValueType = P ; type Pointer = () ; type Reference = P ; type IteratorCategory = InputIteratorTag ; }
pub fn operator_cmp_21(
    x_: LvalueRef<Const<std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_true_ >>,
    y_: LvalueRef<Const<std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_true_ >>,
) -> libcc2rs::StrongOrdering {
    let x_ = x_.const_cast();
    let y_ = y_.const_cast();
    return {
        __normal_iterator_operator_Spaceship_19(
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
pub struct std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_true_ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38_____iter_cat_true_ , #[offset(0)] #[byte_size(8)] _M_current : RandomAccessIterator<i32> , #[offset(8)] #[byte_size(8)] _M_parent : Ptr< std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_to_of_temporaries_cpp_17_38__ > , }
impl std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_true_ { fn _S_iter_concept ( ) -> RandomAccessIteratorTag { { return RandomAccessIteratorTag ;
} panic!("ub: non-void function does not return a value") } pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, __base).write(<std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38_____iter_cat_true_ >::default() ); field!(this, _M_current).write(RandomAccessIterator::default() ); field!(this, _M_parent).write(Ptr::<std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_to_of_temporaries_cpp_17_38__>::null() ); } pub fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> P { let this = this.const_cast(); return   { __invoke_2 ( LvalueRef ::bind ( (  { std_ranges___detail___box__lambda_at_ranges_to_of_temporaries_cpp_17_38__ :: operator_deref_13 ( LvalueRef::bind(field_ptr!(field!(this , _M_parent).cloned() , _M_fun) ) , ) }   ).const_cast() ) , LvalueRef ::bind ( (Indirection::indirection((field_ptr!(this , _M_current) ).bind_lvalue_const())).as_pointer() ) , ) }   ;
} }
impl IteratorTraits for std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_true_ { type DifferenceType = i64 ; type ValueType = P ; type Pointer = () ; type Reference = P ; type IteratorCategory = InputIteratorTag ; }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_to_of_temporaries_cpp_17_38__ { #[offset(0)] #[byte_size(1)] pub __base : std_ranges_view_interface_std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_to_of_temporaries_cpp_17_38___ , #[offset(0)] #[byte_size(8)] pub _M_base : std_ranges_ref_view_std_vector_int__std_allocator_int___ , #[offset(0)] #[byte_size(1)] _M_fun : std_ranges___detail___box__lambda_at_ranges_to_of_temporaries_cpp_17_38__ , }
impl std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_to_of_temporaries_cpp_17_38__ { pub  fn constructor_2(this: Ptr<Self>, mut base_: std_ranges_ref_view_std_vector_int__std_allocator_int___ , fun_: FnPtr<fn(i32 ,) -> P > , ) { let fun_ : Value<FnPtr<fn(i32 ,) -> P > >  = Rc::new(RefCell::new(fun_)) ;
field!(this, __base).write(<std_ranges_view_interface_std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_to_of_temporaries_cpp_17_38___ >::default() ); field!(this, _M_base).write((base_ ).clone() ); std_ranges___detail___box__lambda_at_ranges_to_of_temporaries_cpp_17_38__::constructor_3(field_ptr!(this, _M_fun), RvalueRef::bind(fun_ .as_pointer() )) ;
} pub fn begin_5 ( this: LvalueRef<Self> , ) -> std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_ { let this = this.as_pointer(); { temporary!(__tmp_2: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));return { let __v: Value<std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_::constructor_2(__v.as_pointer(), (this ).clone() , ParameterObject::bind(temporary!(__tmp_2, std_ranges___access__Begin :: operator_call_2_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(begin_5.with(|v| v.as_pointer()) ) , __tmp_2.as_pointer() , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) )) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } } ;
} pub fn end_8 ( this: LvalueRef<Self> , ) -> std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_ { let this = this.as_pointer(); { temporary!(__tmp_3: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));return { let __v: Value<std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_::constructor_2(__v.as_pointer(), (this ).clone() , ParameterObject::bind(temporary!(__tmp_3, std_ranges___access__End :: operator_call_2_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(end_6.with(|v| v.as_pointer()) ) , __tmp_3.as_pointer() , LvalueRef ::bind ( field_ptr!(this , _M_base) ) , ) )) ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } } ;
} }
thread_local!(
    pub static _S_arity_22: Value<i32> = Rc::new(RefCell::new(2));
);
thread_local!(
    pub static _S_has_simple_extra_args_23: Value<bool> = Rc::new(RefCell::new(true));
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
    pub fn operator_call_1_class_std_vector_int__ref_const_class__lambda_at_ranges_to_of_temporaries_cpp_17_38__ref ( this: LvalueRef<Const<Self>> , r_: LvalueRef<CxxVector<i32> >, f_: LvalueRef<Const<FnPtr<fn(i32 ,) -> P > >>, ) -> std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_to_of_temporaries_cpp_17_38__{
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        let f_ = f_.const_cast();
        return {
            let __v: Value<std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_to_of_temporaries_cpp_17_38__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_to_of_temporaries_cpp_17_38__::constructor_2(__v.as_pointer(), { let __v: Value<std_ranges_ref_view_std_vector_int__std_allocator_int___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_ranges_ref_view_std_vector_int__std_allocator_int___::constructor_1_1(__v.as_pointer(), LvalueRef::bind((r_ ).clone() )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , { (*f_.upgrade().deref()) .copy_from()  }) ;
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
}
thread_local!(
    pub static transform_24: Value<std_ranges_views__Transform> =
        Rc::new(RefCell::new(<std_ranges_views__Transform>::default()));
);
thread_local!(
    pub static __toable_25: Value<bool> = Rc::new(RefCell::new(true));
);
pub fn to_26(
    __return: Ptr<CxxVector<P>>,
    r_: RvalueRef<std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_to_of_temporaries_cpp_17_38__ >,
) {
    let r_ = r_.as_pointer();
    const _: () = assert!(true, "!is_const_v<_Cont> && !is_volatile_v<_Cont>");;
    const _: () = assert!(true, "is_class_v<_Cont>");;
    {
        {
            {
                {
                    {
                        temporary!(__tmp_4: Value<CxxAllocator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        {
                            temporary!(__tmp_4 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                            vector_construct_values_27(
                                __return.clone(),
                                {
                                    std_ranges___access__Begin :: operator_call_2_class_std_ranges_transform_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_to_of_temporaries_cpp_17_38___ref ( LvalueRef::bind(begin_5.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( (r_ ).clone() ) , )
                                },
                                {
                                    std_ranges___access__End :: operator_call_2_class_std_ranges_transform_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_to_of_temporaries_cpp_17_38___ref ( LvalueRef::bind(end_6.with(|v| v.as_pointer()) ) , LvalueRef ::bind ( (r_ ).clone() ) , )
                                },
                                LvalueRef::bind(__tmp_4.as_pointer()),
                            )
                        }
                    };
                    return;
                }
            }
        }
    }
    panic!("ub: non-void function does not return a value")
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_ranges___detail__To_std_vector_P__std_allocator_P___ {}
impl std_ranges___detail__To_std_vector_P__std_allocator_P___ {
    pub fn operator_call_1_class_std_ranges_transform_view_class_std_ranges_ref_view_class_std_vector_int_____class__lambda_at_ranges_to_of_temporaries_cpp_17_38__(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<CxxVector<P>>,
        r_: RvalueRef<std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_to_of_temporaries_cpp_17_38__ >,
    ) {
        let this = this.const_cast();
        let r_ = r_.as_pointer();
        {
            to_26(__return.clone(), RvalueRef::bind((r_).clone()))
        };
        return;
    }
}
pub fn to_28()
-> std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_P__std_allocator_P____ {
    return {
        let __v: Value<std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_P__std_allocator_P____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_P__std_allocator_P____::constructor_1_1(__v.as_pointer(), 0 ) ;
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct P {
    #[offset(0)]
    pub a: i32,
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(a, CxxVector<i32>, |a| CxxVector::construct(
        a.clone(),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([1, 2,])))).decay(),
            2
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    object!(v, CxxVector<P>, |v| {
        temporary!(__tmp_7: Value<FnPtr<fn(i32 ,) -> P > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_6: Value<std_ranges_views___adaptor__Partial_std_ranges_views__Transform___lambda_at_ranges_to_of_temporaries_cpp_17_38__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_5: Value<std_ranges_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_to_of_temporaries_cpp_17_38__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_8: Value<std_ranges_views___adaptor__Partial_std_ranges___detail__To_std_vector_P__std_allocator_P____ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_5 = Rc::new(RefCell::new({
                    temporary!(
                        __tmp_6 = Rc::new(RefCell::new({
                            temporary!(
                                __tmp_7 = Rc::new(RefCell::new(FnPtr::<fn(i32) -> P>::new(
                                    |mut x: i32| -> P {
                                        {
                                            return P { a: x };
                                        }
                                    }
                                )))
                            );
                            std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Transform_ :: operator_call_1_class__lambda_at_ranges_to_of_temporaries_cpp_17_38_ ( LvalueRef::bind(field_ptr!(transform_24.with(|v| v.as_pointer()) , __base) ) , RvalueRef ::bind ( __tmp_7.as_pointer() ) , )
                        }))
                    );
                    operator_bitor_15(
                        LvalueRef::bind(a.as_pointer()),
                        RvalueRef::bind(__tmp_6.as_pointer()),
                    )
                }))
            );
            temporary!(__tmp_8 = Rc::new(RefCell::new({ to_28() })));
            operator_bitor_16(
                v.clone(),
                RvalueRef::bind(__tmp_5.as_pointer()),
                RvalueRef::bind(__tmp_8.as_pointer()),
            )
        }
    });
    printf!(
        b"%%d\n",
        field!({ (*v.borrow()).element(1_usize) }, a).read()
    );
    0
}
pub fn __normal_iterator_operator_Spaceship_19(
    a: LvalueRef<Const<RandomAccessIterator<i32>>>,
    b: LvalueRef<Const<RandomAccessIterator<i32>>>,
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
pub fn vector_reserve_range_29(
    _a0: LvalueRef<CxxVector<P>>,
    _a1: LvalueRef<Const<std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_ >>,
    _a2: LvalueRef<Const<std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_ >>,
    _a3: InputIteratorTag,
) {
    let _a0 = _a0.as_pointer();
    let _a1 = _a1.const_cast();
    let _a2 = _a2.const_cast();
    let _a3: Value<InputIteratorTag> = Rc::new(RefCell::new(_a3));
}
pub fn vector_construct_values_27(
    __return: Ptr<CxxVector<P>>,
    first : std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_,
    last : std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_,
    allocator: LvalueRef<Const<CxxAllocator<P>>>,
) {
    let allocator = allocator.const_cast();
    let first : Value<std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_ >  = Rc::new(RefCell::new(first)) ;
    let last : Value<std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_ >  = Rc::new(RefCell::new(last)) ;
    object!(result, CxxVector<P>, |result| CxxVector::construct(
        result.clone(),
        (((allocator).clone()).bind_lvalue_const(),)
    ));
    {
        vector_reserve_range_29(
            LvalueRef::bind(result.as_pointer()),
            LvalueRef::bind(first.as_pointer()),
            LvalueRef::bind(last.as_pointer()),
            InputIteratorTag,
        )
    };
    'loop_: while !({
        operator_eq_17(
            LvalueRef::bind(first.as_pointer()),
            LvalueRef::bind(last.as_pointer()),
        )
    }) {
        'for_body: {
            CxxVector::emplace_back((result.as_pointer()).bind_lvalue(), {
                std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_ :: operator_deref ( LvalueRef::bind(first .as_pointer() ) , )
            });
        }
        std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_ :: operator_inc_8 ( LvalueRef::bind(first .as_pointer() ) , ) ;
    }
    CxxVector::construct(__return.clone(), ((result.as_pointer()).bind_rvalue(),));
    return;
}
impl Constructor<(RvalueRef<Self>,)> for P {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Swappable for std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_ { fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t = t.as_pointer(); let u = u.as_pointer(); swap(((t ).clone()).bind_lvalue(), ((u ).clone()).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_ { type IndirectionResult = P ; fn indirection ( a: LvalueRef<Const<Self >>, ) -> P { let a = a.const_cast();   { Self :: operator_deref ( LvalueRef::bind((a ).clone()) , ) }   } }
impl PrefixIncrement<LvalueRef<Self >> for std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_ { type PrefixIncrementResult = LvalueRef<Self >; fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a = a.as_pointer(); LvalueRef ::bind ( (  { Self :: operator_inc_8 ( LvalueRef::bind((a ).clone()) , ) }   ).as_pointer() ) } }
impl PostfixIncrement<LvalueRef<Self >> for std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_ { type PostfixIncrementResult = Self ; fn postfix_increment ( __return: Ptr< Self > , a: LvalueRef<Self >, ) { let a = a.as_pointer(); __return .write (   { Self :: operator_post_inc_10 ( LvalueRef::bind((a ).clone()) , 0 , ) }   ) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_ { fn construct ( __return: Ptr< Self > , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args = args.const_cast(); __return .write ( args.read() ) ;
} }
impl Cpp17EqualityComparable<Self , LvalueRef<Const<Self >>, LvalueRef<Const<Self >>> for std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_ { type EqualResult = bool ; fn equal ( __return: Ptr< bool > , a: LvalueRef<Const<Self >>, b: LvalueRef<Const<Self >>, ) { let a = a.const_cast(); let b = b.const_cast(); __return .write (   { operator_eq_17 ( LvalueRef ::bind ( (a ).clone() ) , LvalueRef ::bind ( (b ).clone() ) , ) }   ) ;
} }
impl NotEqualComparable<Self , LvalueRef<Const<Self >>, LvalueRef<Const<Self >>> for std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_ { type NotEqualResult = bool ; fn not_equal ( __return: Ptr< bool > , a: LvalueRef<Const<Self >>, b: LvalueRef<Const<Self >>, ) { let a = a.const_cast(); let b = b.const_cast(); __return .write ( ! (   { operator_eq_17 ( LvalueRef ::bind ( (a ).clone() ) , LvalueRef ::bind ( (b ).clone() ) , ) }   ) ) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std_ranges_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_to_of_temporaries_cpp_17_38____Iterator_false_ { fn construct ( __return: Ptr< Self > , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args = args.as_pointer(); __return .write ( args.read() ) ;
} }
pub fn __cpp2rust_init_globals() {
    let _ = begin_5.with(|_| ());
    let _ = end_6.with(|_| ());
    let _ = size_7.with(|_| ());
    let _ = empty_8.with(|_| ());
    let _ = data_9.with(|_| ());
    let _ = cbegin_10.with(|_| ());
    let _ = cend_11.with(|_| ());
    let _ = advance_12.with(|_| ());
    let _ = prev_13.with(|_| ());
    let _ = _S_arity_22.with(|_| ());
    let _ = _S_has_simple_extra_args_23.with(|_| ());
    let _ = transform_24.with(|_| ());
    let _ = __toable_25.with(|_| ());
}
