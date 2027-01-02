extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static in_place_index_0: Value<std_in_place_index_t_0_> =
        Rc::new(RefCell::new(<std_in_place_index_t_0_>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_piecewise_construct_t {}
thread_local!(
    pub static piecewise_construct_1: Value<std_piecewise_construct_t> =
        Rc::new(RefCell::new(<std_piecewise_construct_t>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_raw_storage_iterator_std_basic_string_char__ptr__std_basic_string_char__ {
    #[offset(0)]
    #[byte_size(8)]
    it_: Ptr<Vec<i8>>,
}
impl std_raw_storage_iterator_std_basic_string_char__ptr__std_basic_string_char__ {
    pub fn constructor_1(this: Ptr<Self>, mut it: Ptr<Vec<i8>>) {
        field!(this, it_).write((it).clone());
    }
    pub fn operator_deref(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_raw_storage_iterator_std_basic_string_char__ptr__std_basic_string_char__>
    {
        let this = this.as_pointer();
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_assign_3(
        this: LvalueRef<Self>,
        value: LvalueRef<Const<Vec<i8>>>,
    ) -> LvalueRef<std_raw_storage_iterator_std_basic_string_char__ptr__std_basic_string_char__>
    {
        let this = this.as_pointer();
        let value = value.const_cast();
        {
            let __p = ((field!(this, it_).cloned()).to_any()).reinterpret_cast::<Vec<i8>>();
            (__p.clone()).write({ (*value.upgrade().deref()).clone() });
            __p
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_inc_5(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_raw_storage_iterator_std_basic_string_char__ptr__std_basic_string_char__>
    {
        let this = this.as_pointer();
        field!(this, it_).with_mut(|__v| {
            __v.prefix_inc();
        });
        return LvalueRef::bind((this).clone());
    }
    pub fn base(this: LvalueRef<Const<Self>>) -> Ptr<Vec<i8>> {
        let this = this.const_cast();
        return field!(this, it_).cloned();
    }
}
impl IteratorTraits
    for std_raw_storage_iterator_std_basic_string_char__ptr__std_basic_string_char__
{
    type DifferenceType = ();
    type ValueType = ();
    type Pointer = ();
    type Reference = ();
    type IteratorCategory = OutputIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_allocator_arg_t {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
#[byte_size(1)]
pub struct std___cpp2rust_tuple_elements_0__NoCopy_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_1_,
    #[offset(0)]
    #[byte_size(1)]
    pub element: NoCopy,
}
impl std___cpp2rust_tuple_elements_0__NoCopy_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_6(
        this: Ptr<Self>,
        _a0: LvalueRef<Const<std___cpp2rust_tuple_elements_0__NoCopy_>>,
    ) {
        let _a0 = _a0.const_cast();
        field!(this, __base).write(field!(_a0, __base).read());
        NoCopy::constructor_2(
            field_ptr!(this, element),
            LvalueRef::bind(field_ptr!(_a0, element)),
        );
    }
    pub fn constructor_7(
        this: Ptr<Self>,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_0__NoCopy_>,
    ) {
        let _a0 = _a0.as_pointer();
        field!(this, __base).write({ (*_a0.upgrade().deref()).__base });
        NoCopy::constructor_2(
            field_ptr!(this, element),
            LvalueRef::bind(field_ptr!(_a0, element)),
        );
    }
}
impl Default for std___cpp2rust_tuple_elements_0__NoCopy_ {
    fn default() -> Self {
        {
            std___cpp2rust_tuple_elements_0__NoCopy_ {
                __base: <std___cpp2rust_tuple_elements_1_>::default(),
                element: <NoCopy>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std___cpp2rust_tuple_elements_1_ {}
impl std___cpp2rust_tuple_elements_1_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tuple_elements_1_ {
    fn default() -> Self {
        { std___cpp2rust_tuple_elements_1_ {} }
    }
}
impl std___cpp2rust_tuple_elements_0__int_ {
    pub fn constructor_2_1(
        this: Ptr<Self>,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
    ) {
        let first = first.as_pointer();
        field!(this, __base).write(<std___cpp2rust_tuple_elements_1_>::default());
        field!(this, element).write(first.read());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct std___cpp2rust_tuple_elements_0__int_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: std___cpp2rust_tuple_elements_1_,
    #[offset(0)]
    pub element: i32,
}
impl std___cpp2rust_tuple_elements_0__int_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_elements_tag {}
pub fn __cpp2rust_element_2(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__NoCopy_>,
) -> LvalueRef<NoCopy> {
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
pub fn __cpp2rust_element_3(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int_>,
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
impl std_tuple_NoCopy_ {
    pub fn construct(this: Ptr<Self>) {
        field!(this, __elements).write(<std___cpp2rust_tuple_elements_0__NoCopy_>::default());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_tuple_NoCopy__unusable {}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(1)]
pub struct std_tuple_NoCopy_ {
    #[offset(0)]
    #[byte_size(1)]
    pub __elements: std___cpp2rust_tuple_elements_0__NoCopy_,
}
impl std_tuple_NoCopy_ {
    pub fn constructor_4(this: Ptr<Self>, _a0: LvalueRef<Const<std_tuple_NoCopy_>>) {
        let _a0 = _a0.const_cast();
        std___cpp2rust_tuple_elements_0__NoCopy_::constructor_6(
            field_ptr!(this, __elements),
            LvalueRef::bind(field_ptr!(_a0, __elements)),
        );
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_tuple_NoCopy_>) {
        let _a0 = _a0.as_pointer();
        std___cpp2rust_tuple_elements_0__NoCopy_::constructor_7(
            field_ptr!(this, __elements),
            RvalueRef::bind(field_ptr!(_a0, __elements)),
        );
    }
}
impl std_tuple_int_ {
    pub fn constructor_3_1(this: Ptr<Self>, values: RvalueRef<i32>) {
        let values = values.as_pointer();
        std___cpp2rust_tuple_elements_0__int_::constructor_2_1(
            field_ptr!(this, __elements),
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind((values).clone()),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_tuple_int__unusable {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, TriviallyDestructible)]
#[byte_size(4)]
pub struct std_tuple_int_ {
    #[offset(0)]
    #[byte_size(4)]
    pub __elements: std___cpp2rust_tuple_elements_0__int_,
}
pub fn get_4(t: LvalueRef<std_tuple_NoCopy_>) -> LvalueRef<NoCopy> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_2(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn get_5(t: LvalueRef<std_tuple_int_>) -> LvalueRef<i32> {
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_3(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
pub fn make_tuple_6(values: RvalueRef<i32>) -> std_tuple_int_ {
    let values = values.as_pointer();
    return {
        let __v: Value<std_tuple_int_> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_tuple_int_::constructor_3_1(__v.as_pointer(), RvalueRef::bind((values).clone()));
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_mapped {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_using_allocator_std_pair_X__int__ {}
impl std___cpp2rust_using_allocator_std_pair_X__int__ {
    pub fn make_7_class_std_scoped_allocator_adaptor_class_std_allocator_struct_std_pair_struct_X__int______struct_NoCopy_int(
        __return: Ptr<(Value<X>, Value<i32>)>,
        allocator: LvalueRef<Const<std_scoped_allocator_adaptor_std_allocator_std_pair_X__int___>>,
        mut _a1: std_piecewise_construct_t,
        first: RvalueRef<std_tuple_NoCopy_>,
        second: RvalueRef<std_tuple_int_>,
    ) {
        let allocator = allocator.const_cast();
        let first = first.as_pointer();
        let second = second.as_pointer();
        {
            std___cpp2rust_using_allocator_std_pair_X__int__::make_9_class_std_scoped_allocator_adaptor_class_std_allocator_struct_std_pair_struct_X__int______struct_NoCopy_0_int_0 ( __return.clone() , LvalueRef ::bind ( (allocator ).clone() ) , LvalueRef ::bind ( (first ).clone() ) , LvalueRef ::bind ( (second ).clone() ) , <std__Index_tuple_0_ >::default() , <std__Index_tuple_0_ >::default() , )
        };
        return;
    }
    fn make_9_class_std_scoped_allocator_adaptor_class_std_allocator_struct_std_pair_struct_X__int______struct_NoCopy_0_int_0(
        __return: Ptr<(Value<X>, Value<i32>)>,
        allocator: LvalueRef<Const<std_scoped_allocator_adaptor_std_allocator_std_pair_X__int___>>,
        first: LvalueRef<std_tuple_NoCopy_>,
        second: LvalueRef<std_tuple_int_>,
        mut _a3: std__Index_tuple_0_,
        mut _a4: std__Index_tuple_0_,
    ) {
        let allocator = allocator.const_cast();
        let first = first.as_pointer();
        let second = second.as_pointer();
        {
            ((__return.clone()).with(|__p| __p.0.as_pointer())).write(  { std___cpp2rust_using_allocator_X_::make_1_class_std_scoped_allocator_adaptor_class_std_allocator_struct_std_pair_struct_X__int______struct_NoCopy ( LvalueRef ::bind ( (allocator ).clone() ) , RvalueRef ::bind ( (  { get_4 ( LvalueRef ::bind ( (first ).clone() ) , ) }   ).as_pointer() ) , ) }   ) ;
            ((__return.clone()).with(|__p| __p.1.as_pointer())).write(  { std___cpp2rust_using_allocator_int_::make_1_class_std_scoped_allocator_adaptor_class_std_allocator_struct_std_pair_struct_X__int______int ( LvalueRef ::bind ( (allocator ).clone() ) , RvalueRef ::bind ( (  { get_5 ( LvalueRef ::bind ( (second ).clone() ) , ) }   ).as_pointer() ) , ) }   ) ;
        };
        return;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_using_allocator_X_ {}
impl std___cpp2rust_using_allocator_X_ {
    pub fn make_1_class_std_scoped_allocator_adaptor_class_std_allocator_struct_std_pair_struct_X__int______struct_NoCopy(
        allocator: LvalueRef<Const<std_scoped_allocator_adaptor_std_allocator_std_pair_X__int___>>,
        args: RvalueRef<NoCopy>,
    ) -> X {
        let allocator = allocator.const_cast();
        let args = args.as_pointer();
        {
            return {
                let __v: Value<X> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                X::constructor_1(__v.as_pointer(), RvalueRef::bind((args).clone()));
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_using_allocator_int_ {}
impl std___cpp2rust_using_allocator_int_ {
    pub fn make_1_class_std_scoped_allocator_adaptor_class_std_allocator_struct_std_pair_struct_X__int______int(
        allocator: LvalueRef<Const<std_scoped_allocator_adaptor_std_allocator_std_pair_X__int___>>,
        args: RvalueRef<i32>,
    ) -> i32 {
        let allocator = allocator.const_cast();
        let args = args.as_pointer();
        {
            return args.read();
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(1)]
pub struct std_scoped_allocator_adaptor_std_allocator_std_pair_X__int___ {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: CxxAllocator<(Value<X>, Value<i32>)>,
    #[offset(0)]
    #[byte_size(1)]
    inner_: std___cpp2rust_scoped_inner_std_allocator_std_pair_X__int___,
}
impl std_scoped_allocator_adaptor_std_allocator_std_pair_X__int___ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __base).write(CxxAllocator::zero_init());
        field!(this, inner_)
            .write(<std___cpp2rust_scoped_inner_std_allocator_std_pair_X__int___>::default());
    }
    pub fn inner_allocator_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_scoped_allocator_adaptor_std_allocator_std_pair_X__int___> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            ({
                std___cpp2rust_scoped_inner_std_allocator_std_pair_X__int___::get_3(
                    LvalueRef::bind(field_ptr!(this, inner_)),
                    LvalueRef::bind((this).clone()),
                )
            })
            .as_pointer(),
        );
    }
    pub fn outer_allocator_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<CxxAllocator<(Value<X>, Value<i32>)>> {
        let this = this.as_pointer();
        return LvalueRef::bind(field_ptr!(this, __base));
    }
    pub fn allocate(this: LvalueRef<Self>, mut count: usize) -> Ptr<(Value<X>, Value<i32>)> {
        let this = this.as_pointer();
        return {
            allocator_traits_allocate_7 ( LvalueRef ::bind ( (  { std_scoped_allocator_adaptor_std_allocator_std_pair_X__int___::outer_allocator_8 ( LvalueRef::bind(this.clone()) , ) }   ).as_pointer() ) , count , )
        };
    }
    pub fn deallocate(
        this: LvalueRef<Self>,
        mut memory: Ptr<(Value<X>, Value<i32>)>,
        mut count: usize,
    ) {
        let this = this.as_pointer();
        {
            allocator_traits_deallocate_8 ( LvalueRef ::bind ( (  { std_scoped_allocator_adaptor_std_allocator_std_pair_X__int___::outer_allocator_8 ( LvalueRef::bind(this.clone()) , ) }   ).as_pointer() ) , (memory ).clone() , count , )
        };
    }
    pub fn construct_13_struct_std_pair_struct_X__int__const_struct_std_piecewise_construct_t_ref_class_std_tuple_struct_NoCopy__class_std_tuple_int_(
        this: LvalueRef<Self>,
        mut object: Ptr<(Value<X>, Value<i32>)>,
        args_1: LvalueRef<Const<std_piecewise_construct_t>>,
        args_2: RvalueRef<std_tuple_NoCopy_>,
        args_3: RvalueRef<std_tuple_int_>,
    ) {
        let this = this.as_pointer();
        let args_1 = args_1.const_cast();
        let args_2 = args_2.as_pointer();
        let args_3 = args_3.as_pointer();
        {
            let __p = ((object).to_any()).reinterpret_cast::<(Value<X>, Value<i32>)>();
            {
                std___cpp2rust_using_allocator_std_pair_X__int__::make_7_class_std_scoped_allocator_adaptor_class_std_allocator_struct_std_pair_struct_X__int______struct_NoCopy_int ( __p.clone() , LvalueRef ::bind ( (  { std_scoped_allocator_adaptor_std_allocator_std_pair_X__int___::inner_allocator_6 ( LvalueRef::bind(this.clone()) , ) }   ).as_pointer() ) , {  *args_1.upgrade().deref()   } , RvalueRef ::bind ( (args_2 ).clone() ) , RvalueRef ::bind ( (args_3 ).clone() ) , )
            };
            __p
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_scoped_inner_std_allocator_std_pair_X__int___ {}
impl std___cpp2rust_scoped_inner_std_allocator_std_pair_X__int___ {
    pub fn get_3(
        this: LvalueRef<Self>,
        self_: LvalueRef<std_scoped_allocator_adaptor_std_allocator_std_pair_X__int___>,
    ) -> LvalueRef<std_scoped_allocator_adaptor_std_allocator_std_pair_X__int___> {
        let this = this.as_pointer();
        let self_ = self_.as_pointer();
        return LvalueRef::bind((self_).clone());
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(1)]
pub struct NoCopy {}
impl NoCopy {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<NoCopy>>) {
        let _a0 = _a0.const_cast();
        ::libcc2rs::throw(Ptr::alloc(1), "int", [("i", |__p| Box::new(__p))]);
    }
}
impl Default for NoCopy {
    fn default() -> Self {
        { NoCopy {} }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct X {}
impl X {
    pub fn constructor_1(this: Ptr<Self>, _a0: RvalueRef<NoCopy>) {
        let _a0 = _a0.as_pointer();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Hint_int_ {}
impl Hint_int_ {
    pub fn allocate_2(this: LvalueRef<Self>, mut n: usize, mut _a1: AnyPtr) -> Ptr<i32> {
        let this = this.as_pointer();
        {
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"hint")).to_c_u8_bytes();
            __bytes.push(b'\n');
            match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                true => __bytes.len() as i32,
                false => -1,
            }
        };
        return {
            temporary!(__tmp_0: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            <CxxAllocator<i32> as Cpp17Allocator>::allocate(
                (temporary!(__tmp_0 = Rc::new(RefCell::new(CxxAllocator::zero_init()))))
                    .bind_lvalue(),
                n,
            )
        };
    }
    pub fn deallocate(this: LvalueRef<Self>, mut p: Ptr<i32>, mut n: usize) {
        let this = this.as_pointer();
        {
            temporary!(__tmp_1: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            <CxxAllocator<i32> as Cpp17Allocator>::deallocate(
                (temporary!(__tmp_1 = Rc::new(RefCell::new(CxxAllocator::zero_init()))))
                    .bind_lvalue(),
                (p).clone(),
                n,
            )
        };
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let a: Value<Box<[Vec<i8>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        {
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"one")).to_c_bytes();
            __bytes.push(0);
            __bytes
        },
        {
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"two")).to_c_bytes();
            __bytes.push(0);
            __bytes
        },
        {
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"three")).to_c_bytes();
            __bytes.push(0);
            __bytes
        },
    ])));
    let _dtor_a = DestroyGuard::new(&a);
    let alloc: Value<CxxAllocator<Vec<i8>>> = Rc::new(RefCell::new(CxxAllocator::zero_init()));
    let _dtor_alloc = DestroyGuard::new(&alloc);
    let mut p: Ptr<Vec<i8>> = <CxxAllocator<Vec<i8>> as Cpp17Allocator>::allocate(
        (alloc.as_pointer()).bind_lvalue(),
        3_usize,
    );
    let end: Value<std_raw_storage_iterator_std_basic_string_char__ptr__std_basic_string_char__> =
        Rc::new(RefCell::new({
            copy_9(a.decay(), a.decay().offset((3) as isize), {
                let __v: Value<
                    std_raw_storage_iterator_std_basic_string_char__ptr__std_basic_string_char__,
                > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_raw_storage_iterator_std_basic_string_char__ptr__std_basic_string_char__::constructor_1(__v.as_pointer(), (p ).clone() ) ;
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            })
        }));
    printf!(
        b"%s %s %d\n",
        p.offset((0) as isize).decay(),
        p.offset((2) as isize).decay(),
        ({
            {
                std_raw_storage_iterator_std_basic_string_char__ptr__std_basic_string_char__::base(
                    LvalueRef::bind(end.as_pointer()),
                )
            }
        } == { p.offset((3) as isize) }) as i32
    );
    {
        destroy_n_10((p).clone(), 3)
    };
    <CxxAllocator<Vec<i8>> as Cpp17Allocator>::deallocate(
        (alloc.as_pointer()).bind_lvalue(),
        (p).clone(),
        3_usize,
    );
    let h: Value<Hint_int_> = Rc::new(RefCell::new(<Hint_int_>::default()));
    let mut i: Ptr<i32> = {
        allocator_traits_allocate_11(LvalueRef::bind(h.as_pointer()), 2_usize, AnyPtr::default())
    };
    {
        Hint_int_::deallocate(LvalueRef::bind(h.as_pointer()), (i).clone(), 2_usize)
    };
    object!(
        s,
        std_scoped_allocator_adaptor_std_allocator_std_pair_X__int___::constructor_1()
    );
    let mut q: Ptr<(Value<X>, Value<i32>)> = {
        std_scoped_allocator_adaptor_std_allocator_std_pair_X__int___::allocate(
            LvalueRef::bind(s.as_pointer()),
            1_usize,
        )
    };
    {
        temporary!(__tmp_2: Value<std_tuple_NoCopy_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_4: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<std_tuple_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __object = s.as_pointer();
            temporary!(__tmp_2, std_tuple_NoCopy_::construct(__tmp_2.as_pointer()));
            temporary!(
                __tmp_3 = Rc::new(RefCell::new({
                    temporary!(__tmp_4 = Rc::new(RefCell::new(7)));
                    make_tuple_6(RvalueRef::bind(__tmp_4.as_pointer()))
                }))
            );
            std_scoped_allocator_adaptor_std_allocator_std_pair_X__int___::construct_13_struct_std_pair_struct_X__int__const_struct_std_piecewise_construct_t_ref_class_std_tuple_struct_NoCopy__class_std_tuple_int_ ( LvalueRef::bind(__object) , (q ).clone() , LvalueRef ::bind ( piecewise_construct_1.with(|v| v.as_pointer()) ) , RvalueRef ::bind ( __tmp_2.as_pointer() ) , RvalueRef ::bind ( __tmp_3.as_pointer() ) , )
        }
    };
    printf!(b"%d\n", *(*q.upgrade().deref()).1.borrow());
    {
        std_scoped_allocator_adaptor_std_allocator_std_pair_X__int___::deallocate(
            LvalueRef::bind(s.as_pointer()),
            (q).clone(),
            1_usize,
        )
    };
    0
}
pub fn copy_9(
    mut first: Ptr<Vec<i8>>,
    mut last: Ptr<Vec<i8>>,
    out: std_raw_storage_iterator_std_basic_string_char__ptr__std_basic_string_char__,
) -> std_raw_storage_iterator_std_basic_string_char__ptr__std_basic_string_char__ {
    let out: Value<std_raw_storage_iterator_std_basic_string_char__ptr__std_basic_string_char__> =
        Rc::new(RefCell::new(out));
    'loop_: while { (first).clone() } != { (last).clone() } {
        'for_body: {
            std_raw_storage_iterator_std_basic_string_char__ptr__std_basic_string_char__ :: operator_assign_3 ( LvalueRef::bind((  { std_raw_storage_iterator_std_basic_string_char__ptr__std_basic_string_char__ :: operator_deref ( LvalueRef::bind(out .as_pointer() ) , ) }   ).as_pointer() ) , LvalueRef ::bind ( (first ).clone() ) , ) ;
            std_raw_storage_iterator_std_basic_string_char__ptr__std_basic_string_char__ :: operator_inc_5 ( LvalueRef::bind(out .as_pointer() ) , ) ;
        }
        first.prefix_inc();
    }
    return (*out.borrow()).clone();
}
pub fn destroy_object_12(mut location: Ptr<Vec<i8>>) {
    {
        Destructible::destroy(ReferenceBinding::bind_lvalue((location).clone()));
    }
}
pub fn destroy_n_10(mut first: Ptr<Vec<i8>>, mut n: i32) -> Ptr<Vec<i8>> {
    'loop_: while n > 0 {
        'for_body: {
            {
                destroy_object_12((first).clone())
            };
        }
        {
            &(first.prefix_inc());
            n.prefix_dec()
        };
    }
    return first;
}
pub fn allocator_traits_allocate_7(
    allocator: LvalueRef<CxxAllocator<(Value<X>, Value<i32>)>>,
    mut size: usize,
) -> Ptr<(Value<X>, Value<i32>)> {
    let allocator = allocator.as_pointer();
    return <CxxAllocator<(Value<X>, Value<i32>)> as Cpp17Allocator>::allocate(
        ((allocator).clone()).bind_lvalue(),
        size,
    );
}
pub fn __allocator_allocate_13(
    mut _a0: i32,
    allocator: LvalueRef<Hint_int_>,
    mut size: usize,
    mut hint: AnyPtr,
) -> Ptr<i32> {
    let allocator = allocator.as_pointer();
    return { Hint_int_::allocate_2(LvalueRef::bind((allocator).clone()), size, hint) };
}
pub fn allocator_traits_allocate_11(
    allocator: LvalueRef<Hint_int_>,
    mut size: usize,
    mut hint: AnyPtr,
) -> Ptr<i32> {
    let allocator = allocator.as_pointer();
    return { __allocator_allocate_13(0, LvalueRef::bind((allocator).clone()), size, hint) };
}
pub fn allocator_traits_deallocate_8(
    allocator: LvalueRef<CxxAllocator<(Value<X>, Value<i32>)>>,
    mut pointer: Ptr<(Value<X>, Value<i32>)>,
    mut size: usize,
) {
    let allocator = allocator.as_pointer();
    <CxxAllocator<(Value<X>, Value<i32>)> as Cpp17Allocator>::deallocate(
        ((allocator).clone()).bind_lvalue(),
        (pointer).clone(),
        size,
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std__Index_tuple_0_ {}
libcc2rs::foreign_struct!(std__Index_tuple_0_);
#[derive(
    Clone,
    Copy,
    Default,
    ByteRepr,
    VaArg,
    FnPtrArg,
    ZeroInitialization,
    Destructible,
    TriviallyDestructible,
)]
#[byte_size(1)]
pub struct std_in_place_index_t_0_;
impl CopyAssignable for std_tuple_NoCopy_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_NoCopy_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_NoCopy_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_NoCopy_::move_assign is never defined")
    }
}
impl CopyAssignable for std_tuple_int_ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_int_ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int_::move_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = in_place_index_0.with(|_| ());
    let _ = piecewise_construct_1.with(|_| ());
}
