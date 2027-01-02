#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
pub static mut in_place_index_0: std::cell::LazyCell<std_in_place_index_t_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_0_>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_piecewise_construct_t {
    __empty: EmptyObject,
}
pub static mut piecewise_construct_1: std::cell::LazyCell<std_piecewise_construct_t> =
    std::cell::LazyCell::new(|| unsafe { <std_piecewise_construct_t>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_raw_storage_iterator_std_basic_string_char__ptr__std_basic_string_char__ {
    it_: *mut Vec<libc::c_char>,
}
impl std_raw_storage_iterator_std_basic_string_char__ptr__std_basic_string_char__ {
    pub unsafe fn constructor_1(this: *mut Self, mut it: *mut Vec<libc::c_char>) {
        (&raw mut (*this).it_).write(it);
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_raw_storage_iterator_std_basic_string_char__ptr__std_basic_string_char__>
    {
        let this = this.as_ptr()
            as *mut std_raw_storage_iterator_std_basic_string_char__ptr__std_basic_string_char__;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_assign_3(
        this: LvalueRef<Self>,
        value: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> LvalueRef<std_raw_storage_iterator_std_basic_string_char__ptr__std_basic_string_char__>
    {
        let this = this.as_ptr()
            as *mut std_raw_storage_iterator_std_basic_string_char__ptr__std_basic_string_char__;
        let value = value.as_ptr() as *const Vec<libc::c_char>;
        {
            let __p: *mut Vec<libc::c_char> = (((*this).it_) as *mut ::libc::c_void).cast();
            (__p).write((*value).clone());
            __p
        };
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_inc_5(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_raw_storage_iterator_std_basic_string_char__ptr__std_basic_string_char__>
    {
        let this = this.as_ptr()
            as *mut std_raw_storage_iterator_std_basic_string_char__ptr__std_basic_string_char__;
        (*this).it_.prefix_inc();
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn base(this: LvalueRef<Const<Self>>) -> *mut Vec<libc::c_char> {
        let this = this.as_ptr()
            as *const std_raw_storage_iterator_std_basic_string_char__ptr__std_basic_string_char__;
        return (*this).it_;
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
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
pub struct std___cpp2rust_tuple_elements_0__NoCopy_ {
    pub __base: EmptyBase<std___cpp2rust_tuple_elements_1_>,
    pub element: NoCopy,
}
impl std___cpp2rust_tuple_elements_0__NoCopy_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_6(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_tuple_elements_0__NoCopy_>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___cpp2rust_tuple_elements_0__NoCopy_;
        NoCopy::constructor_2(&raw mut (*this).element, LvalueRef::bind(&(*_a0).element));
    }
    pub unsafe fn constructor_7(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_0__NoCopy_>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std___cpp2rust_tuple_elements_0__NoCopy_;
        NoCopy::constructor_2(&raw mut (*this).element, LvalueRef::bind(&(*_a0).element));
    }
}
impl Default for std___cpp2rust_tuple_elements_0__NoCopy_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tuple_elements_0__NoCopy_ {
                __base: EmptyBase::new(<std___cpp2rust_tuple_elements_1_>::default()),
                element: <NoCopy>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_1_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_tuple_elements_1_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        _ = <Self as Default>::default();
    }
}
impl Default for std___cpp2rust_tuple_elements_1_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_tuple_elements_1_ {
                __empty: EmptyObject::new(),
            }
        }
    }
}
impl std___cpp2rust_tuple_elements_0__int_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
    ) {
        let first = first.as_ptr() as *mut i32;
        _ = <std___cpp2rust_tuple_elements_1_>::default();
        (&raw mut (*this).element).write(*first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_0__int_ {
    pub __base: EmptyBase<std___cpp2rust_tuple_elements_1_>,
    pub element: i32,
}
impl std___cpp2rust_tuple_elements_0__int_ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_elements_tag {
    __empty: EmptyObject,
}
pub unsafe fn __cpp2rust_element_2(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__NoCopy_>,
) -> LvalueRef<NoCopy> {
    let elements = elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__NoCopy_;
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_3(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int_>,
) -> LvalueRef<i32> {
    let elements = elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__int_;
    return LvalueRef::bind(&mut (*elements).element);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_convert_tag {
    __empty: EmptyObject,
}
impl std_tuple_NoCopy_ {
    pub unsafe fn construct(this: *mut Self) {
        (&raw mut (*this).__elements).write(<std___cpp2rust_tuple_elements_0__NoCopy_>::default());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_tuple_NoCopy__unusable {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_NoCopy_ {
    pub __elements: std___cpp2rust_tuple_elements_0__NoCopy_,
}
impl std_tuple_NoCopy_ {
    pub unsafe fn constructor_4(this: *mut Self, _a0: LvalueRef<Const<std_tuple_NoCopy_>>) {
        let _a0 = _a0.as_ptr() as *const std_tuple_NoCopy_;
        std___cpp2rust_tuple_elements_0__NoCopy_::constructor_6(
            &raw mut (*this).__elements,
            LvalueRef::bind(&(*_a0).__elements),
        );
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_tuple_NoCopy_>) {
        let _a0 = _a0.as_ptr() as *mut std_tuple_NoCopy_;
        std___cpp2rust_tuple_elements_0__NoCopy_::constructor_7(
            &raw mut (*this).__elements,
            RvalueRef::bind(&mut (*_a0).__elements),
        );
    }
}
impl std_tuple_int_ {
    pub unsafe fn constructor_3_1(this: *mut Self, values: RvalueRef<i32>) {
        let values = values.as_ptr() as *mut i32;
        std___cpp2rust_tuple_elements_0__int_::constructor_2_1(
            &raw mut (*this).__elements,
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind(values),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_tuple_int__unusable {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_int_ {
    pub __elements: std___cpp2rust_tuple_elements_0__int_,
}
pub unsafe fn get_4(t: LvalueRef<std_tuple_NoCopy_>) -> LvalueRef<NoCopy> {
    let t = t.as_ptr() as *mut std_tuple_NoCopy_;
    return LvalueRef::bind(
        (__cpp2rust_element_2(LvalueRef::bind(&mut (*t).__elements))).as_ptr() as *mut NoCopy,
    );
}
pub unsafe fn get_5(t: LvalueRef<std_tuple_int_>) -> LvalueRef<i32> {
    let t = t.as_ptr() as *mut std_tuple_int_;
    return LvalueRef::bind(
        (__cpp2rust_element_3(LvalueRef::bind(&mut (*t).__elements))).as_ptr() as *mut i32,
    );
}
pub unsafe fn make_tuple_6(values: RvalueRef<i32>) -> std_tuple_int_ {
    let values = values.as_ptr() as *mut i32;
    return {
        let mut __v: std_tuple_int_ = ZeroInitialization::zero_init();
        std_tuple_int_::constructor_3_1(&raw mut __v, RvalueRef::bind(values));
        __v
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_mapped {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_using_allocator_std_pair_X__int__ {
    __empty: EmptyObject,
}
impl std___cpp2rust_using_allocator_std_pair_X__int__ {
    pub unsafe fn make_7_class_std_scoped_allocator_adaptor_class_std_allocator_struct_std_pair_struct_X__int______struct_NoCopy_int(
        __return: *mut (X, i32),
        allocator: LvalueRef<Const<std_scoped_allocator_adaptor_std_allocator_std_pair_X__int___>>,
        mut _a1: std_piecewise_construct_t,
        first: RvalueRef<std_tuple_NoCopy_>,
        second: RvalueRef<std_tuple_int_>,
    ) {
        let allocator = allocator.as_ptr()
            as *const std_scoped_allocator_adaptor_std_allocator_std_pair_X__int___;
        let first = first.as_ptr() as *mut std_tuple_NoCopy_;
        let second = second.as_ptr() as *mut std_tuple_int_;
        std___cpp2rust_using_allocator_std_pair_X__int__::make_9_class_std_scoped_allocator_adaptor_class_std_allocator_struct_std_pair_struct_X__int______struct_NoCopy_0_int_0 ( __return , LvalueRef ::bind ( allocator ) , LvalueRef ::bind ( first ) , LvalueRef ::bind ( second ) , <std__Index_tuple_0_ >::default() , <std__Index_tuple_0_ >::default() , ) ;
        return;
    }
    unsafe fn make_9_class_std_scoped_allocator_adaptor_class_std_allocator_struct_std_pair_struct_X__int______struct_NoCopy_0_int_0(
        __return: *mut (X, i32),
        allocator: LvalueRef<Const<std_scoped_allocator_adaptor_std_allocator_std_pair_X__int___>>,
        first: LvalueRef<std_tuple_NoCopy_>,
        second: LvalueRef<std_tuple_int_>,
        mut _a3: std__Index_tuple_0_,
        mut _a4: std__Index_tuple_0_,
    ) {
        let allocator = allocator.as_ptr()
            as *const std_scoped_allocator_adaptor_std_allocator_std_pair_X__int___;
        let first = first.as_ptr() as *mut std_tuple_NoCopy_;
        let second = second.as_ptr() as *mut std_tuple_int_;
        {
            (&raw mut (*__return).0).write(std___cpp2rust_using_allocator_X_::make_1_class_std_scoped_allocator_adaptor_class_std_allocator_struct_std_pair_struct_X__int______struct_NoCopy ( LvalueRef ::bind ( allocator ) , RvalueRef ::bind (  (get_4 ( LvalueRef ::bind ( first ) , ) ).as_ptr() as *mut NoCopy   ) , ) ) ;
            (&raw mut (*__return).1).write(std___cpp2rust_using_allocator_int_::make_1_class_std_scoped_allocator_adaptor_class_std_allocator_struct_std_pair_struct_X__int______int ( LvalueRef ::bind ( allocator ) , RvalueRef ::bind (  (get_5 ( LvalueRef ::bind ( second ) , ) ).as_ptr() as *mut i32   ) , ) ) ;
        };
        return;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_using_allocator_X_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_using_allocator_X_ {
    pub unsafe fn make_1_class_std_scoped_allocator_adaptor_class_std_allocator_struct_std_pair_struct_X__int______struct_NoCopy(
        allocator: LvalueRef<Const<std_scoped_allocator_adaptor_std_allocator_std_pair_X__int___>>,
        args: RvalueRef<NoCopy>,
    ) -> X {
        let allocator = allocator.as_ptr()
            as *const std_scoped_allocator_adaptor_std_allocator_std_pair_X__int___;
        let args = args.as_ptr() as *mut NoCopy;
        {
            return {
                let mut __v: X = ZeroInitialization::zero_init();
                X::constructor_1(&raw mut __v, RvalueRef::bind(args));
                __v
            };
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_using_allocator_int_ {
    __empty: EmptyObject,
}
impl std___cpp2rust_using_allocator_int_ {
    pub unsafe fn make_1_class_std_scoped_allocator_adaptor_class_std_allocator_struct_std_pair_struct_X__int______int(
        allocator: LvalueRef<Const<std_scoped_allocator_adaptor_std_allocator_std_pair_X__int___>>,
        args: RvalueRef<i32>,
    ) -> i32 {
        let allocator = allocator.as_ptr()
            as *const std_scoped_allocator_adaptor_std_allocator_std_pair_X__int___;
        let args = args.as_ptr() as *mut i32;
        {
            return *args;
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std_scoped_allocator_adaptor_std_allocator_std_pair_X__int___ {
    pub __base: CxxAllocator<(X, i32)>,
    inner_: std___cpp2rust_scoped_inner_std_allocator_std_pair_X__int___,
}
impl std_scoped_allocator_adaptor_std_allocator_std_pair_X__int___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__base).write(CxxAllocator::zero_init());
        (&raw mut (*this).inner_)
            .write(<std___cpp2rust_scoped_inner_std_allocator_std_pair_X__int___>::default());
    }
    pub unsafe fn inner_allocator_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_scoped_allocator_adaptor_std_allocator_std_pair_X__int___> {
        let this =
            this.as_ptr() as *mut std_scoped_allocator_adaptor_std_allocator_std_pair_X__int___;
        return LvalueRef::bind(
            ({
                let _self_: *mut std_scoped_allocator_adaptor_std_allocator_std_pair_X__int___ =
                    &mut (*this);
                std___cpp2rust_scoped_inner_std_allocator_std_pair_X__int___::get_3(
                    LvalueRef::bind(&raw mut (*this).inner_),
                    LvalueRef::bind(_self_),
                )
            })
            .as_ptr()
                as *mut std_scoped_allocator_adaptor_std_allocator_std_pair_X__int___,
        );
    }
    pub unsafe fn outer_allocator_8(this: LvalueRef<Self>) -> LvalueRef<CxxAllocator<(X, i32)>> {
        let this =
            this.as_ptr() as *mut std_scoped_allocator_adaptor_std_allocator_std_pair_X__int___;
        return LvalueRef::bind(&mut (*this).__base);
    }
    pub unsafe fn allocate(this: LvalueRef<Self>, mut count: usize) -> *mut (X, i32) {
        let this =
            this.as_ptr() as *mut std_scoped_allocator_adaptor_std_allocator_std_pair_X__int___;
        return allocator_traits_allocate_7(
            LvalueRef::bind(
                (std_scoped_allocator_adaptor_std_allocator_std_pair_X__int___::outer_allocator_8(
                    LvalueRef::bind(this),
                ))
                .as_ptr() as *mut CxxAllocator<(X, i32)>,
            ),
            count,
        );
    }
    pub unsafe fn deallocate(this: LvalueRef<Self>, mut memory: *mut (X, i32), mut count: usize) {
        let this =
            this.as_ptr() as *mut std_scoped_allocator_adaptor_std_allocator_std_pair_X__int___;
        allocator_traits_deallocate_8(
            LvalueRef::bind(
                (std_scoped_allocator_adaptor_std_allocator_std_pair_X__int___::outer_allocator_8(
                    LvalueRef::bind(this),
                ))
                .as_ptr() as *mut CxxAllocator<(X, i32)>,
            ),
            memory,
            count,
        );
    }
    pub unsafe fn construct_13_struct_std_pair_struct_X__int__const_struct_std_piecewise_construct_t_ref_class_std_tuple_struct_NoCopy__class_std_tuple_int_(
        this: LvalueRef<Self>,
        mut object: *mut (X, i32),
        args_1: LvalueRef<Const<std_piecewise_construct_t>>,
        args_2: RvalueRef<std_tuple_NoCopy_>,
        args_3: RvalueRef<std_tuple_int_>,
    ) {
        let this =
            this.as_ptr() as *mut std_scoped_allocator_adaptor_std_allocator_std_pair_X__int___;
        let args_1 = args_1.as_ptr() as *const std_piecewise_construct_t;
        let args_2 = args_2.as_ptr() as *mut std_tuple_NoCopy_;
        let args_3 = args_3.as_ptr() as *mut std_tuple_int_;
        {
            let __p: *mut (X, i32) = (object as *mut ::libc::c_void).cast();
            std___cpp2rust_using_allocator_std_pair_X__int__::make_7_class_std_scoped_allocator_adaptor_class_std_allocator_struct_std_pair_struct_X__int______struct_NoCopy_int ( __p , LvalueRef ::bind (  (std_scoped_allocator_adaptor_std_allocator_std_pair_X__int___::inner_allocator_6 ( LvalueRef::bind(this ) , ) ).as_ptr() as *mut std_scoped_allocator_adaptor_std_allocator_std_pair_X__int___   ) ,   * args_1   , RvalueRef ::bind ( args_2 ) , RvalueRef ::bind ( args_3 ) , ) ;
            __p
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_scoped_inner_std_allocator_std_pair_X__int___ {
    __empty: EmptyObject,
}
impl std___cpp2rust_scoped_inner_std_allocator_std_pair_X__int___ {
    pub unsafe fn get_3(
        this: LvalueRef<Self>,
        self_: LvalueRef<std_scoped_allocator_adaptor_std_allocator_std_pair_X__int___>,
    ) -> LvalueRef<std_scoped_allocator_adaptor_std_allocator_std_pair_X__int___> {
        let this =
            this.as_ptr() as *mut std___cpp2rust_scoped_inner_std_allocator_std_pair_X__int___;
        let self_ =
            self_.as_ptr() as *mut std_scoped_allocator_adaptor_std_allocator_std_pair_X__int___;
        return LvalueRef::bind(self_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct NoCopy {
    __empty: EmptyObject,
}
impl NoCopy {
    pub unsafe fn constructor_1(this: *mut Self) {
        _ = <Self as Default>::default();
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<NoCopy>>) {
        let _a0 = _a0.as_ptr() as *const NoCopy;
        ::libcc2rs::throw_unsafe(
            Box::leak(Box::new(1)) as *mut i32,
            "int",
            [("i", |__p| Box::new(__p))],
        );
    }
}
impl Default for NoCopy {
    fn default() -> Self {
        unsafe {
            NoCopy {
                __empty: EmptyObject::new(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct X {
    __empty: EmptyObject,
}
impl X {
    pub unsafe fn constructor_1(this: *mut Self, _a0: RvalueRef<NoCopy>) {
        let _a0 = _a0.as_ptr() as *mut NoCopy;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Hint_int_ {
    __empty: EmptyObject,
}
impl Hint_int_ {
    pub unsafe fn allocate_2(
        this: LvalueRef<Self>,
        mut n: usize,
        mut _a1: *const ::libc::c_void,
    ) -> *mut i32 {
        let this = this.as_ptr() as *mut Hint_int_;
        libc::puts(c"hint".as_ptr());
        return {
            temporary!(__tmp_0: CxxAllocator<i32> = ZeroInitialization::zero_init());
            <CxxAllocator<i32> as Cpp17Allocator>::allocate(
                (temporary!(__tmp_0 = CxxAllocator::zero_init())).bind_lvalue(),
                n,
            )
        };
    }
    pub unsafe fn deallocate(this: LvalueRef<Self>, mut p: *mut i32, mut n: usize) {
        let this = this.as_ptr() as *mut Hint_int_;
        {
            temporary!(__tmp_1: CxxAllocator<i32> = ZeroInitialization::zero_init());
            <CxxAllocator<i32> as Cpp17Allocator>::deallocate(
                (temporary!(__tmp_1 = CxxAllocator::zero_init())).bind_lvalue(),
                p,
                n,
            )
        };
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut a: [Vec<libc::c_char>; 3] = [
        std::slice::from_raw_parts(
            c"one".as_ptr(),
            (0..)
                .take_while(|&i| *(c"one".as_ptr()).add(i) != 0)
                .count()
                + 1,
        )
        .to_vec(),
        std::slice::from_raw_parts(
            c"two".as_ptr(),
            (0..)
                .take_while(|&i| *(c"two".as_ptr()).add(i) != 0)
                .count()
                + 1,
        )
        .to_vec(),
        std::slice::from_raw_parts(
            c"three".as_ptr(),
            (0..)
                .take_while(|&i| *(c"three".as_ptr()).add(i) != 0)
                .count()
                + 1,
        )
        .to_vec(),
    ];
    let _dtor_a = DestroyGuard::new(&raw mut a);
    let mut alloc: CxxAllocator<Vec<libc::c_char>> = CxxAllocator::zero_init();
    let _dtor_alloc = DestroyGuard::new(&raw mut alloc);
    let mut p: *mut Vec<libc::c_char> =
        <CxxAllocator<Vec<libc::c_char>> as Cpp17Allocator>::allocate(
            (&mut alloc).bind_lvalue(),
            3_usize,
        );
    let mut end: std_raw_storage_iterator_std_basic_string_char__ptr__std_basic_string_char__ = {
        let _first: *mut Vec<libc::c_char> = a.as_mut_ptr();
        let _last: *mut Vec<libc::c_char> = a.as_mut_ptr().offset((3) as isize);
        copy_9(_first, _last, {
            let mut __v: std_raw_storage_iterator_std_basic_string_char__ptr__std_basic_string_char__  = ZeroInitialization::zero_init();
            std_raw_storage_iterator_std_basic_string_char__ptr__std_basic_string_char__::constructor_1(&raw mut __v, p ) ;
            __v
        })
    };
    libc::printf(
        c"%s %s %d\n".as_ptr() as *const libc::c_char,
        (*p.offset((0) as isize)).as_ptr(),
        (*p.offset((2) as isize)).as_ptr(),
        ((std_raw_storage_iterator_std_basic_string_char__ptr__std_basic_string_char__::base(
            LvalueRef::bind(&raw const end),
        )) == (p.offset((3) as isize))) as i32,
    );
    destroy_n_10(p, 3);
    <CxxAllocator<Vec<libc::c_char>> as Cpp17Allocator>::deallocate(
        (&mut alloc).bind_lvalue(),
        p,
        3_usize,
    );
    let mut h: Hint_int_ = <Hint_int_>::default();
    let mut i: *mut i32 =
        allocator_traits_allocate_11(LvalueRef::bind(&mut h), 2_usize, std::ptr::null());
    Hint_int_::deallocate(LvalueRef::bind(&raw mut h), i, 2_usize);
    object!(
        s,
        std_scoped_allocator_adaptor_std_allocator_std_pair_X__int___::constructor_1()
    );
    let mut q: *mut (X, i32) =
        std_scoped_allocator_adaptor_std_allocator_std_pair_X__int___::allocate(
            LvalueRef::bind(&raw mut s),
            1_usize,
        );
    {
        temporary!(__tmp_2: std_tuple_NoCopy_ = ZeroInitialization::zero_init());
        temporary!(__tmp_4: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_3: std_tuple_int_ = ZeroInitialization::zero_init());
        {
            let __object = &raw mut s;
            temporary!(__tmp_2, std_tuple_NoCopy_::construct(&raw mut __tmp_2));
            temporary!(
                __tmp_3 = {
                    temporary!(__tmp_4 = 7);
                    make_tuple_6(RvalueRef::bind(&mut __tmp_4))
                }
            );
            std_scoped_allocator_adaptor_std_allocator_std_pair_X__int___::construct_13_struct_std_pair_struct_X__int__const_struct_std_piecewise_construct_t_ref_class_std_tuple_struct_NoCopy__class_std_tuple_int_ ( LvalueRef::bind(__object) , q , LvalueRef ::bind ( & (*std::cell::LazyCell::force_mut(&mut *&raw mut piecewise_construct_1)) ) , RvalueRef ::bind ( & mut __tmp_2 ) , RvalueRef ::bind ( & mut __tmp_3 ) , )
        }
    };
    libc::printf(c"%d\n".as_ptr() as *const libc::c_char, (*q).1);
    std_scoped_allocator_adaptor_std_allocator_std_pair_X__int___::deallocate(
        LvalueRef::bind(&raw mut s),
        q,
        1_usize,
    );
    0
}
pub unsafe fn copy_9(
    mut first: *mut Vec<libc::c_char>,
    mut last: *mut Vec<libc::c_char>,
    mut out: std_raw_storage_iterator_std_basic_string_char__ptr__std_basic_string_char__,
) -> std_raw_storage_iterator_std_basic_string_char__ptr__std_basic_string_char__ {
    'loop_: while (first) != (last) {
        'for_body: {
            std_raw_storage_iterator_std_basic_string_char__ptr__std_basic_string_char__ :: operator_assign_3 ( LvalueRef::bind(&raw mut ( * ((std_raw_storage_iterator_std_basic_string_char__ptr__std_basic_string_char__ :: operator_deref ( LvalueRef::bind(&raw mut out ) , ) ).as_ptr() as *mut std_raw_storage_iterator_std_basic_string_char__ptr__std_basic_string_char__ ) ) ) , LvalueRef ::bind ( & ( * first ) ) , ) ;
            std_raw_storage_iterator_std_basic_string_char__ptr__std_basic_string_char__ :: operator_inc_5 ( LvalueRef::bind(&raw mut out ) , ) ;
        }
        first.prefix_inc();
    }
    return out;
}
pub unsafe fn destroy_object_12(mut location: *mut Vec<libc::c_char>) {
    {
        Destructible::destroy(ReferenceBinding::bind_lvalue(location));
    }
}
pub unsafe fn destroy_n_10(
    mut first: *mut Vec<libc::c_char>,
    mut n: i32,
) -> *mut Vec<libc::c_char> {
    'loop_: while (n) > (0) {
        'for_body: {
            destroy_object_12(&mut (*first) as *mut Vec<libc::c_char>);
        }
        {
            &(first.prefix_inc());
            n.prefix_dec()
        };
    }
    return first;
}
pub unsafe fn allocator_traits_allocate_7(
    allocator: LvalueRef<CxxAllocator<(X, i32)>>,
    mut size: usize,
) -> *mut (X, i32) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<(X, i32)>;
    return <CxxAllocator<(X, i32)> as Cpp17Allocator>::allocate((allocator).bind_lvalue(), size);
}
pub unsafe fn __allocator_allocate_13(
    mut _a0: i32,
    allocator: LvalueRef<Hint_int_>,
    mut size: usize,
    mut hint: *const ::libc::c_void,
) -> *mut i32 {
    let allocator = allocator.as_ptr() as *mut Hint_int_;
    return Hint_int_::allocate_2(LvalueRef::bind(&raw mut (*allocator)), size, hint);
}
pub unsafe fn allocator_traits_allocate_11(
    allocator: LvalueRef<Hint_int_>,
    mut size: usize,
    mut hint: *const ::libc::c_void,
) -> *mut i32 {
    let allocator = allocator.as_ptr() as *mut Hint_int_;
    return __allocator_allocate_13(0, LvalueRef::bind(allocator), size, hint);
}
pub unsafe fn allocator_traits_deallocate_8(
    allocator: LvalueRef<CxxAllocator<(X, i32)>>,
    mut pointer: *mut (X, i32),
    mut size: usize,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<(X, i32)>;
    <CxxAllocator<(X, i32)> as Cpp17Allocator>::deallocate(
        (allocator).bind_lvalue(),
        pointer,
        size,
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std__Index_tuple_0_ {
    __empty: EmptyObject,
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_in_place_index_t_0_;
impl CopyAssignable for std_tuple_NoCopy_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_NoCopy_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_NoCopy_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_NoCopy_::move_assign is never defined")
    }
}
impl CopyAssignable for std_tuple_int_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_int_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int_::move_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_index_0);
    std::cell::LazyCell::force(&*&raw const piecewise_construct_1);
}
