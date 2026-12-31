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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_identity {
    __empty: u8,
}
impl std_identity {
    pub unsafe fn operator_call_1_unsigned_long_ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<u64>,
    ) -> LvalueRef<u64> {
        let this = (this.as_ptr() as *const std_identity);
        let t_ = (t_.as_ptr() as *mut u64);
        return LvalueRef::bind(t_);
    }
    pub unsafe fn operator_call_1_int_ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<i32>,
    ) -> LvalueRef<i32> {
        let this = (this.as_ptr() as *const std_identity);
        let t_ = (t_.as_ptr() as *mut i32);
        return LvalueRef::bind(t_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_less {
    __empty: u8,
}
impl std_ranges_less {
    pub unsafe fn operator_call_1_unsigned_long_ref_unsigned_long_ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<u64>,
        u_: LvalueRef<u64>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_ranges_less);
        let t_ = (t_.as_ptr() as *mut u64);
        let u_ = (u_.as_ptr() as *mut u64);
        {
            return ((*t_) < (*u_));
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_sentinel_t {
    __empty: u8,
}
pub static mut default_sentinel_0: std::cell::LazyCell<std_default_sentinel_t> =
    std::cell::LazyCell::new(|| unsafe { <std_default_sentinel_t>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___imove__IterMove___result_char_ptrref_ {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___imove__IterMove___result_char_ptrconst_ref_ {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___imove__IterMove___result___gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ref_
{
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___imove__IterMove___result_const___gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ref_
{
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___imove__IterMove___result___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ref_
{
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___imove__IterMove___result_const___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ref_
{
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___imove__IterMove___result_const_unsigned_long_ptrref_ {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___imove__IterMove___result_const_unsigned_long_ptrconst_ref_ {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___imove__IterMove___result_std___detail___projected_const_unsigned_long_ptr__std_identity____type_ref_
{
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___imove__IterMove___result_const_std___detail___projected_const_unsigned_long_ptr__std_identity____type_ref_
{
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___imove__IterMove___result_int_ptrref_ {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___imove__IterMove___result_int_ptrconst_ref_ {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___imove__IterMove___result_std___detail___projected___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_identity____type_ref_
{
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___imove__IterMove___result_const_std___detail___projected___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_identity____type_ref_
{
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___imove__IterMove___result_std_ranges_zip_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char______Iterator_true__ref_
{
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___imove__IterMove___result_const_std_ranges_zip_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char______Iterator_true__ref_
{
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___imove__IterMove___result___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ref_
{
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___imove__IterMove___result_const___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ref_
{
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___imove__IterMove___result_const_char_ptrref_ {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___imove__IterMove___result_const_char_ptrconst_ref_ {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___imove__IterMove {
    __empty: u8,
}
impl std_ranges___imove__IterMove {
    unsafe fn _S_noexcept_1_const_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____ref()
    -> bool {
        {
            return true;
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class___gnu_cxx___normal_iterator_char_ptr__class_std_vector_char____ref()
    -> bool {
        {
            return true;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_const_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____ref(
        this: LvalueRef<Const<Self>>,
        e_: LvalueRef<Const<RandomAccessIterator<i32>>>,
    ) -> RvalueRef<i32> {
        let this = (this.as_ptr() as *const std_ranges___imove__IterMove);
        let e_ = (e_.as_ptr() as *const RandomAccessIterator<i32>);
        {
            {
                return RvalueRef::bind(
                    &mut (*((Indirection::indirection((e_).bind_lvalue_const())).as_ptr()
                        as *mut i32)),
                );
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_const_class___gnu_cxx___normal_iterator_char_ptr__class_std_vector_char____ref(
        this: LvalueRef<Const<Self>>,
        e_: LvalueRef<Const<RandomAccessIterator<libc::c_char>>>,
    ) -> RvalueRef<libc::c_char> {
        let this = (this.as_ptr() as *const std_ranges___imove__IterMove);
        let e_ = (e_.as_ptr() as *const RandomAccessIterator<libc::c_char>);
        {
            {
                return RvalueRef::bind(
                    &mut (*((Indirection::indirection((e_).bind_lvalue_const())).as_ptr()
                        as *mut libc::c_char)),
                );
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
pub static mut iter_move_1: std::cell::LazyCell<std_ranges___imove__IterMove> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___imove__IterMove>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_unreachable_sentinel_t {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_integer_sequence_unsigned_long__0_ {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_int_ptr_ {
    base_: *mut i32,
}
impl std_reverse_iterator_int_ptr_ {}
impl IteratorTraits for std_reverse_iterator_int_ptr_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *mut i32;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_const_int_ptr_ {
    base_: *const i32,
}
impl std_reverse_iterator_const_int_ptr_ {}
impl IteratorTraits for std_reverse_iterator_const_int_ptr_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *const i32;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_move_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____
{
    base_: RandomAccessIterator<i32>,
}
impl std_move_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ {
    unsafe fn __concept() -> RandomAccessIteratorTag {
        {
            return RandomAccessIteratorTag;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn constructor_2(this: *mut Self, base: ParameterObject<RandomAccessIterator<i32>>) {
        let base = (base.as_ptr() as *mut RandomAccessIterator<i32>);
        Constructor::construct((&raw mut (*this).base_), ((base).bind_rvalue(),));
    }
    pub unsafe fn base_6(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<RandomAccessIterator<i32>>> {
        let this = (this.as_ptr() as *const std_move_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ );
        return LvalueRef::bind(&(*this).base_);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> RvalueRef<i32> {
        let this = (this.as_ptr() as *const std_move_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ );
        return RvalueRef ::bind ( & mut ( * ((std_ranges___imove__IterMove :: operator_call_2_const_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut iter_move_1)) ) , LvalueRef ::bind ( & ( * this ) . base_ ) , ) ).as_ptr() as *mut i32 ) ) ) ;
    }    pub unsafe fn operator_inc_11 ( this: LvalueRef<Self> , ) -> LvalueRef<std_move_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >{
        let this = (this.as_ptr() as *mut std_move_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ );
        PrefixIncrement::prefix_increment((&mut (*this).base_).bind_lvalue()).as_ptr();
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits
    for std_move_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____
{
    type DifferenceType = i64;
    type ValueType = i32;
    type Pointer = RandomAccessIterator<i32>;
    type Reference = RvalueRef<i32>;
    type IteratorCategory = RandomAccessIteratorTag;
}
pub unsafe fn operator_eq_2(
    a: LvalueRef<Const<std_move_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
    b: LvalueRef<Const<std_move_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
) -> bool {
    let a = (a.as_ptr() as *const std_move_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ );
    let b = (b.as_ptr() as *const std_move_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ );
    return Cpp17EqualityComparable::is_equal((((std_move_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::base_6 ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *const RandomAccessIterator<i32> ) ).bind_lvalue_const(), (((std_move_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::base_6 ( LvalueRef::bind(&raw const ( * b ) ) , ) ).as_ptr() as *const RandomAccessIterator<i32> ) ).bind_lvalue_const()) ;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_piecewise_construct_t {
    __empty: u8,
}
pub unsafe fn __invoke_3(
    __return: *mut RandomAccessIterator<i32>,
    f: LvalueRef<Const<std_ranges___access__Begin>>,
    args: LvalueRef<Const<std_ranges_ref_view_std_vector_int__std_allocator_int___>>,
) {
    let f = (f.as_ptr() as *const std_ranges___access__Begin);
    let args = (args.as_ptr() as *const std_ranges_ref_view_std_vector_int__std_allocator_int___);
    {
        std_ranges___access__Begin :: operator_call_2_const_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(&raw const ( * f ) ) , __return , LvalueRef ::bind ( args ) , ) ;
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_4(
    __return: *mut RandomAccessIterator<libc::c_char>,
    f: LvalueRef<Const<std_ranges___access__Begin>>,
    args: LvalueRef<Const<std_ranges_ref_view_std_vector_char__std_allocator_char___>>,
) {
    let f = (f.as_ptr() as *const std_ranges___access__Begin);
    let args = (args.as_ptr() as *const std_ranges_ref_view_std_vector_char__std_allocator_char___);
    {
        std_ranges___access__Begin :: operator_call_2_const_class_std_ranges_ref_view_class_std_vector_char____ref ( LvalueRef::bind(&raw const ( * f ) ) , __return , LvalueRef ::bind ( args ) , ) ;
        return;
    }
    panic!("ub: non-void function does not return a value")
}pub unsafe fn __invoke_5 ( f: RvalueRef<FnPtr<Generic> >, args_1: LvalueRef<Const<std_ranges_ref_view_std_vector_int__std_allocator_int___ >>, args_2: LvalueRef<Const<std_ranges_ref_view_std_vector_char__std_allocator_char___ >>, ) -> std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____{
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    let args_1 =
        (args_1.as_ptr() as *const std_ranges_ref_view_std_vector_int__std_allocator_int___);
    let args_2 =
        (args_2.as_ptr() as *const std_ranges_ref_view_std_vector_char__std_allocator_char___);
    {
        return ( * f ) .spec::<fn(LvalueRef<Const<std_ranges_ref_view_std_vector_int__std_allocator_int___ >>,LvalueRef<Const<std_ranges_ref_view_std_vector_char__std_allocator_char___ >>,) -> std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >(0) .call ( LvalueRef ::bind ( args_1 ) , LvalueRef ::bind ( args_2 ) , ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_6(
    f: LvalueRef<FnPtr<Generic>>,
    args: LvalueRef<Const<RandomAccessIterator<i32>>>,
) -> LvalueRef<i32> {
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    let args = (args.as_ptr() as *const RandomAccessIterator<i32>);
    {
        return LvalueRef::bind(
            &mut (*(((*f)
                .spec::<fn(LvalueRef<Const<RandomAccessIterator<i32>>>) -> LvalueRef<i32>>(0)
                .call(LvalueRef::bind(args)))
            .as_ptr() as *mut i32)),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_7(
    f: LvalueRef<FnPtr<Generic>>,
    args: LvalueRef<Const<RandomAccessIterator<libc::c_char>>>,
) -> LvalueRef<libc::c_char> {
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    let args = (args.as_ptr() as *const RandomAccessIterator<libc::c_char>);
    {
        return LvalueRef ::bind ( & mut ( * ((( * f ) .spec::<fn(LvalueRef<Const<RandomAccessIterator<libc::c_char> >>,) -> LvalueRef<libc::c_char >>(1) .call ( LvalueRef ::bind ( args ) , ) ).as_ptr() as *mut libc::c_char ) ) ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_8(
    f: RvalueRef<FnPtr<Generic>>,
    args_1: LvalueRef<Const<RandomAccessIterator<i32>>>,
    args_2: LvalueRef<Const<RandomAccessIterator<libc::c_char>>>,
) -> std_tuple_int_ref__char_ref_ {
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    let args_1 = (args_1.as_ptr() as *const RandomAccessIterator<i32>);
    let args_2 = (args_2.as_ptr() as *const RandomAccessIterator<libc::c_char>);
    {
        return (*f)
            .spec::<fn(
                LvalueRef<Const<RandomAccessIterator<i32>>>,
                LvalueRef<Const<RandomAccessIterator<libc::c_char>>>,
            ) -> std_tuple_int_ref__char_ref_>(0)
            .call(LvalueRef::bind(args_1), LvalueRef::bind(args_2));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_9(
    f: LvalueRef<Const<std_ranges___access__Size>>,
    args: LvalueRef<Const<std_ranges_ref_view_std_vector_int__std_allocator_int___>>,
) -> u64 {
    let f = (f.as_ptr() as *const std_ranges___access__Size);
    let args = (args.as_ptr() as *const std_ranges_ref_view_std_vector_int__std_allocator_int___);
    {
        return ( std_ranges___access__Size :: operator_call_2_const_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(&raw const ( * f ) ) , LvalueRef ::bind ( args ) , ) as u64 ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_10(
    f: LvalueRef<Const<std_ranges___access__Size>>,
    args: LvalueRef<Const<std_ranges_ref_view_std_vector_char__std_allocator_char___>>,
) -> u64 {
    let f = (f.as_ptr() as *const std_ranges___access__Size);
    let args = (args.as_ptr() as *const std_ranges_ref_view_std_vector_char__std_allocator_char___);
    {
        return ( std_ranges___access__Size :: operator_call_2_const_class_std_ranges_ref_view_class_std_vector_char____ref ( LvalueRef::bind(&raw const ( * f ) ) , LvalueRef ::bind ( args ) , ) as u64 ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_11(
    f: RvalueRef<FnPtr<Generic>>,
    args_1: LvalueRef<Const<std_ranges_ref_view_std_vector_int__std_allocator_int___>>,
    args_2: LvalueRef<Const<std_ranges_ref_view_std_vector_char__std_allocator_char___>>,
) -> std_tuple_unsigned_long__unsigned_long_ {
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    let args_1 =
        (args_1.as_ptr() as *const std_ranges_ref_view_std_vector_int__std_allocator_int___);
    let args_2 =
        (args_2.as_ptr() as *const std_ranges_ref_view_std_vector_char__std_allocator_char___);
    {
        return (*f)
            .spec::<fn(
                LvalueRef<Const<std_ranges_ref_view_std_vector_int__std_allocator_int___>>,
                LvalueRef<Const<std_ranges_ref_view_std_vector_char__std_allocator_char___>>,
            ) -> std_tuple_unsigned_long__unsigned_long_>(0)
            .call(LvalueRef::bind(args_1), LvalueRef::bind(args_2));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_12(f: LvalueRef<std_identity>, args: LvalueRef<u64>) -> LvalueRef<u64> {
    let f = (f.as_ptr() as *mut std_identity);
    let args = (args.as_ptr() as *mut u64);
    {
        return LvalueRef::bind(
            &mut (*((std_identity::operator_call_1_unsigned_long_ref(
                LvalueRef::bind(&raw const (*f)),
                LvalueRef::bind(args),
            ))
            .as_ptr() as *mut u64)),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_13(
    f: LvalueRef<std_ranges_less>,
    args_1: LvalueRef<u64>,
    args_2: LvalueRef<u64>,
) -> bool {
    let f = (f.as_ptr() as *mut std_ranges_less);
    let args_1 = (args_1.as_ptr() as *mut u64);
    let args_2 = (args_2.as_ptr() as *mut u64);
    {
        return ({
            let _t_: *mut u64 = args_1;
            let _u_: *mut u64 = args_2;
            std_ranges_less::operator_call_1_unsigned_long_ref_unsigned_long_ref(
                LvalueRef::bind(&raw const (*f)),
                LvalueRef::bind(_t_),
                LvalueRef::bind(_u_),
            )
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_14(
    f: RvalueRef<FnPtr<Generic>>,
    args_1: RvalueRef<u64>,
    args_2: RvalueRef<u64>,
) -> u64 {
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    let args_1 = (args_1.as_ptr() as *mut u64);
    let args_2 = (args_2.as_ptr() as *mut u64);
    {
        return ({
            let _sizes_0: u64 = (*args_1);
            let _sizes_1: u64 = (*args_2);
            (*f).spec::<fn(u64, u64) -> u64>(0).call(_sizes_0, _sizes_1)
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_15(
    f: LvalueRef<FnPtr<Generic>>,
    args: LvalueRef<RandomAccessIterator<libc::c_char>>,
) {
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    let args = (args.as_ptr() as *mut RandomAccessIterator<libc::c_char>);
    {
        (*f).spec::<fn(LvalueRef<RandomAccessIterator<libc::c_char>>)>(0)
            .call(LvalueRef::bind(args));
        return;
    }
}
pub unsafe fn __invoke_16(
    f: LvalueRef<FnPtr<Generic>>,
    args: LvalueRef<RandomAccessIterator<i32>>,
) {
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    let args = (args.as_ptr() as *mut RandomAccessIterator<i32>);
    {
        (*f).spec::<fn(LvalueRef<RandomAccessIterator<i32>>)>(1)
            .call(LvalueRef::bind(args));
        return;
    }
}
pub unsafe fn __invoke_17(
    f: RvalueRef<FnPtr<Generic>>,
    args_1: LvalueRef<RandomAccessIterator<i32>>,
    args_2: LvalueRef<RandomAccessIterator<libc::c_char>>,
) {
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    let args_1 = (args_1.as_ptr() as *mut RandomAccessIterator<i32>);
    let args_2 = (args_2.as_ptr() as *mut RandomAccessIterator<libc::c_char>);
    {
        ( * f ) .spec::<fn(LvalueRef<RandomAccessIterator<i32> >,LvalueRef<RandomAccessIterator<libc::c_char> >,)>(0) .call ( LvalueRef ::bind ( args_1 ) , LvalueRef ::bind ( args_2 ) , ) ;
        return;
    }
}
pub unsafe fn __invoke_18(
    f: LvalueRef<FnPtr<Generic>>,
    args: LvalueRef<RandomAccessIterator<libc::c_char>>,
) {
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    let args = (args.as_ptr() as *mut RandomAccessIterator<libc::c_char>);
    {
        (*f).spec::<fn(LvalueRef<RandomAccessIterator<libc::c_char>>)>(0)
            .call(LvalueRef::bind(args));
        return;
    }
}
pub unsafe fn __invoke_19(
    f: LvalueRef<FnPtr<Generic>>,
    args: LvalueRef<RandomAccessIterator<i32>>,
) {
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    let args = (args.as_ptr() as *mut RandomAccessIterator<i32>);
    {
        (*f).spec::<fn(LvalueRef<RandomAccessIterator<i32>>)>(1)
            .call(LvalueRef::bind(args));
        return;
    }
}
pub unsafe fn __invoke_20(
    f: RvalueRef<FnPtr<Generic>>,
    args_1: LvalueRef<RandomAccessIterator<i32>>,
    args_2: LvalueRef<RandomAccessIterator<libc::c_char>>,
) {
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    let args_1 = (args_1.as_ptr() as *mut RandomAccessIterator<i32>);
    let args_2 = (args_2.as_ptr() as *mut RandomAccessIterator<libc::c_char>);
    {
        ( * f ) .spec::<fn(LvalueRef<RandomAccessIterator<i32> >,LvalueRef<RandomAccessIterator<libc::c_char> >,)>(0) .call ( LvalueRef ::bind ( args_1 ) , LvalueRef ::bind ( args_2 ) , ) ;
        return;
    }
}
pub unsafe fn __invoke_21(
    f: LvalueRef<FnPtr<Generic>>,
    args: LvalueRef<Const<RandomAccessIterator<i32>>>,
) -> LvalueRef<i32> {
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    let args = (args.as_ptr() as *const RandomAccessIterator<i32>);
    {
        return LvalueRef::bind(
            &mut (*(((*f)
                .spec::<fn(LvalueRef<Const<RandomAccessIterator<i32>>>) -> LvalueRef<i32>>(0)
                .call(LvalueRef::bind(args)))
            .as_ptr() as *mut i32)),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_22(
    f: RvalueRef<FnPtr<Generic>>,
    args_1: LvalueRef<Const<RandomAccessIterator<i32>>>,
    args_2: LvalueRef<Const<RandomAccessIterator<i32>>>,
) -> std_tuple_int_ref__int_ref_ {
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    let args_1 = (args_1.as_ptr() as *const RandomAccessIterator<i32>);
    let args_2 = (args_2.as_ptr() as *const RandomAccessIterator<i32>);
    {
        return ({
            let _elts__0: *const RandomAccessIterator<i32> = args_1;
            let _elts__1: *const RandomAccessIterator<i32> = args_2;
            (*f).spec::<fn(
                LvalueRef<Const<RandomAccessIterator<i32>>>,
                LvalueRef<Const<RandomAccessIterator<i32>>>,
            ) -> std_tuple_int_ref__int_ref_>(0)
                .call(LvalueRef::bind(_elts__0), LvalueRef::bind(_elts__1))
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_23(
    f: LvalueRef<FnPtr<Generic>>,
    args: LvalueRef<Const<RandomAccessIterator<i32>>>,
) -> LvalueRef<i32> {
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    let args = (args.as_ptr() as *const RandomAccessIterator<i32>);
    {
        return LvalueRef::bind(
            &mut (*(((*f)
                .spec::<fn(LvalueRef<Const<RandomAccessIterator<i32>>>) -> LvalueRef<i32>>(0)
                .call(LvalueRef::bind(args)))
            .as_ptr() as *mut i32)),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_24(
    f: LvalueRef<FnPtr<Generic>>,
    args: LvalueRef<Const<RandomAccessIterator<libc::c_char>>>,
) -> LvalueRef<libc::c_char> {
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    let args = (args.as_ptr() as *const RandomAccessIterator<libc::c_char>);
    {
        return LvalueRef ::bind ( & mut ( * ((( * f ) .spec::<fn(LvalueRef<Const<RandomAccessIterator<libc::c_char> >>,) -> LvalueRef<libc::c_char >>(1) .call ( LvalueRef ::bind ( args ) , ) ).as_ptr() as *mut libc::c_char ) ) ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_25(
    f: RvalueRef<FnPtr<Generic>>,
    args_1: LvalueRef<Const<RandomAccessIterator<i32>>>,
    args_2: LvalueRef<Const<RandomAccessIterator<libc::c_char>>>,
) -> std_tuple_int_ref__char_ref_ {
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    let args_1 = (args_1.as_ptr() as *const RandomAccessIterator<i32>);
    let args_2 = (args_2.as_ptr() as *const RandomAccessIterator<libc::c_char>);
    {
        return (*f)
            .spec::<fn(
                LvalueRef<Const<RandomAccessIterator<i32>>>,
                LvalueRef<Const<RandomAccessIterator<libc::c_char>>>,
            ) -> std_tuple_int_ref__char_ref_>(0)
            .call(LvalueRef::bind(args_1), LvalueRef::bind(args_2));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_26(f: LvalueRef<std_identity>, args: LvalueRef<i32>) -> LvalueRef<i32> {
    let f = (f.as_ptr() as *mut std_identity);
    let args = (args.as_ptr() as *mut i32);
    {
        return LvalueRef::bind(
            &mut (*((std_identity::operator_call_1_int_ref(
                LvalueRef::bind(&raw const (*f)),
                LvalueRef::bind(args),
            ))
            .as_ptr() as *mut i32)),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_27(
    f: LvalueRef<FnPtr<Generic>>,
    args_1: LvalueRef<i32>,
    args_2: LvalueRef<i32>,
) -> bool {
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    let args_1 = (args_1.as_ptr() as *mut i32);
    let args_2 = (args_2.as_ptr() as *mut i32);
    {
        return ({
            let _x_: *mut i32 = args_1;
            let _y_: *mut i32 = args_2;
            (*f).spec::<fn(LvalueRef<i32>, LvalueRef<i32>) -> bool>(0)
                .call(LvalueRef::bind(_x_), LvalueRef::bind(_y_))
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_28(
    f: LvalueRef<Const<std_ranges___imove__IterMove>>,
    args: LvalueRef<Const<RandomAccessIterator<i32>>>,
) -> RvalueRef<i32> {
    let f = (f.as_ptr() as *const std_ranges___imove__IterMove);
    let args = (args.as_ptr() as *const RandomAccessIterator<i32>);
    {
        return RvalueRef ::bind ( & mut ( * ((std_ranges___imove__IterMove :: operator_call_2_const_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____ref ( LvalueRef::bind(&raw const ( * f ) ) , LvalueRef ::bind ( args ) , ) ).as_ptr() as *mut i32 ) ) ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_29(
    f: LvalueRef<Const<std_ranges___imove__IterMove>>,
    args: LvalueRef<Const<RandomAccessIterator<libc::c_char>>>,
) -> RvalueRef<libc::c_char> {
    let f = (f.as_ptr() as *const std_ranges___imove__IterMove);
    let args = (args.as_ptr() as *const RandomAccessIterator<libc::c_char>);
    {
        return RvalueRef ::bind ( & mut ( * ((std_ranges___imove__IterMove :: operator_call_2_const_class___gnu_cxx___normal_iterator_char_ptr__class_std_vector_char____ref ( LvalueRef::bind(&raw const ( * f ) ) , LvalueRef ::bind ( args ) , ) ).as_ptr() as *mut libc::c_char ) ) ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_30(
    f: RvalueRef<FnPtr<Generic>>,
    args_1: LvalueRef<Const<RandomAccessIterator<i32>>>,
    args_2: LvalueRef<Const<RandomAccessIterator<libc::c_char>>>,
) -> std_tuple_int_refref__char_refref_ {
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    let args_1 = (args_1.as_ptr() as *const RandomAccessIterator<i32>);
    let args_2 = (args_2.as_ptr() as *const RandomAccessIterator<libc::c_char>);
    {
        return (*f)
            .spec::<fn(
                LvalueRef<Const<RandomAccessIterator<i32>>>,
                LvalueRef<Const<RandomAccessIterator<libc::c_char>>>,
            ) -> std_tuple_int_refref__char_refref_>(0)
            .call(LvalueRef::bind(args_1), LvalueRef::bind(args_2));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_31(
    f: LvalueRef<FnPtr<fn(i32, libc::c_char) -> i32>>,
    args_1: LvalueRef<i32>,
    args_2: LvalueRef<libc::c_char>,
) -> i32 {
    let f = (f.as_ptr() as *mut FnPtr<fn(i32, libc::c_char) -> i32>);
    let args_1 = (args_1.as_ptr() as *mut i32);
    let args_2 = (args_2.as_ptr() as *mut libc::c_char);
    {
        return (*f).call((*args_1), (*args_2));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_32(
    f: RvalueRef<FnPtr<Generic>>,
    args_1: LvalueRef<Const<RandomAccessIterator<i32>>>,
    args_2: LvalueRef<Const<RandomAccessIterator<libc::c_char>>>,
) -> i32 {
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    let args_1 = (args_1.as_ptr() as *const RandomAccessIterator<i32>);
    let args_2 = (args_2.as_ptr() as *const RandomAccessIterator<libc::c_char>);
    {
        return (*f)
            .spec::<fn(
                LvalueRef<Const<RandomAccessIterator<i32>>>,
                LvalueRef<Const<RandomAccessIterator<libc::c_char>>>,
            ) -> i32>(0)
            .call(LvalueRef::bind(args_1), LvalueRef::bind(args_2));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_33(
    f: LvalueRef<FnPtr<fn(i32, i32) -> i32>>,
    args_1: LvalueRef<i32>,
    args_2: LvalueRef<i32>,
) -> i32 {
    let f = (f.as_ptr() as *mut FnPtr<fn(i32, i32) -> i32>);
    let args_1 = (args_1.as_ptr() as *mut i32);
    let args_2 = (args_2.as_ptr() as *mut i32);
    {
        return ({
            let _x: i32 = (*args_1);
            let _y: i32 = (*args_2);
            (*f).call(_x, _y)
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_34(
    f: RvalueRef<FnPtr<Generic>>,
    args_1: LvalueRef<Const<RandomAccessIterator<i32>>>,
    args_2: LvalueRef<Const<RandomAccessIterator<i32>>>,
) -> i32 {
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    let args_1 = (args_1.as_ptr() as *const RandomAccessIterator<i32>);
    let args_2 = (args_2.as_ptr() as *const RandomAccessIterator<i32>);
    {
        return ({
            let _iters__0: *const RandomAccessIterator<i32> = args_1;
            let _iters__1: *const RandomAccessIterator<i32> = args_2;
            (*f).spec::<fn(
                LvalueRef<Const<RandomAccessIterator<i32>>>,
                LvalueRef<Const<RandomAccessIterator<i32>>>,
            ) -> i32>(0)
                .call(LvalueRef::bind(_iters__0), LvalueRef::bind(_iters__1))
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_35(
    f: LvalueRef<FnPtr<Generic>>,
    args: LvalueRef<Const<RandomAccessIterator<i32>>>,
) -> LvalueRef<i32> {
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    let args = (args.as_ptr() as *const RandomAccessIterator<i32>);
    {
        return LvalueRef::bind(
            &mut (*(((*f)
                .spec::<fn(LvalueRef<Const<RandomAccessIterator<i32>>>) -> LvalueRef<i32>>(0)
                .call(LvalueRef::bind(args)))
            .as_ptr() as *mut i32)),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_36(
    f: LvalueRef<FnPtr<Generic>>,
    args: LvalueRef<Const<RandomAccessIterator<libc::c_char>>>,
) -> LvalueRef<libc::c_char> {
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    let args = (args.as_ptr() as *const RandomAccessIterator<libc::c_char>);
    {
        return LvalueRef ::bind ( & mut ( * ((( * f ) .spec::<fn(LvalueRef<Const<RandomAccessIterator<libc::c_char> >>,) -> LvalueRef<libc::c_char >>(1) .call ( LvalueRef ::bind ( args ) , ) ).as_ptr() as *mut libc::c_char ) ) ) ;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_37(
    f: RvalueRef<FnPtr<Generic>>,
    args_1: LvalueRef<Const<RandomAccessIterator<i32>>>,
    args_2: LvalueRef<Const<RandomAccessIterator<libc::c_char>>>,
) -> std_tuple_int_ref__char_ref_ {
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    let args_1 = (args_1.as_ptr() as *const RandomAccessIterator<i32>);
    let args_2 = (args_2.as_ptr() as *const RandomAccessIterator<libc::c_char>);
    {
        return (*f)
            .spec::<fn(
                LvalueRef<Const<RandomAccessIterator<i32>>>,
                LvalueRef<Const<RandomAccessIterator<libc::c_char>>>,
            ) -> std_tuple_int_ref__char_ref_>(0)
            .call(LvalueRef::bind(args_1), LvalueRef::bind(args_2));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_38(
    f: LvalueRef<Const<FnPtr<fn(i32, libc::c_char) -> i32>>>,
    args_1: LvalueRef<i32>,
    args_2: LvalueRef<libc::c_char>,
) -> i32 {
    let f = (f.as_ptr() as *const FnPtr<fn(i32, libc::c_char) -> i32>);
    let args_1 = (args_1.as_ptr() as *mut i32);
    let args_2 = (args_2.as_ptr() as *mut libc::c_char);
    {
        return (*f).call((*args_1), (*args_2));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_39(
    f: RvalueRef<FnPtr<Generic>>,
    args_1: LvalueRef<Const<RandomAccessIterator<i32>>>,
    args_2: LvalueRef<Const<RandomAccessIterator<libc::c_char>>>,
) -> i32 {
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    let args_1 = (args_1.as_ptr() as *const RandomAccessIterator<i32>);
    let args_2 = (args_2.as_ptr() as *const RandomAccessIterator<libc::c_char>);
    {
        return (*f)
            .spec::<fn(
                LvalueRef<Const<RandomAccessIterator<i32>>>,
                LvalueRef<Const<RandomAccessIterator<libc::c_char>>>,
            ) -> i32>(0)
            .call(LvalueRef::bind(args_1), LvalueRef::bind(args_2));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_40(
    f: LvalueRef<FnPtr<Generic>>,
    args: LvalueRef<Const<RandomAccessIterator<i32>>>,
) -> LvalueRef<i32> {
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    let args = (args.as_ptr() as *const RandomAccessIterator<i32>);
    {
        return LvalueRef::bind(
            &mut (*(((*f)
                .spec::<fn(LvalueRef<Const<RandomAccessIterator<i32>>>) -> LvalueRef<i32>>(0)
                .call(LvalueRef::bind(args)))
            .as_ptr() as *mut i32)),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_41(
    f: RvalueRef<FnPtr<Generic>>,
    args_1: LvalueRef<Const<RandomAccessIterator<i32>>>,
    args_2: LvalueRef<Const<RandomAccessIterator<i32>>>,
) -> std_tuple_int_ref__int_ref_ {
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    let args_1 = (args_1.as_ptr() as *const RandomAccessIterator<i32>);
    let args_2 = (args_2.as_ptr() as *const RandomAccessIterator<i32>);
    {
        return ({
            let _elts__0: *const RandomAccessIterator<i32> = args_1;
            let _elts__1: *const RandomAccessIterator<i32> = args_2;
            (*f).spec::<fn(
                LvalueRef<Const<RandomAccessIterator<i32>>>,
                LvalueRef<Const<RandomAccessIterator<i32>>>,
            ) -> std_tuple_int_ref__int_ref_>(0)
                .call(LvalueRef::bind(_elts__0), LvalueRef::bind(_elts__1))
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_42(
    f: LvalueRef<Const<FnPtr<fn(i32, i32) -> i32>>>,
    args_1: LvalueRef<i32>,
    args_2: LvalueRef<i32>,
) -> i32 {
    let f = (f.as_ptr() as *const FnPtr<fn(i32, i32) -> i32>);
    let args_1 = (args_1.as_ptr() as *mut i32);
    let args_2 = (args_2.as_ptr() as *mut i32);
    {
        return ({
            let _x: i32 = (*args_1);
            let _y: i32 = (*args_2);
            (*f).call(_x, _y)
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __invoke_43(
    f: RvalueRef<FnPtr<Generic>>,
    args_1: LvalueRef<Const<RandomAccessIterator<i32>>>,
    args_2: LvalueRef<Const<RandomAccessIterator<i32>>>,
) -> i32 {
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    let args_1 = (args_1.as_ptr() as *const RandomAccessIterator<i32>);
    let args_2 = (args_2.as_ptr() as *const RandomAccessIterator<i32>);
    {
        return ({
            let _iters__0: *const RandomAccessIterator<i32> = args_1;
            let _iters__1: *const RandomAccessIterator<i32> = args_2;
            (*f).spec::<fn(
                LvalueRef<Const<RandomAccessIterator<i32>>>,
                LvalueRef<Const<RandomAccessIterator<i32>>>,
            ) -> i32>(0)
                .call(LvalueRef::bind(_iters__0), LvalueRef::bind(_iters__1))
        });
    }
    panic!("ub: non-void function does not return a value")
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_allocator_arg_t {
    __empty: u8,
}
impl std___cpp2rust_tuple_elements_0__std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ { pub unsafe fn constructor_2_1(this: *mut Self, mut tag: std___cpp2rust_elements_tag , first: RvalueRef<std_ranges_ref_view_std_vector_int__std_allocator_int___ >, rest: RvalueRef<std_ranges_ref_view_std_vector_char__std_allocator_char___ >, ) { let first = (first.as_ptr() as *mut std_ranges_ref_view_std_vector_int__std_allocator_int___ ); let rest = (rest.as_ptr() as *mut std_ranges_ref_view_std_vector_char__std_allocator_char___ ); std___cpp2rust_tuple_elements_1__std_ranges_ref_view_std_vector_char__std_allocator_char____::constructor_2_1(&raw mut (*this).__base, tag , RvalueRef::bind(rest )) ;
(&raw mut (*this).element).write(( * first ) ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_0__std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ { pub __base : std___cpp2rust_tuple_elements_1__std_ranges_ref_view_std_vector_char__std_allocator_char____ , pub element : std_ranges_ref_view_std_vector_int__std_allocator_int___ , }
impl Upcast<std___cpp2rust_tuple_elements_1__std_ranges_ref_view_std_vector_char__std_allocator_char____> for std___cpp2rust_tuple_elements_0__std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ { unsafe fn upcast(__p: *mut std___cpp2rust_tuple_elements_0__std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ ) -> *mut std___cpp2rust_tuple_elements_1__std_ranges_ref_view_std_vector_char__std_allocator_char____  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_1__std_ranges_ref_view_std_vector_char__std_allocator_char____ ) } }
impl Downcast<std___cpp2rust_tuple_elements_0__std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____> for std___cpp2rust_tuple_elements_1__std_ranges_ref_view_std_vector_char__std_allocator_char____ { unsafe fn downcast(__p: *mut std___cpp2rust_tuple_elements_1__std_ranges_ref_view_std_vector_char__std_allocator_char____ ) -> *mut std___cpp2rust_tuple_elements_0__std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____  { (derived_ptr!(__p, std___cpp2rust_tuple_elements_0__std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____, __base) as *mut std___cpp2rust_tuple_elements_0__std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ ) } }
impl Upcast<std___cpp2rust_tuple_elements_2_> for std___cpp2rust_tuple_elements_0__std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ { unsafe fn upcast(__p: *mut std___cpp2rust_tuple_elements_0__std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ ) -> *mut std___cpp2rust_tuple_elements_2_  { (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_tuple_elements_2_ ) } }
impl Downcast<std___cpp2rust_tuple_elements_0__std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____> for std___cpp2rust_tuple_elements_2_ { unsafe fn downcast(__p: *mut std___cpp2rust_tuple_elements_2_ ) -> *mut std___cpp2rust_tuple_elements_0__std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____  { (derived_ptr!(__p, std___cpp2rust_tuple_elements_0__std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____, __base.__base) as *mut std___cpp2rust_tuple_elements_0__std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ ) } }
impl std___cpp2rust_tuple_elements_0__std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ { }
impl std___cpp2rust_tuple_elements_1__std_ranges_ref_view_std_vector_char__std_allocator_char____ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<std_ranges_ref_view_std_vector_char__std_allocator_char___>,
    ) {
        let first =
            (first.as_ptr() as *mut std_ranges_ref_view_std_vector_char__std_allocator_char___);
        (&raw mut (*this).__base).write(<std___cpp2rust_tuple_elements_2_>::default());
        (&raw mut (*this).element).write((*first));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_1__std_ranges_ref_view_std_vector_char__std_allocator_char____
{
    pub __base: std___cpp2rust_tuple_elements_2_,
    pub element: std_ranges_ref_view_std_vector_char__std_allocator_char___,
}
impl Upcast<std___cpp2rust_tuple_elements_2_>
    for std___cpp2rust_tuple_elements_1__std_ranges_ref_view_std_vector_char__std_allocator_char____
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_1__std_ranges_ref_view_std_vector_char__std_allocator_char____,
    ) -> *mut std___cpp2rust_tuple_elements_2_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_2_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__std_ranges_ref_view_std_vector_char__std_allocator_char____> for std___cpp2rust_tuple_elements_2_ { unsafe fn downcast(__p: *mut std___cpp2rust_tuple_elements_2_ ) -> *mut std___cpp2rust_tuple_elements_1__std_ranges_ref_view_std_vector_char__std_allocator_char____  { (derived_ptr!(__p, std___cpp2rust_tuple_elements_1__std_ranges_ref_view_std_vector_char__std_allocator_char____, __base) as *mut std___cpp2rust_tuple_elements_1__std_ranges_ref_view_std_vector_char__std_allocator_char____ ) } }
impl std___cpp2rust_tuple_elements_1__std_ranges_ref_view_std_vector_char__std_allocator_char____ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_2_ {
    __empty: u8,
}
impl std___cpp2rust_tuple_elements_2_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tuple_elements_2_ {
    fn default() -> Self {
        unsafe { std___cpp2rust_tuple_elements_2_ { __empty: 0 } }
    }
}
impl std___cpp2rust_tuple_elements_0____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ { pub unsafe fn constructor_2_1(this: *mut Self, mut tag: std___cpp2rust_elements_tag , first: RvalueRef<RandomAccessIterator<i32> >, rest: RvalueRef<RandomAccessIterator<libc::c_char> >, ) { let first = (first.as_ptr() as *mut RandomAccessIterator<i32> ); let rest = (rest.as_ptr() as *mut RandomAccessIterator<libc::c_char> ); std___cpp2rust_tuple_elements_1____gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____::constructor_2_1(&raw mut (*this).__base, tag , RvalueRef::bind(rest )) ;
Constructor::construct((&raw mut (*this).element), ((first ).bind_rvalue(),)) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_0____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ { pub __base : std___cpp2rust_tuple_elements_1____gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ , pub element : RandomAccessIterator<i32> , }
impl Upcast<std___cpp2rust_tuple_elements_1____gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____> for std___cpp2rust_tuple_elements_0____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ { unsafe fn upcast(__p: *mut std___cpp2rust_tuple_elements_0____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ ) -> *mut std___cpp2rust_tuple_elements_1____gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_1____gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ ) } }
impl Downcast<std___cpp2rust_tuple_elements_0____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____> for std___cpp2rust_tuple_elements_1____gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ { unsafe fn downcast(__p: *mut std___cpp2rust_tuple_elements_1____gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ ) -> *mut std___cpp2rust_tuple_elements_0____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____  { (derived_ptr!(__p, std___cpp2rust_tuple_elements_0____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____, __base) as *mut std___cpp2rust_tuple_elements_0____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ ) } }
impl Upcast<std___cpp2rust_tuple_elements_2_> for std___cpp2rust_tuple_elements_0____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ { unsafe fn upcast(__p: *mut std___cpp2rust_tuple_elements_0____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ ) -> *mut std___cpp2rust_tuple_elements_2_  { (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_tuple_elements_2_ ) } }
impl Downcast<std___cpp2rust_tuple_elements_0____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____> for std___cpp2rust_tuple_elements_2_ { unsafe fn downcast(__p: *mut std___cpp2rust_tuple_elements_2_ ) -> *mut std___cpp2rust_tuple_elements_0____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____  { (derived_ptr!(__p, std___cpp2rust_tuple_elements_0____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____, __base.__base) as *mut std___cpp2rust_tuple_elements_0____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ ) } }
impl std___cpp2rust_tuple_elements_0____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ { pub unsafe fn constructor_1(this: *mut Self, ) { std___cpp2rust_tuple_elements_1____gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____::constructor_1(&raw mut (*this).__base) ;
(&raw mut (*this).element).write(RandomAccessIterator::default() ); } }
impl std___cpp2rust_tuple_elements_1____gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ { pub unsafe fn constructor_2_1(this: *mut Self, mut _a0: std___cpp2rust_elements_tag , first: RvalueRef<RandomAccessIterator<libc::c_char> >, ) { let first = (first.as_ptr() as *mut RandomAccessIterator<libc::c_char> ); (&raw mut (*this).__base).write(<std___cpp2rust_tuple_elements_2_ >::default() ); Constructor::construct((&raw mut (*this).element), ((first ).bind_rvalue(),)) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_1____gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____
{
    pub __base: std___cpp2rust_tuple_elements_2_,
    pub element: RandomAccessIterator<libc::c_char>,
}
impl Upcast<std___cpp2rust_tuple_elements_2_> for std___cpp2rust_tuple_elements_1____gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ { unsafe fn upcast(__p: *mut std___cpp2rust_tuple_elements_1____gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ ) -> *mut std___cpp2rust_tuple_elements_2_  { (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_2_ ) } }
impl Downcast<std___cpp2rust_tuple_elements_1____gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____> for std___cpp2rust_tuple_elements_2_ { unsafe fn downcast(__p: *mut std___cpp2rust_tuple_elements_2_ ) -> *mut std___cpp2rust_tuple_elements_1____gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____  { (derived_ptr!(__p, std___cpp2rust_tuple_elements_1____gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____, __base) as *mut std___cpp2rust_tuple_elements_1____gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ ) } }
impl std___cpp2rust_tuple_elements_1____gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).__base).write(<std___cpp2rust_tuple_elements_2_ >::default() ); (&raw mut (*this).element).write(RandomAccessIterator::default() ); } }
impl std___cpp2rust_tuple_elements_0__int_ref__char_ref_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: LvalueRef<i32>,
        rest: LvalueRef<libc::c_char>,
    ) {
        let first = (first.as_ptr() as *mut i32);
        let rest = (rest.as_ptr() as *mut libc::c_char);
        std___cpp2rust_tuple_elements_1__char_ref_::constructor_2_1(
            &raw mut (*this).__base,
            tag,
            LvalueRef::bind(rest),
        );
        (&raw mut (*this).element).write(first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_0__int_ref__char_ref_ {
    pub __base: std___cpp2rust_tuple_elements_1__char_ref_,
    pub element: *mut i32,
}
impl Upcast<std___cpp2rust_tuple_elements_1__char_ref_>
    for std___cpp2rust_tuple_elements_0__int_ref__char_ref_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__int_ref__char_ref_,
    ) -> *mut std___cpp2rust_tuple_elements_1__char_ref_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_1__char_ref_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int_ref__char_ref_>
    for std___cpp2rust_tuple_elements_1__char_ref_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_1__char_ref_,
    ) -> *mut std___cpp2rust_tuple_elements_0__int_ref__char_ref_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_0__int_ref__char_ref_,
            __base
        ) as *mut std___cpp2rust_tuple_elements_0__int_ref__char_ref_)
    }
}
impl Upcast<std___cpp2rust_tuple_elements_2_>
    for std___cpp2rust_tuple_elements_0__int_ref__char_ref_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__int_ref__char_ref_,
    ) -> *mut std___cpp2rust_tuple_elements_2_ {
        (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_tuple_elements_2_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int_ref__char_ref_>
    for std___cpp2rust_tuple_elements_2_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_2_,
    ) -> *mut std___cpp2rust_tuple_elements_0__int_ref__char_ref_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_0__int_ref__char_ref_,
            __base.__base
        ) as *mut std___cpp2rust_tuple_elements_0__int_ref__char_ref_)
    }
}
impl std___cpp2rust_tuple_elements_0__int_ref__char_ref_ {}
impl std___cpp2rust_tuple_elements_1__char_ref_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: LvalueRef<libc::c_char>,
    ) {
        let first = (first.as_ptr() as *mut libc::c_char);
        (&raw mut (*this).__base).write(<std___cpp2rust_tuple_elements_2_>::default());
        (&raw mut (*this).element).write(first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_1__char_ref_ {
    pub __base: std___cpp2rust_tuple_elements_2_,
    pub element: *mut libc::c_char,
}
impl Upcast<std___cpp2rust_tuple_elements_2_> for std___cpp2rust_tuple_elements_1__char_ref_ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_1__char_ref_,
    ) -> *mut std___cpp2rust_tuple_elements_2_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_2_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__char_ref_> for std___cpp2rust_tuple_elements_2_ {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_2_,
    ) -> *mut std___cpp2rust_tuple_elements_1__char_ref_ {
        (derived_ptr!(__p, std___cpp2rust_tuple_elements_1__char_ref_, __base)
            as *mut std___cpp2rust_tuple_elements_1__char_ref_)
    }
}
impl std___cpp2rust_tuple_elements_1__char_ref_ {}
impl std___cpp2rust_tuple_elements_0__unsigned_long__unsigned_long_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<u64>,
        rest: RvalueRef<u64>,
    ) {
        let first = (first.as_ptr() as *mut u64);
        let rest = (rest.as_ptr() as *mut u64);
        std___cpp2rust_tuple_elements_1__unsigned_long_::constructor_2_1(
            &raw mut (*this).__base,
            tag,
            RvalueRef::bind(rest),
        );
        (&raw mut (*this).element).write((*first));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_0__unsigned_long__unsigned_long_ {
    pub __base: std___cpp2rust_tuple_elements_1__unsigned_long_,
    pub element: u64,
}
impl Upcast<std___cpp2rust_tuple_elements_1__unsigned_long_>
    for std___cpp2rust_tuple_elements_0__unsigned_long__unsigned_long_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__unsigned_long__unsigned_long_,
    ) -> *mut std___cpp2rust_tuple_elements_1__unsigned_long_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_1__unsigned_long_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__unsigned_long__unsigned_long_>
    for std___cpp2rust_tuple_elements_1__unsigned_long_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_1__unsigned_long_,
    ) -> *mut std___cpp2rust_tuple_elements_0__unsigned_long__unsigned_long_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_0__unsigned_long__unsigned_long_,
            __base
        ) as *mut std___cpp2rust_tuple_elements_0__unsigned_long__unsigned_long_)
    }
}
impl Upcast<std___cpp2rust_tuple_elements_2_>
    for std___cpp2rust_tuple_elements_0__unsigned_long__unsigned_long_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__unsigned_long__unsigned_long_,
    ) -> *mut std___cpp2rust_tuple_elements_2_ {
        (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_tuple_elements_2_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__unsigned_long__unsigned_long_>
    for std___cpp2rust_tuple_elements_2_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_2_,
    ) -> *mut std___cpp2rust_tuple_elements_0__unsigned_long__unsigned_long_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_0__unsigned_long__unsigned_long_,
            __base.__base
        ) as *mut std___cpp2rust_tuple_elements_0__unsigned_long__unsigned_long_)
    }
}
impl std___cpp2rust_tuple_elements_0__unsigned_long__unsigned_long_ {}
impl std___cpp2rust_tuple_elements_1__unsigned_long_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<u64>,
    ) {
        let first = (first.as_ptr() as *mut u64);
        (&raw mut (*this).__base).write(<std___cpp2rust_tuple_elements_2_>::default());
        (&raw mut (*this).element).write((*first));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_1__unsigned_long_ {
    pub __base: std___cpp2rust_tuple_elements_2_,
    pub element: u64,
}
impl Upcast<std___cpp2rust_tuple_elements_2_> for std___cpp2rust_tuple_elements_1__unsigned_long_ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_1__unsigned_long_,
    ) -> *mut std___cpp2rust_tuple_elements_2_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_2_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__unsigned_long_>
    for std___cpp2rust_tuple_elements_2_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_2_,
    ) -> *mut std___cpp2rust_tuple_elements_1__unsigned_long_ {
        (derived_ptr!(__p, std___cpp2rust_tuple_elements_1__unsigned_long_, __base)
            as *mut std___cpp2rust_tuple_elements_1__unsigned_long_)
    }
}
impl std___cpp2rust_tuple_elements_1__unsigned_long_ {}
impl std___cpp2rust_tuple_elements_0__long__int_ref_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: LvalueRef<Const<i64>>,
        rest: LvalueRef<i32>,
    ) {
        let first = (first.as_ptr() as *const i64);
        let rest = (rest.as_ptr() as *mut i32);
        std___cpp2rust_tuple_elements_1__int_ref_::constructor_2_1(
            &raw mut (*this).__base,
            tag,
            LvalueRef::bind(rest),
        );
        (&raw mut (*this).element).write((*first));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_0__long__int_ref_ {
    pub __base: std___cpp2rust_tuple_elements_1__int_ref_,
    pub element: i64,
}
impl Upcast<std___cpp2rust_tuple_elements_1__int_ref_>
    for std___cpp2rust_tuple_elements_0__long__int_ref_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__long__int_ref_,
    ) -> *mut std___cpp2rust_tuple_elements_1__int_ref_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_1__int_ref_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__long__int_ref_>
    for std___cpp2rust_tuple_elements_1__int_ref_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_1__int_ref_,
    ) -> *mut std___cpp2rust_tuple_elements_0__long__int_ref_ {
        (derived_ptr!(__p, std___cpp2rust_tuple_elements_0__long__int_ref_, __base)
            as *mut std___cpp2rust_tuple_elements_0__long__int_ref_)
    }
}
impl Upcast<std___cpp2rust_tuple_elements_2_> for std___cpp2rust_tuple_elements_0__long__int_ref_ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__long__int_ref_,
    ) -> *mut std___cpp2rust_tuple_elements_2_ {
        (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_tuple_elements_2_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__long__int_ref_>
    for std___cpp2rust_tuple_elements_2_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_2_,
    ) -> *mut std___cpp2rust_tuple_elements_0__long__int_ref_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_0__long__int_ref_,
            __base.__base
        ) as *mut std___cpp2rust_tuple_elements_0__long__int_ref_)
    }
}
impl std___cpp2rust_tuple_elements_0__long__int_ref_ {}
impl std___cpp2rust_tuple_elements_1__int_ref_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: LvalueRef<i32>,
    ) {
        let first = (first.as_ptr() as *mut i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_tuple_elements_2_>::default());
        (&raw mut (*this).element).write(first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_1__int_ref_ {
    pub __base: std___cpp2rust_tuple_elements_2_,
    pub element: *mut i32,
}
impl Upcast<std___cpp2rust_tuple_elements_2_> for std___cpp2rust_tuple_elements_1__int_ref_ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_1__int_ref_,
    ) -> *mut std___cpp2rust_tuple_elements_2_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_2_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__int_ref_> for std___cpp2rust_tuple_elements_2_ {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_2_,
    ) -> *mut std___cpp2rust_tuple_elements_1__int_ref_ {
        (derived_ptr!(__p, std___cpp2rust_tuple_elements_1__int_ref_, __base)
            as *mut std___cpp2rust_tuple_elements_1__int_ref_)
    }
}
impl std___cpp2rust_tuple_elements_1__int_ref_ {}
impl std___cpp2rust_tuple_elements_0__int_ref__int_ref_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: LvalueRef<i32>,
        rest: LvalueRef<i32>,
    ) {
        let first = (first.as_ptr() as *mut i32);
        let rest = (rest.as_ptr() as *mut i32);
        std___cpp2rust_tuple_elements_1__int_ref_::constructor_2_1(
            &raw mut (*this).__base,
            tag,
            LvalueRef::bind(rest),
        );
        (&raw mut (*this).element).write(first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_tuple_elements_0__int_ref__int_ref_ {
    pub __base: std___cpp2rust_tuple_elements_1__int_ref_,
    pub element: *mut i32,
}
impl Upcast<std___cpp2rust_tuple_elements_1__int_ref_>
    for std___cpp2rust_tuple_elements_0__int_ref__int_ref_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__int_ref__int_ref_,
    ) -> *mut std___cpp2rust_tuple_elements_1__int_ref_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_1__int_ref_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int_ref__int_ref_>
    for std___cpp2rust_tuple_elements_1__int_ref_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_1__int_ref_,
    ) -> *mut std___cpp2rust_tuple_elements_0__int_ref__int_ref_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_0__int_ref__int_ref_,
            __base
        ) as *mut std___cpp2rust_tuple_elements_0__int_ref__int_ref_)
    }
}
impl Upcast<std___cpp2rust_tuple_elements_2_>
    for std___cpp2rust_tuple_elements_0__int_ref__int_ref_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__int_ref__int_ref_,
    ) -> *mut std___cpp2rust_tuple_elements_2_ {
        (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_tuple_elements_2_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int_ref__int_ref_>
    for std___cpp2rust_tuple_elements_2_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_2_,
    ) -> *mut std___cpp2rust_tuple_elements_0__int_ref__int_ref_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_0__int_ref__int_ref_,
            __base.__base
        ) as *mut std___cpp2rust_tuple_elements_0__int_ref__int_ref_)
    }
}
impl std___cpp2rust_tuple_elements_0__int_ref__int_ref_ {}
impl std___cpp2rust_tuple_elements_0__int_refref__char_refref_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut tag: std___cpp2rust_elements_tag,
        first: RvalueRef<i32>,
        rest: RvalueRef<libc::c_char>,
    ) {
        let first = (first.as_ptr() as *mut i32);
        let rest = (rest.as_ptr() as *mut libc::c_char);
        std___cpp2rust_tuple_elements_1__char_refref_::constructor_2_1(
            &raw mut (*this).__base,
            tag,
            RvalueRef::bind(rest),
        );
        (&raw mut (*this).element).write(first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct std___cpp2rust_tuple_elements_0__int_refref__char_refref_ {
    pub __base: std___cpp2rust_tuple_elements_1__char_refref_,
    pub element: *mut i32,
}
impl Upcast<std___cpp2rust_tuple_elements_1__char_refref_>
    for std___cpp2rust_tuple_elements_0__int_refref__char_refref_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__int_refref__char_refref_,
    ) -> *mut std___cpp2rust_tuple_elements_1__char_refref_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_1__char_refref_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int_refref__char_refref_>
    for std___cpp2rust_tuple_elements_1__char_refref_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_1__char_refref_,
    ) -> *mut std___cpp2rust_tuple_elements_0__int_refref__char_refref_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_0__int_refref__char_refref_,
            __base
        ) as *mut std___cpp2rust_tuple_elements_0__int_refref__char_refref_)
    }
}
impl Upcast<std___cpp2rust_tuple_elements_2_>
    for std___cpp2rust_tuple_elements_0__int_refref__char_refref_
{
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_0__int_refref__char_refref_,
    ) -> *mut std___cpp2rust_tuple_elements_2_ {
        (base_ptr!(__p, __base.__base) as *mut std___cpp2rust_tuple_elements_2_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_0__int_refref__char_refref_>
    for std___cpp2rust_tuple_elements_2_
{
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_2_,
    ) -> *mut std___cpp2rust_tuple_elements_0__int_refref__char_refref_ {
        (derived_ptr!(
            __p,
            std___cpp2rust_tuple_elements_0__int_refref__char_refref_,
            __base.__base
        ) as *mut std___cpp2rust_tuple_elements_0__int_refref__char_refref_)
    }
}
impl std___cpp2rust_tuple_elements_0__int_refref__char_refref_ {
    pub unsafe fn constructor_7(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_0__int_refref__char_refref_>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_tuple_elements_0__int_refref__char_refref_);
        std___cpp2rust_tuple_elements_1__char_refref_::constructor_7(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).element).write((*_a0).element);
    }
}
impl std___cpp2rust_tuple_elements_1__char_refref_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        mut _a0: std___cpp2rust_elements_tag,
        first: RvalueRef<libc::c_char>,
    ) {
        let first = (first.as_ptr() as *mut libc::c_char);
        (&raw mut (*this).__base).write(<std___cpp2rust_tuple_elements_2_>::default());
        (&raw mut (*this).element).write(first);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct std___cpp2rust_tuple_elements_1__char_refref_ {
    pub __base: std___cpp2rust_tuple_elements_2_,
    pub element: *mut libc::c_char,
}
impl Upcast<std___cpp2rust_tuple_elements_2_> for std___cpp2rust_tuple_elements_1__char_refref_ {
    unsafe fn upcast(
        __p: *mut std___cpp2rust_tuple_elements_1__char_refref_,
    ) -> *mut std___cpp2rust_tuple_elements_2_ {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_tuple_elements_2_)
    }
}
impl Downcast<std___cpp2rust_tuple_elements_1__char_refref_> for std___cpp2rust_tuple_elements_2_ {
    unsafe fn downcast(
        __p: *mut std___cpp2rust_tuple_elements_2_,
    ) -> *mut std___cpp2rust_tuple_elements_1__char_refref_ {
        (derived_ptr!(__p, std___cpp2rust_tuple_elements_1__char_refref_, __base)
            as *mut std___cpp2rust_tuple_elements_1__char_refref_)
    }
}
impl std___cpp2rust_tuple_elements_1__char_refref_ {
    pub unsafe fn constructor_7(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_tuple_elements_1__char_refref_>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std___cpp2rust_tuple_elements_1__char_refref_);
        (&raw mut (*this).__base).write((*_a0).__base);
        (&raw mut (*this).element).write((*_a0).element);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_elements_tag {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_indices_0__1_ {
    __empty: u8,
}
pub static mut value_44: std::cell::LazyCell<usize> = std::cell::LazyCell::new(|| unsafe { 2 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_tuple_size_std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char_____
{
    __empty: u8,
}
pub unsafe fn __cpp2rust_element_45(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >,
) -> LvalueRef<RandomAccessIterator<i32>> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ );
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_46(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1____gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >,
) -> LvalueRef<RandomAccessIterator<libc::c_char>> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_1____gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ );
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_47(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__unsigned_long__unsigned_long_>,
) -> LvalueRef<u64> {
    let elements =
        (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__unsigned_long__unsigned_long_);
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_48(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__unsigned_long_>,
) -> LvalueRef<u64> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_1__unsigned_long_);
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_49(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int_ref__char_ref_>,
) -> LvalueRef<i32> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__int_ref__char_ref_);
    return LvalueRef::bind((*elements).element);
}
pub unsafe fn __cpp2rust_element_50(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__char_ref_>,
) -> LvalueRef<libc::c_char> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_1__char_ref_);
    return LvalueRef::bind((*elements).element);
}
pub unsafe fn __cpp2rust_element_51(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__long__int_ref_>,
) -> LvalueRef<i64> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__long__int_ref_);
    return LvalueRef::bind(&mut (*elements).element);
}
pub unsafe fn __cpp2rust_element_52(
    elements: LvalueRef<std___cpp2rust_tuple_elements_1__int_ref_>,
) -> LvalueRef<i32> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_1__int_ref_);
    return LvalueRef::bind((*elements).element);
}
pub unsafe fn __cpp2rust_element_53(
    elements: LvalueRef<std___cpp2rust_tuple_elements_0__int_ref__int_ref_>,
) -> LvalueRef<i32> {
    let elements = (elements.as_ptr() as *mut std___cpp2rust_tuple_elements_0__int_ref__int_ref_);
    return LvalueRef::bind((*elements).element);
}
pub unsafe fn __cpp2rust_element_54(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_0__std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ >>,
) -> LvalueRef<Const<std_ranges_ref_view_std_vector_int__std_allocator_int___>> {
    let elements = (elements.as_ptr() as *const std___cpp2rust_tuple_elements_0__std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ );
    return LvalueRef::bind(&(*elements).element);
}
pub unsafe fn __cpp2rust_element_55(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_1__std_ranges_ref_view_std_vector_char__std_allocator_char____ >>,
) -> LvalueRef<Const<std_ranges_ref_view_std_vector_char__std_allocator_char___>> {
    let elements = (elements.as_ptr() as *const std___cpp2rust_tuple_elements_1__std_ranges_ref_view_std_vector_char__std_allocator_char____ );
    return LvalueRef::bind(&(*elements).element);
}
pub unsafe fn __cpp2rust_element_56(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_0____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >>,
) -> LvalueRef<Const<RandomAccessIterator<i32>>> {
    let elements = (elements.as_ptr() as *const std___cpp2rust_tuple_elements_0____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ );
    return LvalueRef::bind(&(*elements).element);
}
pub unsafe fn __cpp2rust_element_57(
    elements: LvalueRef<Const<std___cpp2rust_tuple_elements_1____gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >>,
) -> LvalueRef<Const<RandomAccessIterator<libc::c_char>>> {
    let elements = (elements.as_ptr() as *const std___cpp2rust_tuple_elements_1____gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ );
    return LvalueRef::bind(&(*elements).element);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_tuple__ {
    __empty: u8,
}
impl std_tuple__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn swap(this: LvalueRef<Self>, _a0: LvalueRef<std_tuple__>) {
        let this = (this.as_ptr() as *mut std_tuple__);
        let _a0 = (_a0.as_ptr() as *mut std_tuple__);
    }
}
impl Default for std_tuple__ {
    fn default() -> Self {
        unsafe { std_tuple__ { __empty: 0 } }
    }
}
impl std_tuple_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ { pub unsafe fn constructor_3_1(this: *mut Self, values_0: RvalueRef<std_ranges_ref_view_std_vector_int__std_allocator_int___ >, values_1: RvalueRef<std_ranges_ref_view_std_vector_char__std_allocator_char___ >, ) { let values_0 = (values_0.as_ptr() as *mut std_ranges_ref_view_std_vector_int__std_allocator_int___ ); let values_1 = (values_1.as_ptr() as *mut std_ranges_ref_view_std_vector_char__std_allocator_char___ ); std___cpp2rust_tuple_elements_0__std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____::constructor_2_1(&raw mut (*this).__elements, <std___cpp2rust_elements_tag >::default() , RvalueRef::bind(values_0 ), RvalueRef::bind(values_1 )) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ { pub __elements : std___cpp2rust_tuple_elements_0__std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ , }
impl std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ { pub unsafe fn constructor_1_1(this: *mut Self, ) { std___cpp2rust_tuple_elements_0____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____::constructor_1(&raw mut (*this).__elements) ;
} }
impl std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ { pub unsafe fn constructor_3_2(this: *mut Self, values_0: RvalueRef<RandomAccessIterator<i32> >, values_1: RvalueRef<RandomAccessIterator<libc::c_char> >, ) { let values_0 = (values_0.as_ptr() as *mut RandomAccessIterator<i32> ); let values_1 = (values_1.as_ptr() as *mut RandomAccessIterator<libc::c_char> ); std___cpp2rust_tuple_elements_0____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____::constructor_2_1(&raw mut (*this).__elements, <std___cpp2rust_elements_tag >::default() , RvalueRef::bind(values_0 ), RvalueRef::bind(values_1 )) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ { pub __elements : std___cpp2rust_tuple_elements_0____gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ , }
impl std_tuple_int_ref__char_ref_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        values_0: LvalueRef<i32>,
        values_1: LvalueRef<libc::c_char>,
    ) {
        let values_0 = (values_0.as_ptr() as *mut i32);
        let values_1 = (values_1.as_ptr() as *mut libc::c_char);
        std___cpp2rust_tuple_elements_0__int_ref__char_ref_::constructor_2_1(
            &raw mut (*this).__elements,
            <std___cpp2rust_elements_tag>::default(),
            LvalueRef::bind(values_0),
            LvalueRef::bind(values_1),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_int_ref__char_ref_ {
    pub __elements: std___cpp2rust_tuple_elements_0__int_ref__char_ref_,
}
impl std_tuple_unsigned_long__unsigned_long_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        values_0: RvalueRef<u64>,
        values_1: RvalueRef<u64>,
    ) {
        let values_0 = (values_0.as_ptr() as *mut u64);
        let values_1 = (values_1.as_ptr() as *mut u64);
        std___cpp2rust_tuple_elements_0__unsigned_long__unsigned_long_::constructor_2_1(
            &raw mut (*this).__elements,
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind(values_0),
            RvalueRef::bind(values_1),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_unsigned_long__unsigned_long_ {
    pub __elements: std___cpp2rust_tuple_elements_0__unsigned_long__unsigned_long_,
}
impl std_tuple_long__int_ref_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        values_0: LvalueRef<Const<i64>>,
        values_1: LvalueRef<i32>,
    ) {
        let values_0 = (values_0.as_ptr() as *const i64);
        let values_1 = (values_1.as_ptr() as *mut i32);
        std___cpp2rust_tuple_elements_0__long__int_ref_::constructor_2_1(
            &raw mut (*this).__elements,
            <std___cpp2rust_elements_tag>::default(),
            LvalueRef::bind(values_0),
            LvalueRef::bind(values_1),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_long__int_ref_ {
    pub __elements: std___cpp2rust_tuple_elements_0__long__int_ref_,
}
impl std_tuple_int_ref__int_ref_ {
    pub unsafe fn constructor_2_1(
        this: *mut Self,
        values_0: LvalueRef<i32>,
        values_1: LvalueRef<i32>,
    ) {
        let values_0 = (values_0.as_ptr() as *mut i32);
        let values_1 = (values_1.as_ptr() as *mut i32);
        std___cpp2rust_tuple_elements_0__int_ref__int_ref_::constructor_2_1(
            &raw mut (*this).__elements,
            <std___cpp2rust_elements_tag>::default(),
            LvalueRef::bind(values_0),
            LvalueRef::bind(values_1),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_int_ref__int_ref_ {
    pub __elements: std___cpp2rust_tuple_elements_0__int_ref__int_ref_,
}
impl std_tuple_int_refref__char_refref_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        values_0: RvalueRef<i32>,
        values_1: RvalueRef<libc::c_char>,
    ) {
        let values_0 = (values_0.as_ptr() as *mut i32);
        let values_1 = (values_1.as_ptr() as *mut libc::c_char);
        std___cpp2rust_tuple_elements_0__int_refref__char_refref_::constructor_2_1(
            &raw mut (*this).__elements,
            <std___cpp2rust_elements_tag>::default(),
            RvalueRef::bind(values_0),
            RvalueRef::bind(values_1),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_int_refref__char_refref_ {
    pub __elements: std___cpp2rust_tuple_elements_0__int_refref__char_refref_,
}
impl std_tuple_int_refref__char_refref_ {
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<std_tuple_int_refref__char_refref_>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std_tuple_int_refref__char_refref_);
        std___cpp2rust_tuple_elements_0__int_refref__char_refref_::constructor_7(
            &raw mut (*this).__elements,
            RvalueRef::bind(&mut (*_a0).__elements),
        );
    }
}
pub unsafe fn get_58(
    t: LvalueRef<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >,
) -> LvalueRef<RandomAccessIterator<i32>> {
    let t = (t.as_ptr() as *mut std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ );
    return LvalueRef::bind(
        ((__cpp2rust_element_45(LvalueRef::bind(&mut (*t).__elements))).as_ptr()
            as *mut RandomAccessIterator<i32>),
    );
}
pub unsafe fn get_59(
    t: LvalueRef<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >,
) -> LvalueRef<RandomAccessIterator<libc::c_char>> {
    let t = (t.as_ptr() as *mut std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ );
    return LvalueRef::bind(
        ((__cpp2rust_element_46(LvalueRef::bind(&mut (*t).__elements.__base))).as_ptr()
            as *mut RandomAccessIterator<libc::c_char>),
    );
}
pub unsafe fn get_60(
    t: LvalueRef<Const<std_tuple_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ >>,
) -> LvalueRef<Const<std_ranges_ref_view_std_vector_int__std_allocator_int___>> {
    let t = (t.as_ptr() as *const std_tuple_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ );
    return LvalueRef::bind(
        ((__cpp2rust_element_54(LvalueRef::bind(&(*t).__elements))).as_ptr()
            as *const std_ranges_ref_view_std_vector_int__std_allocator_int___),
    );
}
pub unsafe fn get_61(
    t: LvalueRef<Const<std_tuple_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ >>,
) -> LvalueRef<Const<std_ranges_ref_view_std_vector_char__std_allocator_char___>> {
    let t = (t.as_ptr() as *const std_tuple_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ );
    return LvalueRef::bind(
        ((__cpp2rust_element_55(LvalueRef::bind(&(*t).__elements.__base))).as_ptr()
            as *const std_ranges_ref_view_std_vector_char__std_allocator_char___),
    );
}
pub unsafe fn get_62(
    t: LvalueRef<Const<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >>,
) -> LvalueRef<Const<RandomAccessIterator<i32>>> {
    let t = (t.as_ptr() as *const std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ );
    return LvalueRef::bind(
        ((__cpp2rust_element_56(LvalueRef::bind(&(*t).__elements))).as_ptr()
            as *const RandomAccessIterator<i32>),
    );
}
pub unsafe fn get_63(
    t: LvalueRef<Const<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >>,
) -> LvalueRef<Const<RandomAccessIterator<libc::c_char>>> {
    let t = (t.as_ptr() as *const std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ );
    return LvalueRef::bind(
        ((__cpp2rust_element_57(LvalueRef::bind(&(*t).__elements.__base))).as_ptr()
            as *const RandomAccessIterator<libc::c_char>),
    );
}
pub unsafe fn get_64(t: RvalueRef<std_tuple_unsigned_long__unsigned_long_>) -> RvalueRef<u64> {
    let t = (t.as_ptr() as *mut std_tuple_unsigned_long__unsigned_long_);
    return RvalueRef::bind(
        ((__cpp2rust_element_47(LvalueRef::bind(&mut (*t).__elements))).as_ptr() as *mut u64),
    );
}
pub unsafe fn get_65(t: RvalueRef<std_tuple_unsigned_long__unsigned_long_>) -> RvalueRef<u64> {
    let t = (t.as_ptr() as *mut std_tuple_unsigned_long__unsigned_long_);
    return RvalueRef::bind(
        ((__cpp2rust_element_48(LvalueRef::bind(&mut (*t).__elements.__base))).as_ptr()
            as *mut u64),
    );
}
pub unsafe fn get_66(t: RvalueRef<std_tuple_int_ref__char_ref_>) -> LvalueRef<i32> {
    let t = (t.as_ptr() as *mut std_tuple_int_ref__char_ref_);
    return LvalueRef::bind(
        ((__cpp2rust_element_49(LvalueRef::bind(&mut (*t).__elements))).as_ptr() as *mut i32),
    );
}
pub unsafe fn get_67(t: RvalueRef<std_tuple_int_ref__char_ref_>) -> LvalueRef<libc::c_char> {
    let t = (t.as_ptr() as *mut std_tuple_int_ref__char_ref_);
    return LvalueRef::bind(
        ((__cpp2rust_element_50(LvalueRef::bind(&mut (*t).__elements.__base))).as_ptr()
            as *mut libc::c_char),
    );
}
pub unsafe fn get_68(t: RvalueRef<std_tuple_long__int_ref_>) -> RvalueRef<i64> {
    let t = (t.as_ptr() as *mut std_tuple_long__int_ref_);
    return RvalueRef::bind(
        ((__cpp2rust_element_51(LvalueRef::bind(&mut (*t).__elements))).as_ptr() as *mut i64),
    );
}
pub unsafe fn get_69(t: RvalueRef<std_tuple_long__int_ref_>) -> LvalueRef<i32> {
    let t = (t.as_ptr() as *mut std_tuple_long__int_ref_);
    return LvalueRef::bind(
        ((__cpp2rust_element_52(LvalueRef::bind(&mut (*t).__elements.__base))).as_ptr()
            as *mut i32),
    );
}
pub unsafe fn get_70(t: RvalueRef<std_tuple_int_ref__int_ref_>) -> LvalueRef<i32> {
    let t = (t.as_ptr() as *mut std_tuple_int_ref__int_ref_);
    return LvalueRef::bind(
        ((__cpp2rust_element_53(LvalueRef::bind(&mut (*t).__elements))).as_ptr() as *mut i32),
    );
}
pub unsafe fn get_71(t: RvalueRef<std_tuple_int_ref__int_ref_>) -> LvalueRef<i32> {
    let t = (t.as_ptr() as *mut std_tuple_int_ref__int_ref_);
    return LvalueRef::bind(
        ((__cpp2rust_element_52(LvalueRef::bind(&mut (*t).__elements.__base))).as_ptr()
            as *mut i32),
    );
}pub unsafe fn __cpp2rust_apply_72 ( f: RvalueRef<FnPtr<Generic> >, t: LvalueRef<Const<std_tuple_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ >>, mut _a2 : std___cpp2rust_indices_0__1_ , ) -> std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____{
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    let t = (t.as_ptr() as *const std_tuple_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ );
    return ({
        let _args_1: *const std_ranges_ref_view_std_vector_int__std_allocator_int___ =
            ((get_60(LvalueRef::bind(t))).as_ptr()
                as *const std_ranges_ref_view_std_vector_int__std_allocator_int___);
        let _args_2: *const std_ranges_ref_view_std_vector_char__std_allocator_char___ =
            ((get_61(LvalueRef::bind(t))).as_ptr()
                as *const std_ranges_ref_view_std_vector_char__std_allocator_char___);
        __invoke_5(
            RvalueRef::bind(f),
            LvalueRef::bind(_args_1),
            LvalueRef::bind(_args_2),
        )
    });
}
pub unsafe fn __cpp2rust_apply_73(
    f: RvalueRef<FnPtr<Generic>>,
    t: LvalueRef<Const<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >>,
    mut _a2: std___cpp2rust_indices_0__1_,
) -> std_tuple_int_ref__char_ref_ {
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    let t = (t.as_ptr() as *const std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ );
    return ({
        let _args_1: *const RandomAccessIterator<i32> =
            ((get_62(LvalueRef::bind(t))).as_ptr() as *const RandomAccessIterator<i32>);
        let _args_2: *const RandomAccessIterator<libc::c_char> =
            ((get_63(LvalueRef::bind(t))).as_ptr() as *const RandomAccessIterator<libc::c_char>);
        __invoke_8(
            RvalueRef::bind(f),
            LvalueRef::bind(_args_1),
            LvalueRef::bind(_args_2),
        )
    });
}
pub unsafe fn __cpp2rust_apply_74(
    f: RvalueRef<FnPtr<Generic>>,
    t: LvalueRef<Const<std_tuple_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ >>,
    mut _a2: std___cpp2rust_indices_0__1_,
) -> std_tuple_unsigned_long__unsigned_long_ {
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    let t = (t.as_ptr() as *const std_tuple_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ );
    return ({
        let _args_1: *const std_ranges_ref_view_std_vector_int__std_allocator_int___ =
            ((get_60(LvalueRef::bind(t))).as_ptr()
                as *const std_ranges_ref_view_std_vector_int__std_allocator_int___);
        let _args_2: *const std_ranges_ref_view_std_vector_char__std_allocator_char___ =
            ((get_61(LvalueRef::bind(t))).as_ptr()
                as *const std_ranges_ref_view_std_vector_char__std_allocator_char___);
        __invoke_11(
            RvalueRef::bind(f),
            LvalueRef::bind(_args_1),
            LvalueRef::bind(_args_2),
        )
    });
}
pub unsafe fn __cpp2rust_apply_75(
    f: RvalueRef<FnPtr<Generic>>,
    t: RvalueRef<std_tuple_unsigned_long__unsigned_long_>,
    mut _a2: std___cpp2rust_indices_0__1_,
) -> u64 {
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    let t = (t.as_ptr() as *mut std_tuple_unsigned_long__unsigned_long_);
    return ({
        let _args_1: *mut u64 = ((get_64(RvalueRef::bind(t))).as_ptr() as *mut u64);
        let _args_2: *mut u64 = ((get_65(RvalueRef::bind(t))).as_ptr() as *mut u64);
        __invoke_14(
            RvalueRef::bind(f),
            RvalueRef::bind(_args_1),
            RvalueRef::bind(_args_2),
        )
    });
}
pub unsafe fn __cpp2rust_apply_76(
    f: RvalueRef<FnPtr<Generic>>,
    t: LvalueRef<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >,
    mut _a2: std___cpp2rust_indices_0__1_,
) {
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    let t = (t.as_ptr() as *mut std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ );
    ({
        let _args_1: *mut RandomAccessIterator<i32> =
            ((get_58(LvalueRef::bind(t))).as_ptr() as *mut RandomAccessIterator<i32>);
        let _args_2: *mut RandomAccessIterator<libc::c_char> =
            ((get_59(LvalueRef::bind(t))).as_ptr() as *mut RandomAccessIterator<libc::c_char>);
        __invoke_17(
            RvalueRef::bind(f),
            LvalueRef::bind(_args_1),
            LvalueRef::bind(_args_2),
        )
    });
    return;
}
pub unsafe fn __cpp2rust_apply_77(
    f: RvalueRef<FnPtr<Generic>>,
    t: LvalueRef<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >,
    mut _a2: std___cpp2rust_indices_0__1_,
) {
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    let t = (t.as_ptr() as *mut std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ );
    ({
        let _args_1: *mut RandomAccessIterator<i32> =
            ((get_58(LvalueRef::bind(t))).as_ptr() as *mut RandomAccessIterator<i32>);
        let _args_2: *mut RandomAccessIterator<libc::c_char> =
            ((get_59(LvalueRef::bind(t))).as_ptr() as *mut RandomAccessIterator<libc::c_char>);
        __invoke_20(
            RvalueRef::bind(f),
            LvalueRef::bind(_args_1),
            LvalueRef::bind(_args_2),
        )
    });
    return;
}
pub unsafe fn __cpp2rust_apply_78(
    f: RvalueRef<FnPtr<Generic>>,
    t: LvalueRef<Const<[RandomAccessIterator<i32>; 2]>>,
    mut _a2: std___cpp2rust_indices_0__1_,
) -> std_tuple_int_ref__int_ref_ {
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    let t = (t.as_ptr() as *const [RandomAccessIterator<i32>; 2]);
    return ({
        let _args_1: *const RandomAccessIterator<i32> = &raw const (&(*t))[0];
        let _args_2: *const RandomAccessIterator<i32> = &raw const (&(*t))[1];
        __invoke_22(
            RvalueRef::bind(f),
            LvalueRef::bind(_args_1),
            LvalueRef::bind(_args_2),
        )
    });
}
pub unsafe fn __cpp2rust_apply_79(
    f: RvalueRef<FnPtr<Generic>>,
    t: LvalueRef<Const<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >>,
    mut _a2: std___cpp2rust_indices_0__1_,
) -> std_tuple_int_ref__char_ref_ {
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    let t = (t.as_ptr() as *const std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ );
    return ({
        let _args_1: *const RandomAccessIterator<i32> =
            ((get_62(LvalueRef::bind(t))).as_ptr() as *const RandomAccessIterator<i32>);
        let _args_2: *const RandomAccessIterator<libc::c_char> =
            ((get_63(LvalueRef::bind(t))).as_ptr() as *const RandomAccessIterator<libc::c_char>);
        __invoke_25(
            RvalueRef::bind(f),
            LvalueRef::bind(_args_1),
            LvalueRef::bind(_args_2),
        )
    });
}
pub unsafe fn __cpp2rust_apply_80(
    f: RvalueRef<FnPtr<Generic>>,
    t: LvalueRef<Const<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >>,
    mut _a2: std___cpp2rust_indices_0__1_,
) -> std_tuple_int_refref__char_refref_ {
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    let t = (t.as_ptr() as *const std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ );
    return ({
        let _args_1: *const RandomAccessIterator<i32> =
            ((get_62(LvalueRef::bind(t))).as_ptr() as *const RandomAccessIterator<i32>);
        let _args_2: *const RandomAccessIterator<libc::c_char> =
            ((get_63(LvalueRef::bind(t))).as_ptr() as *const RandomAccessIterator<libc::c_char>);
        __invoke_30(
            RvalueRef::bind(f),
            LvalueRef::bind(_args_1),
            LvalueRef::bind(_args_2),
        )
    });
}
pub unsafe fn __cpp2rust_apply_81(
    f: RvalueRef<FnPtr<Generic>>,
    t: LvalueRef<Const<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >>,
    mut _a2: std___cpp2rust_indices_0__1_,
) -> i32 {
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    let t = (t.as_ptr() as *const std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ );
    return ({
        let _args_1: *const RandomAccessIterator<i32> =
            ((get_62(LvalueRef::bind(t))).as_ptr() as *const RandomAccessIterator<i32>);
        let _args_2: *const RandomAccessIterator<libc::c_char> =
            ((get_63(LvalueRef::bind(t))).as_ptr() as *const RandomAccessIterator<libc::c_char>);
        __invoke_32(
            RvalueRef::bind(f),
            LvalueRef::bind(_args_1),
            LvalueRef::bind(_args_2),
        )
    });
}
pub unsafe fn __cpp2rust_apply_82(
    f: RvalueRef<FnPtr<Generic>>,
    t: LvalueRef<Const<[RandomAccessIterator<i32>; 2]>>,
    mut _a2: std___cpp2rust_indices_0__1_,
) -> i32 {
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    let t = (t.as_ptr() as *const [RandomAccessIterator<i32>; 2]);
    return ({
        let _args_1: *const RandomAccessIterator<i32> = &raw const (&(*t))[0];
        let _args_2: *const RandomAccessIterator<i32> = &raw const (&(*t))[1];
        __invoke_34(
            RvalueRef::bind(f),
            LvalueRef::bind(_args_1),
            LvalueRef::bind(_args_2),
        )
    });
}
pub unsafe fn __cpp2rust_apply_83(
    f: RvalueRef<FnPtr<Generic>>,
    t: LvalueRef<Const<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >>,
    mut _a2: std___cpp2rust_indices_0__1_,
) -> std_tuple_int_ref__char_ref_ {
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    let t = (t.as_ptr() as *const std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ );
    return ({
        let _args_1: *const RandomAccessIterator<i32> =
            ((get_62(LvalueRef::bind(t))).as_ptr() as *const RandomAccessIterator<i32>);
        let _args_2: *const RandomAccessIterator<libc::c_char> =
            ((get_63(LvalueRef::bind(t))).as_ptr() as *const RandomAccessIterator<libc::c_char>);
        __invoke_37(
            RvalueRef::bind(f),
            LvalueRef::bind(_args_1),
            LvalueRef::bind(_args_2),
        )
    });
}
pub unsafe fn __cpp2rust_apply_84(
    f: RvalueRef<FnPtr<Generic>>,
    t: LvalueRef<Const<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >>,
    mut _a2: std___cpp2rust_indices_0__1_,
) -> i32 {
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    let t = (t.as_ptr() as *const std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ );
    return ({
        let _args_1: *const RandomAccessIterator<i32> =
            ((get_62(LvalueRef::bind(t))).as_ptr() as *const RandomAccessIterator<i32>);
        let _args_2: *const RandomAccessIterator<libc::c_char> =
            ((get_63(LvalueRef::bind(t))).as_ptr() as *const RandomAccessIterator<libc::c_char>);
        __invoke_39(
            RvalueRef::bind(f),
            LvalueRef::bind(_args_1),
            LvalueRef::bind(_args_2),
        )
    });
}
pub unsafe fn __cpp2rust_apply_85(
    f: RvalueRef<FnPtr<Generic>>,
    t: LvalueRef<Const<[RandomAccessIterator<i32>; 2]>>,
    mut _a2: std___cpp2rust_indices_0__1_,
) -> std_tuple_int_ref__int_ref_ {
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    let t = (t.as_ptr() as *const [RandomAccessIterator<i32>; 2]);
    return ({
        let _args_1: *const RandomAccessIterator<i32> = &raw const (&(*t))[0];
        let _args_2: *const RandomAccessIterator<i32> = &raw const (&(*t))[1];
        __invoke_41(
            RvalueRef::bind(f),
            LvalueRef::bind(_args_1),
            LvalueRef::bind(_args_2),
        )
    });
}
pub unsafe fn __cpp2rust_apply_86(
    f: RvalueRef<FnPtr<Generic>>,
    t: LvalueRef<Const<[RandomAccessIterator<i32>; 2]>>,
    mut _a2: std___cpp2rust_indices_0__1_,
) -> i32 {
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    let t = (t.as_ptr() as *const [RandomAccessIterator<i32>; 2]);
    return ({
        let _args_1: *const RandomAccessIterator<i32> = &raw const (&(*t))[0];
        let _args_2: *const RandomAccessIterator<i32> = &raw const (&(*t))[1];
        __invoke_43(
            RvalueRef::bind(f),
            LvalueRef::bind(_args_1),
            LvalueRef::bind(_args_2),
        )
    });
}pub unsafe fn apply_87 ( f: RvalueRef<FnPtr<Generic> >, t: LvalueRef<Const<std_tuple_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ >>, ) -> std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____{
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    let t = (t.as_ptr() as *const std_tuple_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ );
    return __cpp2rust_apply_72(
        RvalueRef::bind(f),
        LvalueRef::bind(t),
        <std___cpp2rust_indices_0__1_>::default(),
    );
}
pub unsafe fn apply_88(
    f: RvalueRef<FnPtr<Generic>>,
    t: LvalueRef<Const<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >>,
) -> std_tuple_int_ref__char_ref_ {
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    let t = (t.as_ptr() as *const std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ );
    return __cpp2rust_apply_73(
        RvalueRef::bind(f),
        LvalueRef::bind(t),
        <std___cpp2rust_indices_0__1_>::default(),
    );
}
pub unsafe fn apply_89(
    f: RvalueRef<FnPtr<Generic>>,
    t: LvalueRef<Const<std_tuple_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ >>,
) -> std_tuple_unsigned_long__unsigned_long_ {
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    let t = (t.as_ptr() as *const std_tuple_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ );
    return __cpp2rust_apply_74(
        RvalueRef::bind(f),
        LvalueRef::bind(t),
        <std___cpp2rust_indices_0__1_>::default(),
    );
}
pub unsafe fn apply_90(
    f: RvalueRef<FnPtr<Generic>>,
    t: RvalueRef<std_tuple_unsigned_long__unsigned_long_>,
) -> u64 {
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    let t = (t.as_ptr() as *mut std_tuple_unsigned_long__unsigned_long_);
    return __cpp2rust_apply_75(
        RvalueRef::bind(f),
        RvalueRef::bind(t),
        <std___cpp2rust_indices_0__1_>::default(),
    );
}
pub unsafe fn apply_91(
    f: RvalueRef<FnPtr<Generic>>,
    t: LvalueRef<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >,
) {
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    let t = (t.as_ptr() as *mut std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ );
    __cpp2rust_apply_76(
        RvalueRef::bind(f),
        LvalueRef::bind(t),
        <std___cpp2rust_indices_0__1_>::default(),
    );
    return;
}
pub unsafe fn apply_92(
    f: RvalueRef<FnPtr<Generic>>,
    t: LvalueRef<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >,
) {
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    let t = (t.as_ptr() as *mut std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ );
    __cpp2rust_apply_77(
        RvalueRef::bind(f),
        LvalueRef::bind(t),
        <std___cpp2rust_indices_0__1_>::default(),
    );
    return;
}
pub unsafe fn apply_93(
    f: RvalueRef<FnPtr<Generic>>,
    t: LvalueRef<Const<[RandomAccessIterator<i32>; 2]>>,
) -> std_tuple_int_ref__int_ref_ {
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    let t = (t.as_ptr() as *const [RandomAccessIterator<i32>; 2]);
    return __cpp2rust_apply_78(
        RvalueRef::bind(f),
        LvalueRef::bind(t),
        <std___cpp2rust_indices_0__1_>::default(),
    );
}
pub unsafe fn apply_94(
    f: RvalueRef<FnPtr<Generic>>,
    t: LvalueRef<Const<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >>,
) -> std_tuple_int_ref__char_ref_ {
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    let t = (t.as_ptr() as *const std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ );
    return __cpp2rust_apply_79(
        RvalueRef::bind(f),
        LvalueRef::bind(t),
        <std___cpp2rust_indices_0__1_>::default(),
    );
}
pub unsafe fn apply_95(
    f: RvalueRef<FnPtr<Generic>>,
    t: LvalueRef<Const<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >>,
) -> std_tuple_int_refref__char_refref_ {
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    let t = (t.as_ptr() as *const std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ );
    return __cpp2rust_apply_80(
        RvalueRef::bind(f),
        LvalueRef::bind(t),
        <std___cpp2rust_indices_0__1_>::default(),
    );
}
pub unsafe fn apply_96(
    f: RvalueRef<FnPtr<Generic>>,
    t: LvalueRef<Const<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >>,
) -> i32 {
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    let t = (t.as_ptr() as *const std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ );
    return __cpp2rust_apply_81(
        RvalueRef::bind(f),
        LvalueRef::bind(t),
        <std___cpp2rust_indices_0__1_>::default(),
    );
}
pub unsafe fn apply_97(
    f: RvalueRef<FnPtr<Generic>>,
    t: LvalueRef<Const<[RandomAccessIterator<i32>; 2]>>,
) -> i32 {
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    let t = (t.as_ptr() as *const [RandomAccessIterator<i32>; 2]);
    return __cpp2rust_apply_82(
        RvalueRef::bind(f),
        LvalueRef::bind(t),
        <std___cpp2rust_indices_0__1_>::default(),
    );
}
pub unsafe fn apply_98(
    f: RvalueRef<FnPtr<Generic>>,
    t: LvalueRef<Const<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >>,
) -> std_tuple_int_ref__char_ref_ {
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    let t = (t.as_ptr() as *const std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ );
    return __cpp2rust_apply_83(
        RvalueRef::bind(f),
        LvalueRef::bind(t),
        <std___cpp2rust_indices_0__1_>::default(),
    );
}
pub unsafe fn apply_99(
    f: RvalueRef<FnPtr<Generic>>,
    t: LvalueRef<Const<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >>,
) -> i32 {
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    let t = (t.as_ptr() as *const std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ );
    return __cpp2rust_apply_84(
        RvalueRef::bind(f),
        LvalueRef::bind(t),
        <std___cpp2rust_indices_0__1_>::default(),
    );
}
pub unsafe fn apply_100(
    f: RvalueRef<FnPtr<Generic>>,
    t: LvalueRef<Const<[RandomAccessIterator<i32>; 2]>>,
) -> std_tuple_int_ref__int_ref_ {
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    let t = (t.as_ptr() as *const [RandomAccessIterator<i32>; 2]);
    return __cpp2rust_apply_85(
        RvalueRef::bind(f),
        LvalueRef::bind(t),
        <std___cpp2rust_indices_0__1_>::default(),
    );
}
pub unsafe fn apply_101(
    f: RvalueRef<FnPtr<Generic>>,
    t: LvalueRef<Const<[RandomAccessIterator<i32>; 2]>>,
) -> i32 {
    let f = (f.as_ptr() as *mut FnPtr<Generic>);
    let t = (t.as_ptr() as *const [RandomAccessIterator<i32>; 2]);
    return __cpp2rust_apply_86(
        RvalueRef::bind(f),
        LvalueRef::bind(t),
        <std___cpp2rust_indices_0__1_>::default(),
    );
}
pub unsafe fn __cpp2rust_tuple_equal_102(
    a: LvalueRef<Const<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >>,
    b: LvalueRef<Const<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >>,
) -> bool {
    let a = (a.as_ptr() as *const std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ );
    let b = (b.as_ptr() as *const std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ );
    {
        return (Cpp17EqualityComparable::is_equal(
            ((get_62(LvalueRef::bind(a))).as_ptr() as *const RandomAccessIterator<i32>)
                .bind_lvalue_const(),
            ((get_62(LvalueRef::bind(b))).as_ptr() as *const RandomAccessIterator<i32>)
                .bind_lvalue_const(),
        )) && (__cpp2rust_tuple_equal_103(LvalueRef::bind(a), LvalueRef::bind(b)));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_tuple_equal_103(
    a: LvalueRef<Const<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >>,
    b: LvalueRef<Const<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >>,
) -> bool {
    let a = (a.as_ptr() as *const std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ );
    let b = (b.as_ptr() as *const std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ );
    {
        return (Cpp17EqualityComparable::is_equal(
            ((get_63(LvalueRef::bind(a))).as_ptr() as *const RandomAccessIterator<libc::c_char>)
                .bind_lvalue_const(),
            ((get_63(LvalueRef::bind(b))).as_ptr() as *const RandomAccessIterator<libc::c_char>)
                .bind_lvalue_const(),
        )) && (__cpp2rust_tuple_equal_104(LvalueRef::bind(a), LvalueRef::bind(b)));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_tuple_equal_104(
    a: LvalueRef<Const<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >>,
    b: LvalueRef<Const<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >>,
) -> bool {
    let a = (a.as_ptr() as *const std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ );
    let b = (b.as_ptr() as *const std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ );
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn operator_eq_105(
    a: LvalueRef<Const<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >>,
    b: LvalueRef<Const<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >>,
) -> bool {
    let a = (a.as_ptr() as *const std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ );
    let b = (b.as_ptr() as *const std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ );
    return __cpp2rust_tuple_equal_102(LvalueRef::bind(a), LvalueRef::bind(b));
}
pub unsafe fn __cpp2rust_element_order_106(
    a: LvalueRef<Const<RandomAccessIterator<i32>>>,
    b: LvalueRef<Const<RandomAccessIterator<i32>>>,
) -> libcc2rs::StrongOrdering {
    let a = (a.as_ptr() as *const RandomAccessIterator<i32>);
    let b = (b.as_ptr() as *const RandomAccessIterator<i32>);
    {
        return __normal_iterator_operator_Spaceship_107(LvalueRef::bind(a), LvalueRef::bind(b));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_element_order_108(
    a: LvalueRef<Const<RandomAccessIterator<libc::c_char>>>,
    b: LvalueRef<Const<RandomAccessIterator<libc::c_char>>>,
) -> libcc2rs::StrongOrdering {
    let a = (a.as_ptr() as *const RandomAccessIterator<libc::c_char>);
    let b = (b.as_ptr() as *const RandomAccessIterator<libc::c_char>);
    {
        return __normal_iterator_operator_Spaceship_109(LvalueRef::bind(a), LvalueRef::bind(b));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_tuple_order_110(
    a: LvalueRef<Const<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >>,
    b: LvalueRef<Const<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >>,
) -> libcc2rs::StrongOrdering {
    let a = (a.as_ptr() as *const std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ );
    let b = (b.as_ptr() as *const std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ );
    {
        let mut order: libcc2rs::StrongOrdering = ({
            let _a: *const RandomAccessIterator<i32> =
                ((get_62(LvalueRef::bind(a))).as_ptr() as *const RandomAccessIterator<i32>);
            let _b: *const RandomAccessIterator<i32> =
                ((get_62(LvalueRef::bind(b))).as_ptr() as *const RandomAccessIterator<i32>);
            __cpp2rust_element_order_106(LvalueRef::bind(_a), LvalueRef::bind(_b))
        });
        if !(libcc2rs::is_eq((order))) {
            return order;
        }
        return __cpp2rust_tuple_order_111(LvalueRef::bind(a), LvalueRef::bind(b));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_tuple_order_111(
    a: LvalueRef<Const<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >>,
    b: LvalueRef<Const<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >>,
) -> libcc2rs::StrongOrdering {
    let a = (a.as_ptr() as *const std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ );
    let b = (b.as_ptr() as *const std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ );
    {
        let mut order: libcc2rs::StrongOrdering = ({
            let _a: *const RandomAccessIterator<libc::c_char> = ((get_63(LvalueRef::bind(a)))
                .as_ptr()
                as *const RandomAccessIterator<libc::c_char>);
            let _b: *const RandomAccessIterator<libc::c_char> = ((get_63(LvalueRef::bind(b)))
                .as_ptr()
                as *const RandomAccessIterator<libc::c_char>);
            __cpp2rust_element_order_108(LvalueRef::bind(_a), LvalueRef::bind(_b))
        });
        if !(libcc2rs::is_eq((order))) {
            return order;
        }
        return __cpp2rust_tuple_order_112(LvalueRef::bind(a), LvalueRef::bind(b));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_tuple_order_112(
    a: LvalueRef<Const<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >>,
    b: LvalueRef<Const<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >>,
) -> libcc2rs::StrongOrdering {
    let a = (a.as_ptr() as *const std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ );
    let b = (b.as_ptr() as *const std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ );
    {
        return (libcc2rs::STRONG_ORDERING_EQUAL);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn operator_cmp_113(
    a: LvalueRef<Const<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >>,
    b: LvalueRef<Const<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >>,
) -> libcc2rs::StrongOrdering {
    let a = (a.as_ptr() as *const std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ );
    let b = (b.as_ptr() as *const std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ );
    return __cpp2rust_tuple_order_110(LvalueRef::bind(a), LvalueRef::bind(b));
}
pub static mut disable_sized_range_114: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut disable_sized_range_115: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut disable_sized_range_116: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut disable_sized_range_117: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut disable_sized_range_118: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut disable_sized_range_119: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub unsafe fn __to_unsigned_like_120(mut t_: i64) -> u64 {
    return (t_ as u64);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___access__Begin {
    __empty: u8,
}
impl std_ranges___access__Begin {
    unsafe fn _S_noexcept_1_class_std_vector_int__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_vector_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_ref_view_class_std_vector_char____ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_ref_view_class_std_vector_int____ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class_std_ranges_ref_view_class_std_vector_char____ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class_std_ranges_ref_view_class_std_vector_int____ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_initializer_list_unsigned_long__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_subrange_const_unsigned_long_ptr__const_unsigned_long_ptr__std_ranges_subrange_kind_sized__ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int______ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class_std_ranges_zip_view_class_std_ranges_ref_view_class_std_vector_int_____class_std_ranges_ref_view_class_std_vector_char______ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_zip_view_class_std_ranges_ref_view_class_std_vector_int_____class_std_ranges_ref_view_class_std_vector_char______ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class_std_ranges_adjacent_view_class_std_ranges_ref_view_class_std_vector_int_____2__ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_adjacent_view_class_std_ranges_ref_view_class_std_vector_int_____2__ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class_std_vector_int__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_vector_int__ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<i32>,
        t_: LvalueRef<CxxVector<i32>>,
    ) {
        let this = (this.as_ptr() as *const std_ranges___access__Begin);
        let t_ = (t_.as_ptr() as *mut CxxVector<i32>);
        {
            {
                __return.write((*t_).begin());
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_vector_char__ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<libc::c_char>,
        t_: LvalueRef<CxxVector<libc::c_char>>,
    ) {
        let this = (this.as_ptr() as *const std_ranges___access__Begin);
        let t_ = (t_.as_ptr() as *mut CxxVector<libc::c_char>);
        {
            {
                __return.write((*t_).begin());
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_ref_view_class_std_vector_char____ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<libc::c_char>,
        t_: LvalueRef<std_ranges_ref_view_std_vector_char__std_allocator_char___>,
    ) {
        let this = (this.as_ptr() as *const std_ranges___access__Begin);
        let t_ = (t_.as_ptr() as *mut std_ranges_ref_view_std_vector_char__std_allocator_char___);
        {
            {
                std_ranges_ref_view_std_vector_char__std_allocator_char___::begin(
                    LvalueRef::bind(&raw const (*t_)),
                    __return,
                );
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_ref_view_class_std_vector_int____ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<i32>,
        t_: LvalueRef<std_ranges_ref_view_std_vector_int__std_allocator_int___>,
    ) {
        let this = (this.as_ptr() as *const std_ranges___access__Begin);
        let t_ = (t_.as_ptr() as *mut std_ranges_ref_view_std_vector_int__std_allocator_int___);
        {
            {
                std_ranges_ref_view_std_vector_int__std_allocator_int___::begin(
                    LvalueRef::bind(&raw const (*t_)),
                    __return,
                );
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_const_class_std_ranges_ref_view_class_std_vector_char____ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<libc::c_char>,
        t_: LvalueRef<Const<std_ranges_ref_view_std_vector_char__std_allocator_char___>>,
    ) {
        let this = (this.as_ptr() as *const std_ranges___access__Begin);
        let t_ = (t_.as_ptr() as *const std_ranges_ref_view_std_vector_char__std_allocator_char___);
        {
            {
                std_ranges_ref_view_std_vector_char__std_allocator_char___::begin(
                    LvalueRef::bind(&raw const (*t_)),
                    __return,
                );
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_const_class_std_ranges_ref_view_class_std_vector_int____ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<i32>,
        t_: LvalueRef<Const<std_ranges_ref_view_std_vector_int__std_allocator_int___>>,
    ) {
        let this = (this.as_ptr() as *const std_ranges___access__Begin);
        let t_ = (t_.as_ptr() as *const std_ranges_ref_view_std_vector_int__std_allocator_int___);
        {
            {
                std_ranges_ref_view_std_vector_int__std_allocator_int___::begin(
                    LvalueRef::bind(&raw const (*t_)),
                    __return,
                );
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_initializer_list_unsigned_long__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<CxxInitializerList<u64>>,
    ) -> *const u64 {
        let this = (this.as_ptr() as *const std_ranges___access__Begin);
        let t_ = (t_.as_ptr() as *mut CxxInitializerList<u64>);
        {
            {
                return (*t_).begin();
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_subrange_const_unsigned_long_ptr__const_unsigned_long_ptr__std_ranges_subrange_kind_sized__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_subrange_const_unsigned_long_ptr__const_unsigned_long_ptr__std_ranges_subrange_kind_sized_ >,
    ) -> *const u64 {
        let this = (this.as_ptr() as *const std_ranges___access__Begin);
        let t_ = (t_.as_ptr() as *mut std_ranges_subrange_const_unsigned_long_ptr__const_unsigned_long_ptr__std_ranges_subrange_kind_sized_ );
        {
            {
                return std_ranges_subrange_const_unsigned_long_ptr__const_unsigned_long_ptr__std_ranges_subrange_kind_sized_::begin_8 ( LvalueRef::bind(&raw const ( * t_ ) ) , ) ;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int______ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<i32>,
        t_: LvalueRef<std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ >,
    ) {
        let this = (this.as_ptr() as *const std_ranges___access__Begin);
        let t_ = (t_.as_ptr() as *mut std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ );
        {
            {
                std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_::begin_8 ( LvalueRef::bind(&raw const ( * t_ ) ) , __return , ) ;
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub unsafe fn operator_call_2_const_class_std_ranges_zip_view_class_std_ranges_ref_view_class_std_vector_int_____class_std_ranges_ref_view_class_std_vector_char______ref ( this: LvalueRef<Const<Self>> , t_: LvalueRef<Const<std_ranges_zip_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ >>, ) -> std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_{
        let this = (this.as_ptr() as *const std_ranges___access__Begin);
        let t_ = (t_.as_ptr() as *const std_ranges_zip_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ );
        {
            {
                return std_ranges_zip_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____::begin_4 ( LvalueRef::bind(&raw const ( * t_ ) ) , ) ;
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub unsafe fn operator_call_2_class_std_ranges_zip_view_class_std_ranges_ref_view_class_std_vector_int_____class_std_ranges_ref_view_class_std_vector_char______ref ( this: LvalueRef<Const<Self>> , t_: LvalueRef<std_ranges_zip_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ >, ) -> std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_{
        let this = (this.as_ptr() as *const std_ranges___access__Begin);
        let t_ = (t_.as_ptr() as *mut std_ranges_zip_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ );
        {
            {
                return std_ranges_zip_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____::begin_4 ( LvalueRef::bind(&raw const ( * t_ ) ) , ) ;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_const_class_std_ranges_adjacent_view_class_std_ranges_ref_view_class_std_vector_int_____2__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____2_ >>,
    ) -> std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_true_ {
        let this = (this.as_ptr() as *const std_ranges___access__Begin);
        let t_ = (t_.as_ptr() as *const std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____2_ );
        {
            {
                return std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____2_::begin_4 ( LvalueRef::bind(&raw const ( * t_ ) ) , ) ;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_adjacent_view_class_std_ranges_ref_view_class_std_vector_int_____2__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<
            std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____2_,
        >,
    ) -> std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_true_ {
        let this = (this.as_ptr() as *const std_ranges___access__Begin);
        let t_ = (t_.as_ptr() as *mut std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____2_ );
        {
            {
                return std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____2_::begin_4 ( LvalueRef::bind(&raw const ( * t_ ) ) , ) ;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_const_class_std_vector_int__ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<i32>,
        t_: LvalueRef<Const<CxxVector<i32>>>,
    ) {
        let this = (this.as_ptr() as *const std_ranges___access__Begin);
        let t_ = (t_.as_ptr() as *const CxxVector<i32>);
        {
            {
                __return.write((*t_).begin());
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___access__End {
    __empty: u8,
}
impl std_ranges___access__End {
    unsafe fn _S_noexcept_1_class_std_vector_int__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_vector_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_ref_view_class_std_vector_char____ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_ref_view_class_std_vector_int____ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class_std_ranges_ref_view_class_std_vector_char____ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class_std_ranges_ref_view_class_std_vector_int____ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_initializer_list_unsigned_long__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_subrange_const_unsigned_long_ptr__const_unsigned_long_ptr__std_ranges_subrange_kind_sized__ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int______ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class_std_ranges_zip_view_class_std_ranges_ref_view_class_std_vector_int_____class_std_ranges_ref_view_class_std_vector_char______ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_zip_view_class_std_ranges_ref_view_class_std_vector_int_____class_std_ranges_ref_view_class_std_vector_char______ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class_std_ranges_adjacent_view_class_std_ranges_ref_view_class_std_vector_int_____2__ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_adjacent_view_class_std_ranges_ref_view_class_std_vector_int_____2__ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class_std_vector_int__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_vector_int__ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<i32>,
        t_: LvalueRef<CxxVector<i32>>,
    ) {
        let this = (this.as_ptr() as *const std_ranges___access__End);
        let t_ = (t_.as_ptr() as *mut CxxVector<i32>);
        {
            {
                __return.write((*t_).end());
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_vector_char__ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<libc::c_char>,
        t_: LvalueRef<CxxVector<libc::c_char>>,
    ) {
        let this = (this.as_ptr() as *const std_ranges___access__End);
        let t_ = (t_.as_ptr() as *mut CxxVector<libc::c_char>);
        {
            {
                __return.write((*t_).end());
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_ref_view_class_std_vector_char____ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<libc::c_char>,
        t_: LvalueRef<std_ranges_ref_view_std_vector_char__std_allocator_char___>,
    ) {
        let this = (this.as_ptr() as *const std_ranges___access__End);
        let t_ = (t_.as_ptr() as *mut std_ranges_ref_view_std_vector_char__std_allocator_char___);
        {
            {
                std_ranges_ref_view_std_vector_char__std_allocator_char___::end(
                    LvalueRef::bind(&raw const (*t_)),
                    __return,
                );
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_ref_view_class_std_vector_int____ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<i32>,
        t_: LvalueRef<std_ranges_ref_view_std_vector_int__std_allocator_int___>,
    ) {
        let this = (this.as_ptr() as *const std_ranges___access__End);
        let t_ = (t_.as_ptr() as *mut std_ranges_ref_view_std_vector_int__std_allocator_int___);
        {
            {
                std_ranges_ref_view_std_vector_int__std_allocator_int___::end(
                    LvalueRef::bind(&raw const (*t_)),
                    __return,
                );
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_const_class_std_ranges_ref_view_class_std_vector_char____ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<libc::c_char>,
        t_: LvalueRef<Const<std_ranges_ref_view_std_vector_char__std_allocator_char___>>,
    ) {
        let this = (this.as_ptr() as *const std_ranges___access__End);
        let t_ = (t_.as_ptr() as *const std_ranges_ref_view_std_vector_char__std_allocator_char___);
        {
            {
                std_ranges_ref_view_std_vector_char__std_allocator_char___::end(
                    LvalueRef::bind(&raw const (*t_)),
                    __return,
                );
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_const_class_std_ranges_ref_view_class_std_vector_int____ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<i32>,
        t_: LvalueRef<Const<std_ranges_ref_view_std_vector_int__std_allocator_int___>>,
    ) {
        let this = (this.as_ptr() as *const std_ranges___access__End);
        let t_ = (t_.as_ptr() as *const std_ranges_ref_view_std_vector_int__std_allocator_int___);
        {
            {
                std_ranges_ref_view_std_vector_int__std_allocator_int___::end(
                    LvalueRef::bind(&raw const (*t_)),
                    __return,
                );
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_initializer_list_unsigned_long__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<CxxInitializerList<u64>>,
    ) -> *const u64 {
        let this = (this.as_ptr() as *const std_ranges___access__End);
        let t_ = (t_.as_ptr() as *mut CxxInitializerList<u64>);
        {
            {
                return (*t_).end();
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_subrange_const_unsigned_long_ptr__const_unsigned_long_ptr__std_ranges_subrange_kind_sized__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_subrange_const_unsigned_long_ptr__const_unsigned_long_ptr__std_ranges_subrange_kind_sized_ >,
    ) -> *const u64 {
        let this = (this.as_ptr() as *const std_ranges___access__End);
        let t_ = (t_.as_ptr() as *mut std_ranges_subrange_const_unsigned_long_ptr__const_unsigned_long_ptr__std_ranges_subrange_kind_sized_ );
        {
            {
                return std_ranges_subrange_const_unsigned_long_ptr__const_unsigned_long_ptr__std_ranges_subrange_kind_sized_::end ( LvalueRef::bind(&raw const ( * t_ ) ) , ) ;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int______ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<i32>,
        t_: LvalueRef<std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ >,
    ) {
        let this = (this.as_ptr() as *const std_ranges___access__End);
        let t_ = (t_.as_ptr() as *mut std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ );
        {
            {
                std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_::end ( LvalueRef::bind(&raw const ( * t_ ) ) , __return , ) ;
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub unsafe fn operator_call_2_const_class_std_ranges_zip_view_class_std_ranges_ref_view_class_std_vector_int_____class_std_ranges_ref_view_class_std_vector_char______ref ( this: LvalueRef<Const<Self>> , t_: LvalueRef<Const<std_ranges_zip_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ >>, ) -> std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_{
        let this = (this.as_ptr() as *const std_ranges___access__End);
        let t_ = (t_.as_ptr() as *const std_ranges_zip_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ );
        {
            {
                return std_ranges_zip_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____::end_6 ( LvalueRef::bind(&raw const ( * t_ ) ) , ) ;
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub unsafe fn operator_call_2_class_std_ranges_zip_view_class_std_ranges_ref_view_class_std_vector_int_____class_std_ranges_ref_view_class_std_vector_char______ref ( this: LvalueRef<Const<Self>> , t_: LvalueRef<std_ranges_zip_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ >, ) -> std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_{
        let this = (this.as_ptr() as *const std_ranges___access__End);
        let t_ = (t_.as_ptr() as *mut std_ranges_zip_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ );
        {
            {
                return std_ranges_zip_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____::end_6 ( LvalueRef::bind(&raw const ( * t_ ) ) , ) ;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_const_class_std_ranges_adjacent_view_class_std_ranges_ref_view_class_std_vector_int_____2__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____2_ >>,
    ) -> std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_true_ {
        let this = (this.as_ptr() as *const std_ranges___access__End);
        let t_ = (t_.as_ptr() as *const std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____2_ );
        {
            {
                return std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____2_::end_6 ( LvalueRef::bind(&raw const ( * t_ ) ) , ) ;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_adjacent_view_class_std_ranges_ref_view_class_std_vector_int_____2__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<
            std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____2_,
        >,
    ) -> std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_true_ {
        let this = (this.as_ptr() as *const std_ranges___access__End);
        let t_ = (t_.as_ptr() as *mut std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____2_ );
        {
            {
                return std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____2_::end_6 ( LvalueRef::bind(&raw const ( * t_ ) ) , ) ;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_const_class_std_vector_int__ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<i32>,
        t_: LvalueRef<Const<CxxVector<i32>>>,
    ) {
        let this = (this.as_ptr() as *const std_ranges___access__End);
        let t_ = (t_.as_ptr() as *const CxxVector<i32>);
        {
            {
                __return.write((*t_).end());
                return;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___access__Size {
    __empty: u8,
}
impl std_ranges___access__Size {
    unsafe fn _S_noexcept_1_class_std_vector_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class_std_ranges_ref_view_class_std_vector_char____ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_vector_int__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class_std_ranges_ref_view_class_std_vector_int____ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_initializer_list_unsigned_long__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int______ref()
    -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_ref_view_class_std_vector_int____ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_class_std_ranges_ref_view_class_std_vector_char____ref() -> bool {
        {
            {
                return false;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_vector_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<CxxVector<libc::c_char>>,
    ) -> usize {
        let this = (this.as_ptr() as *const std_ranges___access__Size);
        let t_ = (t_.as_ptr() as *mut CxxVector<libc::c_char>);
        {
            {
                return (*t_).size();
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_const_class_std_ranges_ref_view_class_std_vector_char____ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_ranges_ref_view_std_vector_char__std_allocator_char___>>,
    ) -> usize {
        let this = (this.as_ptr() as *const std_ranges___access__Size);
        let t_ = (t_.as_ptr() as *const std_ranges_ref_view_std_vector_char__std_allocator_char___);
        {
            {
                return std_ranges_ref_view_std_vector_char__std_allocator_char___::size(
                    LvalueRef::bind(&raw const (*t_)),
                );
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_vector_int__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<CxxVector<i32>>,
    ) -> usize {
        let this = (this.as_ptr() as *const std_ranges___access__Size);
        let t_ = (t_.as_ptr() as *mut CxxVector<i32>);
        {
            {
                return (*t_).size();
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_const_class_std_ranges_ref_view_class_std_vector_int____ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_ranges_ref_view_std_vector_int__std_allocator_int___>>,
    ) -> usize {
        let this = (this.as_ptr() as *const std_ranges___access__Size);
        let t_ = (t_.as_ptr() as *const std_ranges_ref_view_std_vector_int__std_allocator_int___);
        {
            {
                return std_ranges_ref_view_std_vector_int__std_allocator_int___::size(
                    LvalueRef::bind(&raw const (*t_)),
                );
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_initializer_list_unsigned_long__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<CxxInitializerList<u64>>,
    ) -> usize {
        let this = (this.as_ptr() as *const std_ranges___access__Size);
        let t_ = (t_.as_ptr() as *mut CxxInitializerList<u64>);
        {
            {
                return (*t_).size();
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int______ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ >,
    ) -> u64 {
        let this = (this.as_ptr() as *const std_ranges___access__Size);
        let t_ = (t_.as_ptr() as *mut std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ );
        {
            {
                return std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_::size ( LvalueRef::bind(&raw const ( * t_ ) ) , ) ;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_ref_view_class_std_vector_int____ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_ref_view_std_vector_int__std_allocator_int___>,
    ) -> usize {
        let this = (this.as_ptr() as *const std_ranges___access__Size);
        let t_ = (t_.as_ptr() as *mut std_ranges_ref_view_std_vector_int__std_allocator_int___);
        {
            {
                return std_ranges_ref_view_std_vector_int__std_allocator_int___::size(
                    LvalueRef::bind(&raw const (*t_)),
                );
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_ranges_ref_view_class_std_vector_char____ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<std_ranges_ref_view_std_vector_char__std_allocator_char___>,
    ) -> usize {
        let this = (this.as_ptr() as *const std_ranges___access__Size);
        let t_ = (t_.as_ptr() as *mut std_ranges_ref_view_std_vector_char__std_allocator_char___);
        {
            {
                return std_ranges_ref_view_std_vector_char__std_allocator_char___::size(
                    LvalueRef::bind(&raw const (*t_)),
                );
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___access__Empty {
    __empty: u8,
}
impl std_ranges___access__Empty {
    unsafe fn _S_noexcept_1_class_std_vector_char__ref() -> bool {
        {
            return true;
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn _S_noexcept_1_const_class_std_ranges_ref_view_class_std_vector_char____ref() -> bool {
        {
            return false;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_vector_char__ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<CxxVector<libc::c_char>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_ranges___access__Empty);
        let t_ = (t_.as_ptr() as *mut CxxVector<libc::c_char>);
        {
            return (*t_).empty();
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_const_class_std_ranges_ref_view_class_std_vector_char____ref(
        this: LvalueRef<Const<Self>>,
        t_: LvalueRef<Const<std_ranges_ref_view_std_vector_char__std_allocator_char___>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_ranges___access__Empty);
        let t_ = (t_.as_ptr() as *const std_ranges_ref_view_std_vector_char__std_allocator_char___);
        {
            return std_ranges_ref_view_std_vector_char__std_allocator_char___::empty(
                LvalueRef::bind(&raw const (*t_)),
            );
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___access__Data {
    __empty: u8,
}
pub static mut begin_121: std::cell::LazyCell<std_ranges___access__Begin> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___access__Begin>::default() });
pub static mut end_122: std::cell::LazyCell<std_ranges___access__End> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___access__End>::default() });
pub static mut size_123: std::cell::LazyCell<std_ranges___access__Size> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___access__Size>::default() });
pub static mut empty_124: std::cell::LazyCell<std_ranges___access__Empty> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___access__Empty>::default() });
pub static mut data_125: std::cell::LazyCell<std_ranges___access__Data> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___access__Data>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_empty_view_std_tuple____ {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_single_view_std_tuple____ {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_ref_view_std_vector_int__std_allocator_int____ {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_ref_view_std_vector_char__std_allocator_char____ {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_zip_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char_____
{
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_subrange_const_unsigned_long_ptr__const_unsigned_long_ptr__std_ranges_subrange_kind_sized__
{
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_enumerate_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____
{
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_chunk_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____
{
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized__
{
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_slide_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____
{
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____2__
{
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_stride_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____
{
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char_____
{
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_63_33___
{
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char_____
{
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_repeat_view_int__int__ {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_82_24___2__
{
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_as_rvalue_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____
{
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_view_interface_std_ranges_ref_view_const_std_vector_int__std_allocator_int____
{
    __empty: u8,
}
pub static mut enable_view_126: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) || (false) });
pub static mut enable_view_127: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) || (false) });
pub static mut enable_view_128: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) || (true) });
pub static mut enable_view_129: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) || (true) });
pub static mut enable_view_130: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { (false) || (true) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___access__CBegin {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___access__CEnd {
    __empty: u8,
}
pub static mut cbegin_131: std::cell::LazyCell<std_ranges___access__CBegin> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___access__CBegin>::default() });
pub static mut cend_132: std::cell::LazyCell<std_ranges___access__CEnd> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___access__CEnd>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___advance_fn {
    __empty: u8,
}
impl std_ranges___advance_fn {
    pub unsafe fn operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___(
        this: LvalueRef<Const<Self>>,
        it_: LvalueRef<RandomAccessIterator<i32>>,
        mut n_: i64,
    ) {
        let this = (this.as_ptr() as *const std_ranges___advance_fn);
        let it_ = (it_.as_ptr() as *mut RandomAccessIterator<i32>);
        {
            AdditionAssignment::addition_assignment(
                (it_).bind_lvalue(),
                (&(n_ as isize)).bind_lvalue_const(),
            )
            .as_ptr();
        }
    }
    pub unsafe fn operator_call_2_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___(
        this: LvalueRef<Const<Self>>,
        it_: LvalueRef<RandomAccessIterator<i32>>,
        bound_: ParameterObject<RandomAccessIterator<i32>>,
    ) {
        let bound_ = (bound_.as_ptr() as *mut RandomAccessIterator<i32>);
        let this = (this.as_ptr() as *const std_ranges___advance_fn);
        let it_ = (it_.as_ptr() as *mut RandomAccessIterator<i32>);
        {
            MoveAssignable::move_assign((it_).bind_lvalue(), (bound_).bind_rvalue()).as_ptr();
        }
    }
    pub unsafe fn operator_call_3_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___(
        this: LvalueRef<Const<Self>>,
        it_: LvalueRef<RandomAccessIterator<i32>>,
        mut n_: i64,
        bound_: ParameterObject<RandomAccessIterator<i32>>,
    ) -> i64 {
        let bound_ = (bound_.as_ptr() as *mut RandomAccessIterator<i32>);
        let this = (this.as_ptr() as *const std_ranges___advance_fn);
        let it_ = (it_.as_ptr() as *mut RandomAccessIterator<i32>);
        {
            let diff_: isize = {
                let mut __r: isize = 0;
                Subtraction::subtraction(
                    &raw mut __r,
                    (bound_).bind_lvalue_const(),
                    (it_).bind_lvalue_const(),
                );
                __r
            };
            if ((diff_) == (0_isize)) {
                return n_;
            } else if if ((diff_) > (0_isize)) {
                ((n_ as isize) >= (diff_))
            } else {
                ((n_ as isize) <= (diff_))
            } {
                {
                    temporary!(__tmp_0: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                    ({
                        temporary!(
                            __tmp_0,
                            Constructor::construct(
                                (&raw mut __tmp_0),
                                ((bound_).bind_lvalue_const(),)
                            )
                        );
                        std_ranges___advance_fn :: operator_call_2_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( LvalueRef::bind(&raw const ( ( * this ) ) ) , LvalueRef ::bind ( it_ ) , ParameterObject::bind(& mut __tmp_0) , )
                    })
                };
                return (((n_ as isize) - (diff_)) as i64);
            } else if ((n_) != (0_i64)) {
                let mut __do_while = true;
                'loop_: while __do_while || (false) {
                    __do_while = false;
                    {}
                }
                std_ranges___advance_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( LvalueRef::bind(&raw const ( ( * this ) ) ) , LvalueRef ::bind ( it_ ) , n_ , ) ;
                return 0_i64;
            } else {
                std::hint::cold_path();
                return 0_i64;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
pub static mut advance_133: std::cell::LazyCell<std_ranges___advance_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___advance_fn>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___distance_fn {
    __empty: u8,
}
impl std_ranges___distance_fn {
    pub unsafe fn operator_call_3_const_class_std_ranges_ref_view_class_std_vector_int____ref(
        this: LvalueRef<Const<Self>>,
        r_: LvalueRef<Const<std_ranges_ref_view_std_vector_int__std_allocator_int___>>,
    ) -> i64 {
        let this = (this.as_ptr() as *const std_ranges___distance_fn);
        let r_ = (r_.as_ptr() as *const std_ranges_ref_view_std_vector_int__std_allocator_int___);
        {
            return ( std_ranges___access__Size :: operator_call_2_const_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut size_123)) ) , LvalueRef ::bind ( r_ ) , ) as i64 ) ;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_3_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int______ref(
        this: LvalueRef<Const<Self>>,
        r_: LvalueRef<std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ >,
    ) -> i64 {
        let this = (this.as_ptr() as *const std_ranges___distance_fn);
        let r_ = (r_.as_ptr() as *mut std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ );
        {
            return ( std_ranges___access__Size :: operator_call_2_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int______ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut size_123)) ) , LvalueRef ::bind ( r_ ) , ) as i64 ) ;
        }
        panic!("ub: non-void function does not return a value")
    }
}
pub static mut distance_134: std::cell::LazyCell<std_ranges___distance_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___distance_fn>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___next_fn {
    __empty: u8,
}
impl std_ranges___next_fn {
    pub unsafe fn operator_call_4_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<i32>,
        x_: ParameterObject<RandomAccessIterator<i32>>,
        mut n_: i64,
        bound_: ParameterObject<RandomAccessIterator<i32>>,
    ) {
        let x_ = (x_.as_ptr() as *mut RandomAccessIterator<i32>);
        let bound_ = (bound_.as_ptr() as *mut RandomAccessIterator<i32>);
        let this = (this.as_ptr() as *const std_ranges___next_fn);
        {
            temporary!(__tmp_1: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_1,
                    Constructor::construct((&raw mut __tmp_1), ((bound_).bind_lvalue_const(),))
                );
                std_ranges___advance_fn :: operator_call_3_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut advance_133)) ) , LvalueRef ::bind ( x_ ) , n_ , ParameterObject::bind(& mut __tmp_1) , )
            })
        };
        Constructor::construct((__return), ((x_).bind_rvalue(),));
        return;
    }
}
pub static mut next_135: std::cell::LazyCell<std_ranges___next_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___next_fn>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___prev_fn {
    __empty: u8,
}
pub static mut prev_136: std::cell::LazyCell<std_ranges___prev_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___prev_fn>::default() });
pub static mut dynamic_extent_137: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { (-1_i32 as usize) });
impl std_span_int__18446744073709551615_ {
    pub unsafe fn constructor_2_1(this: *mut Self, mut first: *mut i32, mut count: usize) {
        (&raw mut (*this).data_).write(if ((count) == (0_usize)) {
            std::ptr::null_mut()
        } else {
            to_address_138(first)
        });
        (&raw mut (*this).size_).write(count);
        std_span_int__18446744073709551615_::__check(count);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_span_int__18446744073709551615_ {
    data_: *mut i32,
    size_: usize,
}
impl std_span_int__18446744073709551615_ {
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr() as *const std_span_int__18446744073709551615_);
        return (*this).size_;
    }
    pub unsafe fn data(this: LvalueRef<Const<Self>>) -> *mut i32 {
        let this = (this.as_ptr() as *const std_span_int__18446744073709551615_);
        return (*this).data_;
    }
    pub unsafe fn begin(this: LvalueRef<Const<Self>>) -> *mut i32 {
        let this = (this.as_ptr() as *const std_span_int__18446744073709551615_);
        return (*this).data_;
    }
    pub unsafe fn end(this: LvalueRef<Const<Self>>) -> *mut i32 {
        let this = (this.as_ptr() as *const std_span_int__18446744073709551615_);
        return (*this).data_.offset(((*this).size_) as isize);
    }
    unsafe fn __check(mut count: usize) {
        {}
    }
}
impl std_span_int__18446744073709551615_ {}
pub static mut __is_span_140: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut __is_span_141: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub type std_ranges_subrange_kind = bool;
pub const std_ranges_subrange_kind_unsized: std_ranges_subrange_kind = false;
pub const std_ranges_subrange_kind_sized: std_ranges_subrange_kind = true;
impl std_ranges_subrange_const_unsigned_long_ptr__const_unsigned_long_ptr__std_ranges_subrange_kind_sized_ { pub unsafe fn constructor_2_1(this: *mut Self, mut i_: *const u64 , mut s_: *const u64 , ) { (&raw mut (*this).__base).write(<std_ranges_view_interface_std_ranges_subrange_const_unsigned_long_ptr__const_unsigned_long_ptr__std_ranges_subrange_kind_sized__ >::default() ); (&raw mut (*this)._M_begin).write(i_ ); (&raw mut (*this)._M_end).write(s_ ); std_ranges_subrange_const_unsigned_long_ptr__const_unsigned_long_ptr__std_ranges_subrange_kind_sized___Size_unsigned_long__false_::constructor_1(&raw mut (*this)._M_size, 0_u64 ) ;
} }
impl std_ranges_subrange_const_unsigned_long_ptr__const_unsigned_long_ptr__std_ranges_subrange_kind_sized_ { pub unsafe fn constructor_5_2(this: *mut Self, r_: LvalueRef<CxxInitializerList<u64> >, ) { let r_ = (r_.as_ptr() as *mut CxxInitializerList<u64> ); std_ranges_subrange_const_unsigned_long_ptr__const_unsigned_long_ptr__std_ranges_subrange_kind_sized_::constructor_2_1(this, std_ranges___access__Begin :: operator_call_2_class_std_initializer_list_unsigned_long__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_121)) ) , LvalueRef ::bind ( r_ ) , ) , std_ranges___access__End :: operator_call_2_class_std_initializer_list_unsigned_long__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_122)) ) , LvalueRef ::bind ( r_ ) , ) ) ;
} }
static mut _S_store_size_142: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe {
    (((true) as std_ranges_subrange_kind) == (std_ranges_subrange_kind_sized)) && (!(true))
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_subrange_const_unsigned_long_ptr__const_unsigned_long_ptr__std_ranges_subrange_kind_sized___Size_unsigned_long__false_
{
    __empty: u8,
}
impl std_ranges_subrange_const_unsigned_long_ptr__const_unsigned_long_ptr__std_ranges_subrange_kind_sized___Size_unsigned_long__false_ { pub unsafe fn constructor_1(this: *mut Self, mut _a0: u64 , ) { (&raw mut (*this).__empty).write(0); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_subrange_const_unsigned_long_ptr__const_unsigned_long_ptr__std_ranges_subrange_kind_sized_ { pub __base : std_ranges_view_interface_std_ranges_subrange_const_unsigned_long_ptr__const_unsigned_long_ptr__std_ranges_subrange_kind_sized__ , _M_begin : *const u64 , _M_end : *const u64 , _M_size : std_ranges_subrange_const_unsigned_long_ptr__const_unsigned_long_ptr__std_ranges_subrange_kind_sized___Size_unsigned_long__false_ , }
impl Upcast<std_ranges_view_interface_std_ranges_subrange_const_unsigned_long_ptr__const_unsigned_long_ptr__std_ranges_subrange_kind_sized__> for std_ranges_subrange_const_unsigned_long_ptr__const_unsigned_long_ptr__std_ranges_subrange_kind_sized_ { unsafe fn upcast(__p: *mut std_ranges_subrange_const_unsigned_long_ptr__const_unsigned_long_ptr__std_ranges_subrange_kind_sized_ ) -> *mut std_ranges_view_interface_std_ranges_subrange_const_unsigned_long_ptr__const_unsigned_long_ptr__std_ranges_subrange_kind_sized__  { (base_ptr!(__p, __base) as *mut std_ranges_view_interface_std_ranges_subrange_const_unsigned_long_ptr__const_unsigned_long_ptr__std_ranges_subrange_kind_sized__ ) } }
impl Downcast<std_ranges_subrange_const_unsigned_long_ptr__const_unsigned_long_ptr__std_ranges_subrange_kind_sized_> for std_ranges_view_interface_std_ranges_subrange_const_unsigned_long_ptr__const_unsigned_long_ptr__std_ranges_subrange_kind_sized__ { unsafe fn downcast(__p: *mut std_ranges_view_interface_std_ranges_subrange_const_unsigned_long_ptr__const_unsigned_long_ptr__std_ranges_subrange_kind_sized__ ) -> *mut std_ranges_subrange_const_unsigned_long_ptr__const_unsigned_long_ptr__std_ranges_subrange_kind_sized_  { (derived_ptr!(__p, std_ranges_subrange_const_unsigned_long_ptr__const_unsigned_long_ptr__std_ranges_subrange_kind_sized_, __base) as *mut std_ranges_subrange_const_unsigned_long_ptr__const_unsigned_long_ptr__std_ranges_subrange_kind_sized_ ) } }
impl std_ranges_subrange_const_unsigned_long_ptr__const_unsigned_long_ptr__std_ranges_subrange_kind_sized_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).__base).write(<std_ranges_view_interface_std_ranges_subrange_const_unsigned_long_ptr__const_unsigned_long_ptr__std_ranges_subrange_kind_sized__ >::default() ); (&raw mut (*this)._M_begin).write(std::ptr::null() ); (&raw mut (*this)._M_end).write(std::ptr::null() ); std_ranges_subrange_const_unsigned_long_ptr__const_unsigned_long_ptr__std_ranges_subrange_kind_sized___Size_unsigned_long__false_::constructor_1(&raw mut (*this)._M_size, 0_u64 ) ;
} pub unsafe fn begin_8 ( this: LvalueRef<Const<Self>> , ) -> *const u64 { let this = (this.as_ptr() as *const std_ranges_subrange_const_unsigned_long_ptr__const_unsigned_long_ptr__std_ranges_subrange_kind_sized_ ); return ( * this ) . _M_begin ;
} pub unsafe fn end ( this: LvalueRef<Const<Self>> , ) -> *const u64 { let this = (this.as_ptr() as *const std_ranges_subrange_const_unsigned_long_ptr__const_unsigned_long_ptr__std_ranges_subrange_kind_sized_ ); return ( * this ) . _M_end ;
} }
impl std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ { pub unsafe fn constructor_2_1(this: *mut Self, i_: ParameterObject<RandomAccessIterator<i32> >, s_: ParameterObject<RandomAccessIterator<i32> >, ) { let i_ = (i_.as_ptr() as *mut RandomAccessIterator<i32> ); let s_ = (s_.as_ptr() as *mut RandomAccessIterator<i32> ); (&raw mut (*this).__base).write(<std_ranges_view_interface_std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized__ >::default() ); Constructor::construct((&raw mut (*this)._M_begin), ((i_ ).bind_rvalue(),)) ;
Constructor::construct((&raw mut (*this)._M_end), ((s_ ).bind_lvalue_const(),)) ;
std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int_____Size_unsigned_long__false_::constructor_1(&raw mut (*this)._M_size, 0_u64 ) ;
} }
static mut _S_store_size_143: std::cell::LazyCell<bool> = std::cell::LazyCell::new(|| unsafe {
    (((true) as std_ranges_subrange_kind) == (std_ranges_subrange_kind_sized)) && (!(true))
});
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int_____Size_unsigned_long__false_
{
    __empty: u8,
}
impl std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int_____Size_unsigned_long__false_ { pub unsafe fn constructor_1(this: *mut Self, mut _a0: u64 , ) { (&raw mut (*this).__empty).write(0); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ { pub __base : std_ranges_view_interface_std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized__ , _M_begin : RandomAccessIterator<i32> , _M_end : RandomAccessIterator<i32> , _M_size : std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int_____Size_unsigned_long__false_ , }
impl Upcast<std_ranges_view_interface_std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized__> for std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ { unsafe fn upcast(__p: *mut std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ ) -> *mut std_ranges_view_interface_std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized__  { (base_ptr!(__p, __base) as *mut std_ranges_view_interface_std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized__ ) } }
impl Downcast<std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_> for std_ranges_view_interface_std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized__ { unsafe fn downcast(__p: *mut std_ranges_view_interface_std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized__ ) -> *mut std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_  { (derived_ptr!(__p, std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_, __base) as *mut std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ ) } }
impl std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).__base).write(<std_ranges_view_interface_std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized__ >::default() ); (&raw mut (*this)._M_begin).write(RandomAccessIterator::default() ); (&raw mut (*this)._M_end).write(RandomAccessIterator::default() ); std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int_____Size_unsigned_long__false_::constructor_1(&raw mut (*this)._M_size, 0_u64 ) ;
} pub unsafe fn begin_8 ( this: LvalueRef<Const<Self>> , __return: *mut RandomAccessIterator<i32> , ) { let this = (this.as_ptr() as *const std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ ); Constructor::construct((__return), ((& ( * this ) . _M_begin ).bind_lvalue_const(),)) ;
return ;
;
} pub unsafe fn end ( this: LvalueRef<Const<Self>> , __return: *mut RandomAccessIterator<i32> , ) { let this = (this.as_ptr() as *const std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ ); Constructor::construct((__return), ((& ( * this ) . _M_end ).bind_lvalue_const(),)) ;
return ;
;
} pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> u64 { let this = (this.as_ptr() as *const std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ ); { return __to_unsigned_like_120 ( ( ( {let mut __r: isize = 0; Subtraction::subtraction(&raw mut __r, (& ( * this ) . _M_end ).bind_lvalue_const(), (& ( * this ) . _M_begin ).bind_lvalue_const()); __r} ) as i64 ) , ) ;
} panic!("ub: non-void function does not return a value") } }
pub static mut __is_subrange_144: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___min_fn {
    __empty: u8,
}
impl std_ranges___min_fn {
    pub unsafe fn operator_call_2_class_std_ranges_subrange_const_unsigned_long_ptr__const_unsigned_long_ptr__std_ranges_subrange_kind_sized__struct_std_identity_struct_std_ranges_less(
        this: LvalueRef<Const<Self>>,
        r_: RvalueRef<std_ranges_subrange_const_unsigned_long_ptr__const_unsigned_long_ptr__std_ranges_subrange_kind_sized_ >,
        mut comp_: std_ranges_less,
        mut proj_: std_identity,
    ) -> u64 {
        let this = (this.as_ptr() as *const std_ranges___min_fn);
        let r_ = (r_.as_ptr() as *mut std_ranges_subrange_const_unsigned_long_ptr__const_unsigned_long_ptr__std_ranges_subrange_kind_sized_ );
        let mut first_ : *const u64 = std_ranges___access__Begin :: operator_call_2_class_std_ranges_subrange_const_unsigned_long_ptr__const_unsigned_long_ptr__std_ranges_subrange_kind_sized__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_121)) ) , LvalueRef ::bind ( r_ ) , ) ;
        let mut last_ : *const u64 = std_ranges___access__End :: operator_call_2_class_std_ranges_subrange_const_unsigned_long_ptr__const_unsigned_long_ptr__std_ranges_subrange_kind_sized__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_122)) ) , LvalueRef ::bind ( r_ ) , ) ;
        let mut __do_while = true;
        'loop_: while __do_while || (false) {
            __do_while = false;
            {}
        }
        let mut result_: u64 = (*first_);
        'loop_: while ((*first_.prefix_inc()) != (last_)) {
            let mut tmp_: u64 = (*first_);
            if ({
                let _args_1: *mut u64 = ((__invoke_12(
                    LvalueRef::bind(&mut proj_),
                    LvalueRef::bind(&mut tmp_),
                ))
                .as_ptr() as *mut u64);
                let _args_2: *mut u64 =
                    ((__invoke_12(LvalueRef::bind(&mut proj_), LvalueRef::bind(&mut result_)))
                        .as_ptr() as *mut u64);
                __invoke_13(
                    LvalueRef::bind(&mut comp_),
                    LvalueRef::bind(_args_1),
                    LvalueRef::bind(_args_2),
                )
            }) {
                result_ = tmp_;
            }
        }
        return result_;
    }
    pub unsafe fn operator_call_3_unsigned_long_struct_std_identity_struct_std_ranges_less(
        this: LvalueRef<Const<Self>>,
        r_: ParameterObject<CxxInitializerList<u64>>,
        mut comp_: std_ranges_less,
        mut proj_: std_identity,
    ) -> u64 {
        let r_ = (r_.as_ptr() as *mut CxxInitializerList<u64>);
        let this = (this.as_ptr() as *const std_ranges___min_fn);
        return {
            temporary!(__tmp_2: std_ranges_subrange_const_unsigned_long_ptr__const_unsigned_long_ptr__std_ranges_subrange_kind_sized_ = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_2, std_ranges_subrange_const_unsigned_long_ptr__const_unsigned_long_ptr__std_ranges_subrange_kind_sized_::constructor_5_2(&raw mut __tmp_2, LvalueRef::bind(r_ )) );
                std_ranges___min_fn :: operator_call_2_class_std_ranges_subrange_const_unsigned_long_ptr__const_unsigned_long_ptr__std_ranges_subrange_kind_sized__struct_std_identity_struct_std_ranges_less ( LvalueRef::bind(&raw const ( ( * this ) ) ) , RvalueRef ::bind ( & mut __tmp_2 ) , comp_ , proj_ , )
            })
        };
    }
}
pub static mut min_145: std::cell::LazyCell<std_ranges___min_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___min_fn>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___adjacent_find_fn {
    __empty: u8,
}
impl std_ranges___adjacent_find_fn {
    pub unsafe fn operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____struct_std_identity_class__lambda_at__usr_lib_gcc_x86_64neglinuxneggnu_14_____________include_c___14_ranges_6918_21_(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<i32>,
        first_: ParameterObject<RandomAccessIterator<i32>>,
        last_: ParameterObject<RandomAccessIterator<i32>>,
        mut pred_: FnPtr<Generic>,
        mut proj_: std_identity,
    ) {
        let first_ = (first_.as_ptr() as *mut RandomAccessIterator<i32>);
        let last_ = (last_.as_ptr() as *mut RandomAccessIterator<i32>);
        let this = (this.as_ptr() as *const std_ranges___adjacent_find_fn);
        if Cpp17EqualityComparable::is_equal(
            (first_).bind_lvalue_const(),
            (last_).bind_lvalue_const(),
        ) {
            Constructor::construct((__return), ((first_).bind_rvalue(),));
            return;
        }
        object!(next_, (RandomAccessIterator<i32>), |next_| {
            Constructor::construct((next_), ((first_).bind_lvalue_const(),))
        });
        'loop_: while NotEqualComparable::is_not_equal(
            (PrefixIncrement::prefix_increment((&mut next_).bind_lvalue()).as_ptr())
                .bind_lvalue_const(),
            (last_).bind_lvalue_const(),
        ) {
            'for_body: {
                if ({
                    let _args_1: *mut i32 = ((__invoke_26(
                        LvalueRef::bind(&mut proj_),
                        LvalueRef::bind(
                            &mut (*((Indirection::indirection((first_).bind_lvalue_const()))
                                .as_ptr() as *mut i32)),
                        ),
                    ))
                    .as_ptr() as *mut i32);
                    let _args_2: *mut i32 = ((__invoke_26(
                        LvalueRef::bind(&mut proj_),
                        LvalueRef::bind(
                            &mut (*((Indirection::indirection((&mut next_).bind_lvalue_const()))
                                .as_ptr() as *mut i32)),
                        ),
                    ))
                    .as_ptr() as *mut i32);
                    __invoke_27(
                        LvalueRef::bind(&mut pred_),
                        LvalueRef::bind(_args_1),
                        LvalueRef::bind(_args_2),
                    )
                }) {
                    Constructor::construct((__return), ((first_).bind_rvalue(),));
                    return;
                }
            }
            CopyAssignable::copy_assign((first_).bind_lvalue(), (&mut next_).bind_lvalue_const())
                .as_ptr();
        }
        Constructor::construct((__return), ((&mut next_).bind_rvalue(),));
        return;
    }
}
pub static mut adjacent_find_146: std::cell::LazyCell<std_ranges___adjacent_find_fn> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges___adjacent_find_fn>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_empty_view_std_tuple___ {
    pub __base: std_ranges_view_interface_std_ranges_empty_view_std_tuple____,
}
impl Upcast<std_ranges_view_interface_std_ranges_empty_view_std_tuple____>
    for std_ranges_empty_view_std_tuple___
{
    unsafe fn upcast(
        __p: *mut std_ranges_empty_view_std_tuple___,
    ) -> *mut std_ranges_view_interface_std_ranges_empty_view_std_tuple____ {
        (base_ptr!(__p, __base)
            as *mut std_ranges_view_interface_std_ranges_empty_view_std_tuple____)
    }
}
impl Downcast<std_ranges_empty_view_std_tuple___>
    for std_ranges_view_interface_std_ranges_empty_view_std_tuple____
{
    unsafe fn downcast(
        __p: *mut std_ranges_view_interface_std_ranges_empty_view_std_tuple____,
    ) -> *mut std_ranges_empty_view_std_tuple___ {
        (derived_ptr!(__p, std_ranges_empty_view_std_tuple___, __base)
            as *mut std_ranges_empty_view_std_tuple___)
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges___detail___box_std_tuple___ {
    _M_value: std_tuple__,
}
impl std_ranges___detail___box_std_tuple___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_3(this: *mut Self, t_: RvalueRef<std_tuple__>) {
        let t_ = (t_.as_ptr() as *mut std_tuple__);
        (&raw mut (*this)._M_value).write((*t_));
    }
}
impl Default for std_ranges___detail___box_std_tuple___ {
    fn default() -> Self {
        unsafe {
            std_ranges___detail___box_std_tuple___ {
                _M_value: <std_tuple__>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges___detail___box__lambda_at_ranges_views_cxx23_cpp_63_33__ {
    _M_value: FnPtr<fn(i32, i32) -> bool>,
}
impl std_ranges___detail___box__lambda_at_ranges_views_cxx23_cpp_63_33__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this)._M_value).write(FnPtr::<fn(i32, i32) -> bool>::new(
            |mut x: i32, mut y: i32| -> bool {
                unsafe {
                    return (((y) % (3)) != (0));
                }
            },
        ));
    }
    pub unsafe fn constructor_3(this: *mut Self, t_: RvalueRef<FnPtr<fn(i32, i32) -> bool>>) {
        let t_ = (t_.as_ptr() as *mut FnPtr<fn(i32, i32) -> bool>);
        (&raw mut (*this)._M_value).write((*t_).move_from());
    }
    pub unsafe fn has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr()
            as *const std_ranges___detail___box__lambda_at_ranges_views_cxx23_cpp_63_33__);
        return true;
    }
    pub unsafe fn operator_deref_12(
        this: LvalueRef<Self>,
    ) -> LvalueRef<FnPtr<fn(i32, i32) -> bool>> {
        let this = (this.as_ptr()
            as *mut std_ranges___detail___box__lambda_at_ranges_views_cxx23_cpp_63_33__);
        return LvalueRef::bind(&mut (*this)._M_value);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges___detail___box__lambda_at_ranges_views_cxx23_cpp_73_34__ {
    _M_value: FnPtr<fn(i32, libc::c_char) -> i32>,
}
impl std_ranges___detail___box__lambda_at_ranges_views_cxx23_cpp_73_34__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this)._M_value).write(FnPtr::<fn(i32, libc::c_char) -> i32>::new(
            |mut x: i32, mut c: libc::c_char| -> i32 {
                unsafe {
                    return ((x) + (c as i32));
                }
            },
        ));
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        t_: RvalueRef<FnPtr<fn(i32, libc::c_char) -> i32>>,
    ) {
        let t_ = (t_.as_ptr() as *mut FnPtr<fn(i32, libc::c_char) -> i32>);
        (&raw mut (*this)._M_value).write((*t_).move_from());
    }
    pub unsafe fn operator_deref_12(
        this: LvalueRef<Self>,
    ) -> LvalueRef<FnPtr<fn(i32, libc::c_char) -> i32>> {
        let this = (this.as_ptr()
            as *mut std_ranges___detail___box__lambda_at_ranges_views_cxx23_cpp_73_34__);
        return LvalueRef::bind(&mut (*this)._M_value);
    }
    pub unsafe fn operator_deref_13(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<FnPtr<fn(i32, libc::c_char) -> i32>>> {
        let this = (this.as_ptr()
            as *const std_ranges___detail___box__lambda_at_ranges_views_cxx23_cpp_73_34__);
        return LvalueRef::bind(&(*this)._M_value);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges___detail___box_int_ {
    _M_value: i32,
}
impl std_ranges___detail___box_int_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_3(this: *mut Self, t_: RvalueRef<i32>) {
        let t_ = (t_.as_ptr() as *mut i32);
        (&raw mut (*this)._M_value).write((*t_));
    }
    pub unsafe fn operator_deref_13(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = (this.as_ptr() as *const std_ranges___detail___box_int_);
        return LvalueRef::bind(&(*this)._M_value);
    }
}
impl Default for std_ranges___detail___box_int_ {
    fn default() -> Self {
        unsafe { std_ranges___detail___box_int_ { _M_value: 0_i32 } }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges___detail___box__lambda_at_ranges_views_cxx23_cpp_82_24__ {
    _M_value: FnPtr<fn(i32, i32) -> i32>,
}
impl std_ranges___detail___box__lambda_at_ranges_views_cxx23_cpp_82_24__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this)._M_value).write(FnPtr::<fn(i32, i32) -> i32>::new(
            |mut x: i32, mut y: i32| -> i32 {
                unsafe {
                    return ((x) * (y));
                }
            },
        ));
    }
    pub unsafe fn constructor_3(this: *mut Self, t_: RvalueRef<FnPtr<fn(i32, i32) -> i32>>) {
        let t_ = (t_.as_ptr() as *mut FnPtr<fn(i32, i32) -> i32>);
        (&raw mut (*this)._M_value).write((*t_).move_from());
    }
    pub unsafe fn operator_deref_12(
        this: LvalueRef<Self>,
    ) -> LvalueRef<FnPtr<fn(i32, i32) -> i32>> {
        let this = (this.as_ptr()
            as *mut std_ranges___detail___box__lambda_at_ranges_views_cxx23_cpp_82_24__);
        return LvalueRef::bind(&mut (*this)._M_value);
    }
    pub unsafe fn operator_deref_13(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<FnPtr<fn(i32, i32) -> i32>>> {
        let this = (this.as_ptr()
            as *const std_ranges___detail___box__lambda_at_ranges_views_cxx23_cpp_82_24__);
        return LvalueRef::bind(&(*this)._M_value);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_single_view_std_tuple___ {
    pub __base: std_ranges_view_interface_std_ranges_single_view_std_tuple____,
    _M_value: std_ranges___detail___box_std_tuple___,
}
impl Upcast<std_ranges_view_interface_std_ranges_single_view_std_tuple____>
    for std_ranges_single_view_std_tuple___
{
    unsafe fn upcast(
        __p: *mut std_ranges_single_view_std_tuple___,
    ) -> *mut std_ranges_view_interface_std_ranges_single_view_std_tuple____ {
        (base_ptr!(__p, __base)
            as *mut std_ranges_view_interface_std_ranges_single_view_std_tuple____)
    }
}
impl Downcast<std_ranges_single_view_std_tuple___>
    for std_ranges_view_interface_std_ranges_single_view_std_tuple____
{
    unsafe fn downcast(
        __p: *mut std_ranges_view_interface_std_ranges_single_view_std_tuple____,
    ) -> *mut std_ranges_single_view_std_tuple___ {
        (derived_ptr!(__p, std_ranges_single_view_std_tuple___, __base)
            as *mut std_ranges_single_view_std_tuple___)
    }
}
impl std_ranges_single_view_std_tuple___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_3(this: *mut Self, t_: RvalueRef<std_tuple__>) {
        let t_ = (t_.as_ptr() as *mut std_tuple__);
        (&raw mut (*this).__base)
            .write(<std_ranges_view_interface_std_ranges_single_view_std_tuple____>::default());
        std_ranges___detail___box_std_tuple___::constructor_3(
            &raw mut (*this)._M_value,
            RvalueRef::bind(t_),
        );
    }
}
impl Default for std_ranges_single_view_std_tuple___ {
    fn default() -> Self {
        unsafe {
            std_ranges_single_view_std_tuple___ {
                __base: <std_ranges_view_interface_std_ranges_single_view_std_tuple____>::default(),
                _M_value: <std_ranges___detail___box_std_tuple___>::default(),
            }
        }
    }
}
pub static mut empty_147: std::cell::LazyCell<std_ranges_empty_view_std_tuple___> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_empty_view_std_tuple___>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views__Single {
    __empty: u8,
}
impl std_ranges_views__Single {
    pub unsafe fn operator_call_1_class_std_tuple__(
        this: LvalueRef<Const<Self>>,
        e_: RvalueRef<std_tuple__>,
    ) -> std_ranges_single_view_std_tuple___ {
        let this = (this.as_ptr() as *const std_ranges_views__Single);
        let e_ = (e_.as_ptr() as *mut std_tuple__);
        return {
            let mut __v: std_ranges_single_view_std_tuple___ = ZeroInitialization::zero_init();
            std_ranges_single_view_std_tuple___::constructor_3(&raw mut __v, RvalueRef::bind(e_));
            __v
        };
    }
}
pub static mut single_148: std::cell::LazyCell<std_ranges_views__Single> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__Single>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___detail__Absent_std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int______0_
{
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___detail__Absent_std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int______1_
{
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___detail__Absent___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____0_
{
    __empty: u8,
}
impl std_ranges_views___adaptor__Partial_std_ranges_views__Chunk__int_ {
    pub unsafe fn constructor_1_1(this: *mut Self, mut _a0: i32, arg_: RvalueRef<i32>) {
        let arg_ = (arg_.as_ptr() as *mut i32);
        (&raw mut (*this).__base).write(<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Chunk__int__ >::default() );
        (&raw mut (*this)._M_arg).write((*arg_));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_views___adaptor__Partial_std_ranges_views__Chunk__int_ { pub __base : std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Chunk__int__ , pub _M_arg : i32 , }
impl Upcast<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Chunk__int__> for std_ranges_views___adaptor__Partial_std_ranges_views__Chunk__int_ { unsafe fn upcast(__p: *mut std_ranges_views___adaptor__Partial_std_ranges_views__Chunk__int_ ) -> *mut std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Chunk__int__  { (base_ptr!(__p, __base) as *mut std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Chunk__int__ ) } }
impl Downcast<std_ranges_views___adaptor__Partial_std_ranges_views__Chunk__int_> for std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Chunk__int__ { unsafe fn downcast(__p: *mut std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Chunk__int__ ) -> *mut std_ranges_views___adaptor__Partial_std_ranges_views__Chunk__int_  { (derived_ptr!(__p, std_ranges_views___adaptor__Partial_std_ranges_views__Chunk__int_, __base) as *mut std_ranges_views___adaptor__Partial_std_ranges_views__Chunk__int_ ) } }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Chunk__int_ {
    pub unsafe fn operator_call_2_class_std_vector_int__ref(
        this: LvalueRef<Const<Self>>,
        r_: LvalueRef<CxxVector<i32>>,
    ) -> std_ranges_chunk_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ {
        let this = (this.as_ptr()
            as *const std_ranges_views___adaptor__Partial_std_ranges_views__Chunk__int_);
        let r_ = (r_.as_ptr() as *mut CxxVector<i32>);
        return {
            temporary!(__tmp_3: std_ranges_views__Chunk = ZeroInitialization::zero_init());
            std_ranges_views__Chunk::operator_call_1_class_std_vector_int__ref_long(
                LvalueRef::bind(&(*(temporary!(__tmp_3 = <std_ranges_views__Chunk>::default())))),
                LvalueRef::bind(r_),
                ((*this)._M_arg as i64),
            )
        };
    }
}
impl std_ranges_views___adaptor__Partial_std_ranges_views__Slide__int_ {
    pub unsafe fn constructor_1_1(this: *mut Self, mut _a0: i32, arg_: RvalueRef<i32>) {
        let arg_ = (arg_.as_ptr() as *mut i32);
        (&raw mut (*this).__base).write(<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Slide__int__ >::default() );
        (&raw mut (*this)._M_arg).write((*arg_));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_views___adaptor__Partial_std_ranges_views__Slide__int_ { pub __base : std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Slide__int__ , pub _M_arg : i32 , }
impl Upcast<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Slide__int__> for std_ranges_views___adaptor__Partial_std_ranges_views__Slide__int_ { unsafe fn upcast(__p: *mut std_ranges_views___adaptor__Partial_std_ranges_views__Slide__int_ ) -> *mut std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Slide__int__  { (base_ptr!(__p, __base) as *mut std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Slide__int__ ) } }
impl Downcast<std_ranges_views___adaptor__Partial_std_ranges_views__Slide__int_> for std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Slide__int__ { unsafe fn downcast(__p: *mut std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Slide__int__ ) -> *mut std_ranges_views___adaptor__Partial_std_ranges_views__Slide__int_  { (derived_ptr!(__p, std_ranges_views___adaptor__Partial_std_ranges_views__Slide__int_, __base) as *mut std_ranges_views___adaptor__Partial_std_ranges_views__Slide__int_ ) } }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Slide__int_ {
    pub unsafe fn operator_call_2_class_std_vector_int__ref(
        this: LvalueRef<Const<Self>>,
        r_: LvalueRef<CxxVector<i32>>,
    ) -> std_ranges_slide_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ {
        let this = (this.as_ptr()
            as *const std_ranges_views___adaptor__Partial_std_ranges_views__Slide__int_);
        let r_ = (r_.as_ptr() as *mut CxxVector<i32>);
        return {
            temporary!(__tmp_4: std_ranges_views__Slide = ZeroInitialization::zero_init());
            std_ranges_views__Slide::operator_call_1_class_std_vector_int__ref_long(
                LvalueRef::bind(&(*(temporary!(__tmp_4 = <std_ranges_views__Slide>::default())))),
                LvalueRef::bind(r_),
                ((*this)._M_arg as i64),
            )
        };
    }
}
impl std_ranges_views___adaptor__Partial_std_ranges_views__Stride__int_ {
    pub unsafe fn constructor_1_1(this: *mut Self, mut _a0: i32, arg_: RvalueRef<i32>) {
        let arg_ = (arg_.as_ptr() as *mut i32);
        (&raw mut (*this).__base).write(<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Stride__int__ >::default() );
        (&raw mut (*this)._M_arg).write((*arg_));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_views___adaptor__Partial_std_ranges_views__Stride__int_ { pub __base : std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Stride__int__ , pub _M_arg : i32 , }
impl Upcast<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Stride__int__> for std_ranges_views___adaptor__Partial_std_ranges_views__Stride__int_ { unsafe fn upcast(__p: *mut std_ranges_views___adaptor__Partial_std_ranges_views__Stride__int_ ) -> *mut std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Stride__int__  { (base_ptr!(__p, __base) as *mut std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Stride__int__ ) } }
impl Downcast<std_ranges_views___adaptor__Partial_std_ranges_views__Stride__int_> for std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Stride__int__ { unsafe fn downcast(__p: *mut std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Stride__int__ ) -> *mut std_ranges_views___adaptor__Partial_std_ranges_views__Stride__int_  { (derived_ptr!(__p, std_ranges_views___adaptor__Partial_std_ranges_views__Stride__int_, __base) as *mut std_ranges_views___adaptor__Partial_std_ranges_views__Stride__int_ ) } }
impl std_ranges_views___adaptor__Partial_std_ranges_views__Stride__int_ {
    pub unsafe fn operator_call_2_class_std_vector_int__ref(
        this: LvalueRef<Const<Self>>,
        r_: LvalueRef<CxxVector<i32>>,
    ) -> std_ranges_stride_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ {
        let this = (this.as_ptr()
            as *const std_ranges_views___adaptor__Partial_std_ranges_views__Stride__int_);
        let r_ = (r_.as_ptr() as *mut CxxVector<i32>);
        return {
            temporary!(__tmp_5: std_ranges_views__Stride = ZeroInitialization::zero_init());
            std_ranges_views__Stride::operator_call_1_class_std_vector_int__ref_long(
                LvalueRef::bind(&(*(temporary!(__tmp_5 = <std_ranges_views__Stride>::default())))),
                LvalueRef::bind(r_),
                ((*this)._M_arg as i64),
            )
        };
    }
}
impl std_ranges_views___adaptor__Partial_std_ranges_views__ChunkBy___lambda_at_ranges_views_cxx23_cpp_63_33__ { pub unsafe fn constructor_1_1(this: *mut Self, mut _a0: i32 , arg_: RvalueRef<FnPtr<fn(i32 ,i32 ,) -> bool > >, ) { let arg_ = (arg_.as_ptr() as *mut FnPtr<fn(i32 ,i32 ,) -> bool > ); (&raw mut (*this).__base).write(<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__ChunkBy___lambda_at_ranges_views_cxx23_cpp_63_33___ >::default() ); (&raw mut (*this)._M_arg).write(( * arg_ ) .move_from() ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_views___adaptor__Partial_std_ranges_views__ChunkBy___lambda_at_ranges_views_cxx23_cpp_63_33__ { pub __base : std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__ChunkBy___lambda_at_ranges_views_cxx23_cpp_63_33___ , pub _M_arg : FnPtr<fn(i32 ,i32 ,) -> bool > , }
impl Upcast<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__ChunkBy___lambda_at_ranges_views_cxx23_cpp_63_33___> for std_ranges_views___adaptor__Partial_std_ranges_views__ChunkBy___lambda_at_ranges_views_cxx23_cpp_63_33__ { unsafe fn upcast(__p: *mut std_ranges_views___adaptor__Partial_std_ranges_views__ChunkBy___lambda_at_ranges_views_cxx23_cpp_63_33__ ) -> *mut std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__ChunkBy___lambda_at_ranges_views_cxx23_cpp_63_33___  { (base_ptr!(__p, __base) as *mut std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__ChunkBy___lambda_at_ranges_views_cxx23_cpp_63_33___ ) } }
impl Downcast<std_ranges_views___adaptor__Partial_std_ranges_views__ChunkBy___lambda_at_ranges_views_cxx23_cpp_63_33__> for std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__ChunkBy___lambda_at_ranges_views_cxx23_cpp_63_33___ { unsafe fn downcast(__p: *mut std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__ChunkBy___lambda_at_ranges_views_cxx23_cpp_63_33___ ) -> *mut std_ranges_views___adaptor__Partial_std_ranges_views__ChunkBy___lambda_at_ranges_views_cxx23_cpp_63_33__  { (derived_ptr!(__p, std_ranges_views___adaptor__Partial_std_ranges_views__ChunkBy___lambda_at_ranges_views_cxx23_cpp_63_33__, __base) as *mut std_ranges_views___adaptor__Partial_std_ranges_views__ChunkBy___lambda_at_ranges_views_cxx23_cpp_63_33__ ) } }
impl std_ranges_views___adaptor__Partial_std_ranges_views__ChunkBy___lambda_at_ranges_views_cxx23_cpp_63_33__ { pub unsafe fn operator_call_2_class_std_vector_int__ref ( this: LvalueRef<Const<Self>> , __return: *mut std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_63_33__ , r_: LvalueRef<CxxVector<i32> >, ) { let this = (this.as_ptr() as *const std_ranges_views___adaptor__Partial_std_ranges_views__ChunkBy___lambda_at_ranges_views_cxx23_cpp_63_33__ ); let r_ = (r_.as_ptr() as *mut CxxVector<i32> ); { temporary!(__tmp_6: std_ranges_views__ChunkBy = ZeroInitialization::zero_init());std_ranges_views__ChunkBy :: operator_call_1_class_std_vector_int__ref_const_class__lambda_at_ranges_views_cxx23_cpp_63_33__ref ( LvalueRef::bind(& ( * (temporary!(__tmp_6 = <std_ranges_views__ChunkBy >::default() ) ) ) ) , __return , LvalueRef ::bind ( r_ ) , LvalueRef ::bind ( & ( * this ) . _M_arg ) , ) } ;
return ;
;
} }
impl std_ranges_views___adaptor__Partial_std_ranges_views__AdjacentTransform_2____lambda_at_ranges_views_cxx23_cpp_82_24__ { pub unsafe fn constructor_1_1(this: *mut Self, mut _a0: i32 , arg_: RvalueRef<FnPtr<fn(i32 ,i32 ,) -> i32 > >, ) { let arg_ = (arg_.as_ptr() as *mut FnPtr<fn(i32 ,i32 ,) -> i32 > ); (&raw mut (*this).__base).write(<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__AdjacentTransform_2____lambda_at_ranges_views_cxx23_cpp_82_24___ >::default() ); (&raw mut (*this)._M_arg).write(( * arg_ ) .move_from() ); } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_views___adaptor__Partial_std_ranges_views__AdjacentTransform_2____lambda_at_ranges_views_cxx23_cpp_82_24__ { pub __base : std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__AdjacentTransform_2____lambda_at_ranges_views_cxx23_cpp_82_24___ , pub _M_arg : FnPtr<fn(i32 ,i32 ,) -> i32 > , }
impl Upcast<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__AdjacentTransform_2____lambda_at_ranges_views_cxx23_cpp_82_24___> for std_ranges_views___adaptor__Partial_std_ranges_views__AdjacentTransform_2____lambda_at_ranges_views_cxx23_cpp_82_24__ { unsafe fn upcast(__p: *mut std_ranges_views___adaptor__Partial_std_ranges_views__AdjacentTransform_2____lambda_at_ranges_views_cxx23_cpp_82_24__ ) -> *mut std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__AdjacentTransform_2____lambda_at_ranges_views_cxx23_cpp_82_24___  { (base_ptr!(__p, __base) as *mut std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__AdjacentTransform_2____lambda_at_ranges_views_cxx23_cpp_82_24___ ) } }
impl Downcast<std_ranges_views___adaptor__Partial_std_ranges_views__AdjacentTransform_2____lambda_at_ranges_views_cxx23_cpp_82_24__> for std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__AdjacentTransform_2____lambda_at_ranges_views_cxx23_cpp_82_24___ { unsafe fn downcast(__p: *mut std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__AdjacentTransform_2____lambda_at_ranges_views_cxx23_cpp_82_24___ ) -> *mut std_ranges_views___adaptor__Partial_std_ranges_views__AdjacentTransform_2____lambda_at_ranges_views_cxx23_cpp_82_24__  { (derived_ptr!(__p, std_ranges_views___adaptor__Partial_std_ranges_views__AdjacentTransform_2____lambda_at_ranges_views_cxx23_cpp_82_24__, __base) as *mut std_ranges_views___adaptor__Partial_std_ranges_views__AdjacentTransform_2____lambda_at_ranges_views_cxx23_cpp_82_24__ ) } }
impl std_ranges_views___adaptor__Partial_std_ranges_views__AdjacentTransform_2____lambda_at_ranges_views_cxx23_cpp_82_24__ { pub unsafe fn operator_call_2_class_std_vector_int__ref ( this: LvalueRef<Const<Self>> , r_: LvalueRef<CxxVector<i32> >, ) -> std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_82_24___2_ { let this = (this.as_ptr() as *const std_ranges_views___adaptor__Partial_std_ranges_views__AdjacentTransform_2____lambda_at_ranges_views_cxx23_cpp_82_24__ ); let r_ = (r_.as_ptr() as *mut CxxVector<i32> ); return { temporary!(__tmp_7: std_ranges_views__AdjacentTransform_2_ = ZeroInitialization::zero_init());std_ranges_views__AdjacentTransform_2_ :: operator_call_1_class_std_vector_int__ref_const_class__lambda_at_ranges_views_cxx23_cpp_82_24__ref ( LvalueRef::bind(& ( * (temporary!(__tmp_7 = <std_ranges_views__AdjacentTransform_2_ >::default() ) ) ) ) , LvalueRef ::bind ( r_ ) , LvalueRef ::bind ( & ( * this ) . _M_arg ) , ) } ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__All_ {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__Adjacent_2__ {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__AsRvalue_ {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__Enumerate_ {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__AsConst_ {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Chunk__int__
{
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Slide__int__
{
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__Stride__int__
{
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__ChunkBy___lambda_at_ranges_views_cxx23_cpp_63_33___
{
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views___adaptor__Partial_std_ranges_views__AdjacentTransform_2____lambda_at_ranges_views_cxx23_cpp_82_24___
{
    __empty: u8,
}
pub unsafe fn operator_bitor_154(
    r_: LvalueRef<CxxVector<i32>>,
    self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__Chunk__int_>,
) -> std_ranges_chunk_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ {
    let r_ = (r_.as_ptr() as *mut CxxVector<i32>);
    let self__ =
        (self__.as_ptr() as *mut std_ranges_views___adaptor__Partial_std_ranges_views__Chunk__int_);
    return std_ranges_views___adaptor__Partial_std_ranges_views__Chunk__int_ :: operator_call_2_class_std_vector_int__ref ( LvalueRef::bind(&raw const ( * self__ ) ) , LvalueRef ::bind ( r_ ) , ) ;
}
pub unsafe fn operator_bitor_155(
    r_: LvalueRef<CxxVector<i32>>,
    self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__Slide__int_>,
) -> std_ranges_slide_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ {
    let r_ = (r_.as_ptr() as *mut CxxVector<i32>);
    let self__ =
        (self__.as_ptr() as *mut std_ranges_views___adaptor__Partial_std_ranges_views__Slide__int_);
    return std_ranges_views___adaptor__Partial_std_ranges_views__Slide__int_ :: operator_call_2_class_std_vector_int__ref ( LvalueRef::bind(&raw const ( * self__ ) ) , LvalueRef ::bind ( r_ ) , ) ;
}
pub unsafe fn operator_bitor_156(
    r_: LvalueRef<CxxVector<i32>>,
    self__: LvalueRef<Const<std_ranges_views__Adjacent_2_>>,
) -> std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____2_ {
    let r_ = (r_.as_ptr() as *mut CxxVector<i32>);
    let self__ = (self__.as_ptr() as *const std_ranges_views__Adjacent_2_);
    return std_ranges_views__Adjacent_2_::operator_call_1_class_std_vector_int__ref(
        LvalueRef::bind(&raw const (*self__)),
        LvalueRef::bind(r_),
    );
}
pub unsafe fn operator_bitor_157(
    r_: LvalueRef<CxxVector<i32>>,
    self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__Stride__int_>,
) -> std_ranges_stride_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ {
    let r_ = (r_.as_ptr() as *mut CxxVector<i32>);
    let self__ = (self__.as_ptr()
        as *mut std_ranges_views___adaptor__Partial_std_ranges_views__Stride__int_);
    return std_ranges_views___adaptor__Partial_std_ranges_views__Stride__int_ :: operator_call_2_class_std_vector_int__ref ( LvalueRef::bind(&raw const ( * self__ ) ) , LvalueRef ::bind ( r_ ) , ) ;
}
pub unsafe fn operator_bitor_158(
    __return: *mut std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_63_33__,
    r_: LvalueRef<CxxVector<i32>>,
    self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__ChunkBy___lambda_at_ranges_views_cxx23_cpp_63_33__ >,
) {
    let r_ = (r_.as_ptr() as *mut CxxVector<i32>);
    let self__ = (self__.as_ptr() as *mut std_ranges_views___adaptor__Partial_std_ranges_views__ChunkBy___lambda_at_ranges_views_cxx23_cpp_63_33__ );
    std_ranges_views___adaptor__Partial_std_ranges_views__ChunkBy___lambda_at_ranges_views_cxx23_cpp_63_33__ :: operator_call_2_class_std_vector_int__ref ( LvalueRef::bind(&raw const ( * self__ ) ) , __return , LvalueRef ::bind ( r_ ) , ) ;
    return;
}pub unsafe fn operator_bitor_159 ( r_: LvalueRef<CxxVector<i32> >, self__: RvalueRef<std_ranges_views___adaptor__Partial_std_ranges_views__AdjacentTransform_2____lambda_at_ranges_views_cxx23_cpp_82_24__ >, ) -> std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_82_24___2_{
    let r_ = (r_.as_ptr() as *mut CxxVector<i32>);
    let self__ = (self__.as_ptr() as *mut std_ranges_views___adaptor__Partial_std_ranges_views__AdjacentTransform_2____lambda_at_ranges_views_cxx23_cpp_82_24__ );
    return std_ranges_views___adaptor__Partial_std_ranges_views__AdjacentTransform_2____lambda_at_ranges_views_cxx23_cpp_82_24__ :: operator_call_2_class_std_vector_int__ref ( LvalueRef::bind(&raw const ( * self__ ) ) , LvalueRef ::bind ( r_ ) , ) ;
}
pub unsafe fn operator_bitor_160(
    r_: LvalueRef<CxxVector<i32>>,
    self__: LvalueRef<Const<std_ranges_views__AsRvalue>>,
) -> std_ranges_as_rvalue_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ {
    let r_ = (r_.as_ptr() as *mut CxxVector<i32>);
    let self__ = (self__.as_ptr() as *const std_ranges_views__AsRvalue);
    return std_ranges_views__AsRvalue::operator_call_1_class_std_vector_int__ref(
        LvalueRef::bind(&raw const (*self__)),
        LvalueRef::bind(r_),
    );
}
pub unsafe fn operator_bitor_161(
    r_: LvalueRef<CxxVector<i32>>,
    self__: LvalueRef<Const<std_ranges_views__AsConst>>,
) -> std_ranges_ref_view_const_std_vector_int__std_allocator_int___ {
    let r_ = (r_.as_ptr() as *mut CxxVector<i32>);
    let self__ = (self__.as_ptr() as *const std_ranges_views__AsConst);
    return std_ranges_views__AsConst::operator_call_1_class_std_vector_int__ref(
        LvalueRef::bind(&raw const (*self__)),
        LvalueRef::bind(r_),
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Take_ {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__AdjacentTransform_2__ {
    __empty: u8,
}
impl std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__AdjacentTransform_2__ {
    pub unsafe fn operator_call_1_class__lambda_at_ranges_views_cxx23_cpp_82_24_ ( this: LvalueRef<Const<Self>> , args_: RvalueRef<FnPtr<fn(i32 ,i32 ,) -> i32 > >, ) -> std_ranges_views___adaptor__Partial_std_ranges_views__AdjacentTransform_2____lambda_at_ranges_views_cxx23_cpp_82_24__{
        let this = (this.as_ptr() as *const std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__AdjacentTransform_2__ );
        let args_ = (args_.as_ptr() as *mut FnPtr<fn(i32, i32) -> i32>);
        return {
            let mut __v: std_ranges_views___adaptor__Partial_std_ranges_views__AdjacentTransform_2____lambda_at_ranges_views_cxx23_cpp_82_24__  = ZeroInitialization::zero_init();
            std_ranges_views___adaptor__Partial_std_ranges_views__AdjacentTransform_2____lambda_at_ranges_views_cxx23_cpp_82_24__::constructor_1_1(&raw mut __v, 0 , RvalueRef::bind(args_ )) ;
            __v
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Chunk_ {
    __empty: u8,
}
impl std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Chunk_ {
    pub unsafe fn operator_call_1_int(
        this: LvalueRef<Const<Self>>,
        args_: RvalueRef<i32>,
    ) -> std_ranges_views___adaptor__Partial_std_ranges_views__Chunk__int_ {
        let this = (this.as_ptr()
            as *const std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Chunk_);
        let args_ = (args_.as_ptr() as *mut i32);
        return {
            let mut __v: std_ranges_views___adaptor__Partial_std_ranges_views__Chunk__int_ =
                ZeroInitialization::zero_init();
            std_ranges_views___adaptor__Partial_std_ranges_views__Chunk__int_::constructor_1_1(
                &raw mut __v,
                0,
                RvalueRef::bind(args_),
            );
            __v
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Slide_ {
    __empty: u8,
}
impl std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Slide_ {
    pub unsafe fn operator_call_1_int(
        this: LvalueRef<Const<Self>>,
        args_: RvalueRef<i32>,
    ) -> std_ranges_views___adaptor__Partial_std_ranges_views__Slide__int_ {
        let this = (this.as_ptr()
            as *const std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Slide_);
        let args_ = (args_.as_ptr() as *mut i32);
        return {
            let mut __v: std_ranges_views___adaptor__Partial_std_ranges_views__Slide__int_ =
                ZeroInitialization::zero_init();
            std_ranges_views___adaptor__Partial_std_ranges_views__Slide__int_::constructor_1_1(
                &raw mut __v,
                0,
                RvalueRef::bind(args_),
            );
            __v
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__ChunkBy_ {
    __empty: u8,
}
impl std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__ChunkBy_ {
    pub unsafe fn operator_call_1_class__lambda_at_ranges_views_cxx23_cpp_63_33_ ( this: LvalueRef<Const<Self>> , args_: RvalueRef<FnPtr<fn(i32 ,i32 ,) -> bool > >, ) -> std_ranges_views___adaptor__Partial_std_ranges_views__ChunkBy___lambda_at_ranges_views_cxx23_cpp_63_33__{
        let this = (this.as_ptr()
            as *const std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__ChunkBy_);
        let args_ = (args_.as_ptr() as *mut FnPtr<fn(i32, i32) -> bool>);
        return {
            let mut __v: std_ranges_views___adaptor__Partial_std_ranges_views__ChunkBy___lambda_at_ranges_views_cxx23_cpp_63_33__  = ZeroInitialization::zero_init();
            std_ranges_views___adaptor__Partial_std_ranges_views__ChunkBy___lambda_at_ranges_views_cxx23_cpp_63_33__::constructor_1_1(&raw mut __v, 0 , RvalueRef::bind(args_ )) ;
            __v
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Stride_ {
    __empty: u8,
}
impl std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Stride_ {
    pub unsafe fn operator_call_1_int(
        this: LvalueRef<Const<Self>>,
        args_: RvalueRef<i32>,
    ) -> std_ranges_views___adaptor__Partial_std_ranges_views__Stride__int_ {
        let this = (this.as_ptr()
            as *const std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Stride_);
        let args_ = (args_.as_ptr() as *mut i32);
        return {
            let mut __v: std_ranges_views___adaptor__Partial_std_ranges_views__Stride__int_ =
                ZeroInitialization::zero_init();
            std_ranges_views___adaptor__Partial_std_ranges_views__Stride__int_::constructor_1_1(
                &raw mut __v,
                0,
                RvalueRef::bind(args_),
            );
            __v
        };
    }
}
impl std_ranges_views___adaptor__Partial_std_ranges_views__Chunk__int_ {}
impl std_ranges_views___adaptor__Partial_std_ranges_views__Slide__int_ {}
impl std_ranges_views___adaptor__Partial_std_ranges_views__Stride__int_ {}
impl std_ranges_views___adaptor__Partial_std_ranges_views__ChunkBy___lambda_at_ranges_views_cxx23_cpp_63_33__ { }
impl std_ranges_views___adaptor__Partial_std_ranges_views__AdjacentTransform_2____lambda_at_ranges_views_cxx23_cpp_82_24__ { }
impl std_ranges_ref_view_std_vector_int__std_allocator_int___ {
    pub unsafe fn constructor_1_1(this: *mut Self, t_: LvalueRef<CxxVector<i32>>) {
        let t_ = (t_.as_ptr() as *mut CxxVector<i32>);
        (&raw mut (*this).__base).write(<std_ranges_view_interface_std_ranges_ref_view_std_vector_int__std_allocator_int____ >::default() );
        (&raw mut (*this)._M_r).write((t_));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_ref_view_std_vector_int__std_allocator_int___ {
    pub __base: std_ranges_view_interface_std_ranges_ref_view_std_vector_int__std_allocator_int____,
    _M_r: *mut CxxVector<i32>,
}
impl Upcast<std_ranges_view_interface_std_ranges_ref_view_std_vector_int__std_allocator_int____>
    for std_ranges_ref_view_std_vector_int__std_allocator_int___
{
    unsafe fn upcast(
        __p: *mut std_ranges_ref_view_std_vector_int__std_allocator_int___,
    ) -> *mut std_ranges_view_interface_std_ranges_ref_view_std_vector_int__std_allocator_int____
    {
        (base_ptr!(__p, __base) as *mut std_ranges_view_interface_std_ranges_ref_view_std_vector_int__std_allocator_int____ )
    }
}
impl Downcast<std_ranges_ref_view_std_vector_int__std_allocator_int___>
    for std_ranges_view_interface_std_ranges_ref_view_std_vector_int__std_allocator_int____
{
    unsafe fn downcast(
        __p: *mut std_ranges_view_interface_std_ranges_ref_view_std_vector_int__std_allocator_int____,
    ) -> *mut std_ranges_ref_view_std_vector_int__std_allocator_int___ {
        (derived_ptr!(
            __p,
            std_ranges_ref_view_std_vector_int__std_allocator_int___,
            __base
        ) as *mut std_ranges_ref_view_std_vector_int__std_allocator_int___)
    }
}
impl std_ranges_ref_view_std_vector_int__std_allocator_int___ {
    pub unsafe fn begin(this: LvalueRef<Const<Self>>, __return: *mut RandomAccessIterator<i32>) {
        let this =
            (this.as_ptr() as *const std_ranges_ref_view_std_vector_int__std_allocator_int___);
        std_ranges___access__Begin::operator_call_2_class_std_vector_int__ref(
            LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_121))),
            __return,
            LvalueRef::bind(&mut (*(*this)._M_r)),
        );
        return;
    }
    pub unsafe fn end(this: LvalueRef<Const<Self>>, __return: *mut RandomAccessIterator<i32>) {
        let this =
            (this.as_ptr() as *const std_ranges_ref_view_std_vector_int__std_allocator_int___);
        std_ranges___access__End::operator_call_2_class_std_vector_int__ref(
            LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_122))),
            __return,
            LvalueRef::bind(&mut (*(*this)._M_r)),
        );
        return;
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this =
            (this.as_ptr() as *const std_ranges_ref_view_std_vector_int__std_allocator_int___);
        return std_ranges___access__Size::operator_call_2_class_std_vector_int__ref(
            LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut size_123))),
            LvalueRef::bind(&mut (*(*this)._M_r)),
        );
    }
}
impl std_ranges_ref_view_std_vector_char__std_allocator_char___ {
    pub unsafe fn constructor_1_1(this: *mut Self, t_: LvalueRef<CxxVector<libc::c_char>>) {
        let t_ = (t_.as_ptr() as *mut CxxVector<libc::c_char>);
        (&raw mut (*this).__base).write(<std_ranges_view_interface_std_ranges_ref_view_std_vector_char__std_allocator_char____ >::default() );
        (&raw mut (*this)._M_r).write((t_));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_ref_view_std_vector_char__std_allocator_char___ {
    pub __base:
        std_ranges_view_interface_std_ranges_ref_view_std_vector_char__std_allocator_char____,
    _M_r: *mut CxxVector<libc::c_char>,
}
impl Upcast<std_ranges_view_interface_std_ranges_ref_view_std_vector_char__std_allocator_char____>
    for std_ranges_ref_view_std_vector_char__std_allocator_char___
{
    unsafe fn upcast(
        __p: *mut std_ranges_ref_view_std_vector_char__std_allocator_char___,
    ) -> *mut std_ranges_view_interface_std_ranges_ref_view_std_vector_char__std_allocator_char____
    {
        (base_ptr!(__p, __base) as *mut std_ranges_view_interface_std_ranges_ref_view_std_vector_char__std_allocator_char____ )
    }
}
impl Downcast<std_ranges_ref_view_std_vector_char__std_allocator_char___>
    for std_ranges_view_interface_std_ranges_ref_view_std_vector_char__std_allocator_char____
{
    unsafe fn downcast(
        __p: *mut std_ranges_view_interface_std_ranges_ref_view_std_vector_char__std_allocator_char____,
    ) -> *mut std_ranges_ref_view_std_vector_char__std_allocator_char___ {
        (derived_ptr!(
            __p,
            std_ranges_ref_view_std_vector_char__std_allocator_char___,
            __base
        ) as *mut std_ranges_ref_view_std_vector_char__std_allocator_char___)
    }
}
impl std_ranges_ref_view_std_vector_char__std_allocator_char___ {
    pub unsafe fn begin(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<libc::c_char>,
    ) {
        let this =
            (this.as_ptr() as *const std_ranges_ref_view_std_vector_char__std_allocator_char___);
        std_ranges___access__Begin::operator_call_2_class_std_vector_char__ref(
            LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_121))),
            __return,
            LvalueRef::bind(&mut (*(*this)._M_r)),
        );
        return;
    }
    pub unsafe fn end(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<libc::c_char>,
    ) {
        let this =
            (this.as_ptr() as *const std_ranges_ref_view_std_vector_char__std_allocator_char___);
        std_ranges___access__End::operator_call_2_class_std_vector_char__ref(
            LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_122))),
            __return,
            LvalueRef::bind(&mut (*(*this)._M_r)),
        );
        return;
    }
    pub unsafe fn empty(this: LvalueRef<Const<Self>>) -> bool {
        let this =
            (this.as_ptr() as *const std_ranges_ref_view_std_vector_char__std_allocator_char___);
        return std_ranges___access__Empty::operator_call_2_class_std_vector_char__ref(
            LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut empty_124))),
            LvalueRef::bind(&mut (*(*this)._M_r)),
        );
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this =
            (this.as_ptr() as *const std_ranges_ref_view_std_vector_char__std_allocator_char___);
        return std_ranges___access__Size::operator_call_2_class_std_vector_char__ref(
            LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut size_123))),
            LvalueRef::bind(&mut (*(*this)._M_r)),
        );
    }
}
impl std_ranges_ref_view_const_std_vector_int__std_allocator_int___ {
    pub unsafe fn constructor_1_1(this: *mut Self, t_: LvalueRef<Const<CxxVector<i32>>>) {
        let t_ = (t_.as_ptr() as *const CxxVector<i32>);
        (&raw mut (*this).__base).write(<std_ranges_view_interface_std_ranges_ref_view_const_std_vector_int__std_allocator_int____ >::default() );
        (&raw mut (*this)._M_r).write((t_));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_ref_view_const_std_vector_int__std_allocator_int___ {
    pub __base:
        std_ranges_view_interface_std_ranges_ref_view_const_std_vector_int__std_allocator_int____,
    _M_r: *const CxxVector<i32>,
}
impl
    Upcast<
        std_ranges_view_interface_std_ranges_ref_view_const_std_vector_int__std_allocator_int____,
    > for std_ranges_ref_view_const_std_vector_int__std_allocator_int___
{
    unsafe fn upcast(__p: *mut std_ranges_ref_view_const_std_vector_int__std_allocator_int___ ) -> *mut std_ranges_view_interface_std_ranges_ref_view_const_std_vector_int__std_allocator_int____{
        (base_ptr!(__p, __base) as *mut std_ranges_view_interface_std_ranges_ref_view_const_std_vector_int__std_allocator_int____ )
    }
}
impl Downcast<std_ranges_ref_view_const_std_vector_int__std_allocator_int___>
    for std_ranges_view_interface_std_ranges_ref_view_const_std_vector_int__std_allocator_int____
{
    unsafe fn downcast(
        __p: *mut std_ranges_view_interface_std_ranges_ref_view_const_std_vector_int__std_allocator_int____,
    ) -> *mut std_ranges_ref_view_const_std_vector_int__std_allocator_int___ {
        (derived_ptr!(
            __p,
            std_ranges_ref_view_const_std_vector_int__std_allocator_int___,
            __base
        ) as *mut std_ranges_ref_view_const_std_vector_int__std_allocator_int___)
    }
}
impl std_ranges_ref_view_const_std_vector_int__std_allocator_int___ {
    pub unsafe fn begin(this: LvalueRef<Const<Self>>, __return: *mut RandomAccessIterator<i32>) {
        let this = (this.as_ptr()
            as *const std_ranges_ref_view_const_std_vector_int__std_allocator_int___);
        std_ranges___access__Begin::operator_call_2_const_class_std_vector_int__ref(
            LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_121))),
            __return,
            LvalueRef::bind(&(*(*this)._M_r)),
        );
        return;
    }
    pub unsafe fn end(this: LvalueRef<Const<Self>>, __return: *mut RandomAccessIterator<i32>) {
        let this = (this.as_ptr()
            as *const std_ranges_ref_view_const_std_vector_int__std_allocator_int___);
        std_ranges___access__End::operator_call_2_const_class_std_vector_int__ref(
            LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_122))),
            __return,
            LvalueRef::bind(&(*(*this)._M_r)),
        );
        return;
    }
}
pub static mut _S_has_simple_call_op_162: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views__All {
    pub __base: std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__All_,
}
impl Upcast<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__All_>
    for std_ranges_views__All
{
    unsafe fn upcast(
        __p: *mut std_ranges_views__All,
    ) -> *mut std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__All_ {
        (base_ptr!(__p, __base)
            as *mut std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__All_)
    }
}
impl Downcast<std_ranges_views__All>
    for std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__All_
{
    unsafe fn downcast(
        __p: *mut std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__All_,
    ) -> *mut std_ranges_views__All {
        (derived_ptr!(__p, std_ranges_views__All, __base) as *mut std_ranges_views__All)
    }
}
impl std_ranges_views__All {
    pub unsafe fn _S_noexcept_1_class_std_vector_int__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn _S_noexcept_1_class_std_vector_char__ref() -> bool {
        {
            {
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn _S_noexcept_1_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int_____()
    -> bool {
        {
            return true;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_vector_int__ref(
        this: LvalueRef<Const<Self>>,
        r_: LvalueRef<CxxVector<i32>>,
    ) -> std_ranges_ref_view_std_vector_int__std_allocator_int___ {
        let this = (this.as_ptr() as *const std_ranges_views__All);
        let r_ = (r_.as_ptr() as *mut CxxVector<i32>);
        {
            {
                return {
                    let mut __v: std_ranges_ref_view_std_vector_int__std_allocator_int___ =
                        ZeroInitialization::zero_init();
                    std_ranges_ref_view_std_vector_int__std_allocator_int___::constructor_1_1(
                        &raw mut __v,
                        LvalueRef::bind(r_),
                    );
                    __v
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn operator_call_2_class_std_vector_char__ref(
        this: LvalueRef<Const<Self>>,
        r_: LvalueRef<CxxVector<libc::c_char>>,
    ) -> std_ranges_ref_view_std_vector_char__std_allocator_char___ {
        let this = (this.as_ptr() as *const std_ranges_views__All);
        let r_ = (r_.as_ptr() as *mut CxxVector<libc::c_char>);
        {
            {
                return {
                    let mut __v: std_ranges_ref_view_std_vector_char__std_allocator_char___ =
                        ZeroInitialization::zero_init();
                    std_ranges_ref_view_std_vector_char__std_allocator_char___::constructor_1_1(
                        &raw mut __v,
                        LvalueRef::bind(r_),
                    );
                    __v
                };
            }
        }
        panic!("ub: non-void function does not return a value")
    }    pub unsafe fn operator_call_2_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int_____ ( this: LvalueRef<Const<Self>> , r_: RvalueRef<std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ >, ) -> std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_{
        let this = (this.as_ptr() as *const std_ranges_views__All);
        let r_ = (r_.as_ptr() as *mut std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ );
        {
            return (*r_).clone();
        }
        panic!("ub: non-void function does not return a value")
    }
}
pub static mut all_163: std::cell::LazyCell<std_ranges_views__All> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__All>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign)]
pub struct std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____
{
    _M_offset: i64,
}
impl std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        other_: RvalueRef<std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____ >,
    ) {
        let other_ = (other_.as_ptr() as *mut std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____ );
        (&raw mut (*this)._M_offset).write((-1_i32 as i64));
        assign!((*this) = RvalueRef((*other_)));
    }
    pub unsafe fn _M_has_value(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____ );
        return (((*this)._M_offset) >= (0_i64));
    }
    pub unsafe fn _M_get(
        this: LvalueRef<Const<Self>>,
        __return: *mut RandomAccessIterator<i32>,
        r_: LvalueRef<std_ranges_ref_view_std_vector_int__std_allocator_int___>,
    ) {
        let this = (this.as_ptr() as *const std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____ );
        let r_ = (r_.as_ptr() as *mut std_ranges_ref_view_std_vector_int__std_allocator_int___);
        let mut __do_while = true;
        'loop_: while __do_while || (false) {
            __do_while = false;
            {}
        }
        {
            temporary!(__tmp_8: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            Addition::addition((__return), (temporary!(__tmp_8, std_ranges___access__Begin :: operator_call_2_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_121)) ) , &raw mut __tmp_8 , LvalueRef ::bind ( r_ ) , ) )).bind_lvalue_const(), (&(( ( * this ) . _M_offset as isize ) )).bind_lvalue_const())
        };
        return;
    }
    pub unsafe fn _M_set(
        this: LvalueRef<Self>,
        r_: LvalueRef<std_ranges_ref_view_std_vector_int__std_allocator_int___>,
        it_: LvalueRef<Const<RandomAccessIterator<i32>>>,
    ) {
        let this = (this.as_ptr() as *mut std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____ );
        let r_ = (r_.as_ptr() as *mut std_ranges_ref_view_std_vector_int__std_allocator_int___);
        let it_ = (it_.as_ptr() as *const RandomAccessIterator<i32>);
        let mut __do_while = true;
        'loop_: while __do_while || (false) {
            __do_while = false;
            {}
        }
        {
            temporary!(__tmp_10: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            ( * this ) . _M_offset = ( ( match ((temporary!(__tmp_10, std_ranges___access__Begin :: operator_call_2_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_121)) ) , &raw mut __tmp_10 , LvalueRef ::bind ( r_ ) , ) ) as *const RandomAccessIterator<i32> ),) { (tmp_9_,) => { {let mut __r: isize = 0; Subtraction::subtraction(&raw mut __r, (it_ ).bind_lvalue_const(), (tmp_9_ ).bind_lvalue_const()); __r} } } ) as i64 )
        };
    }
}
impl MoveAssignable for std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____ { unsafe fn move_assign ( this: LvalueRef<Self> , other_: RvalueRef<std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____ >, ) -> LvalueRef<std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____ > { let this = (this.as_ptr() as *mut std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____ ); let other_ = (other_.as_ptr() as *mut std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____ ); ( * this ) . _M_offset = ( * other_ ) . _M_offset ;
( * other_ ) . _M_offset = ( - 1_i32 as i64 ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl Default for std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____ { fn default() -> Self { unsafe { std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____ { _M_offset : ( - 1_i32 as i64 ) , } } } }
pub static mut __is_empty_view_164: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut __is_empty_view_165: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut __is_basic_string_view_166: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut __is_iota_view_167: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub static mut _S_arity_168: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 2 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views__Take {
    pub __base: std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Take_,
}
impl Upcast<std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Take_>
    for std_ranges_views__Take
{
    unsafe fn upcast(
        __p: *mut std_ranges_views__Take,
    ) -> *mut std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Take_ {
        (base_ptr!(__p, __base)
            as *mut std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Take_)
    }
}
impl Downcast<std_ranges_views__Take>
    for std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Take_
{
    unsafe fn downcast(
        __p: *mut std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Take_,
    ) -> *mut std_ranges_views__Take {
        (derived_ptr!(__p, std_ranges_views__Take, __base) as *mut std_ranges_views__Take)
    }
}
impl std_ranges_views__Take {
    pub unsafe fn operator_call_1_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int______long ( this: LvalueRef<Const<Self>> , r_: RvalueRef<std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ >, mut n_ : i64 , ) -> std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_{
        let this = (this.as_ptr() as *const std_ranges_views__Take);
        let r_ = (r_.as_ptr() as *mut std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ );
        {
            {
                {
                    temporary!(__tmp_12: i64 = ZeroInitialization::zero_init());
                    n_ = ( * match ((temporary!(__tmp_12 = std_ranges___distance_fn :: operator_call_3_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int______ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut distance_134)) ) , LvalueRef ::bind ( r_ ) , ) ) as *const i64 ),) { (tmp_11_,) => { {let __a: *const _ = (tmp_11_ ); let __b: *const _ = (& mut n_ ); if LessThanComparable::is_less(__b.bind_lvalue_const(), __a.bind_lvalue_const()) { __b } else { __a }} } } )
                };
                object!(begin_, (RandomAccessIterator<i32>), |begin_| {
                    std_ranges___access__Begin :: operator_call_2_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int______ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_121)) ) , begin_ , LvalueRef ::bind ( r_ ) , )
                });
                object!(
                    end_,
                    (RandomAccessIterator<i32>),
                    |end_| Addition::addition(
                        (end_),
                        (&mut begin_).bind_lvalue_const(),
                        (&(n_ as isize)).bind_lvalue_const()
                    )
                );
                {
                    {
                        {
                            {
                                temporary!(__tmp_13: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                                temporary!(__tmp_14: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                                return {
                                    let mut __v: std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_  = ZeroInitialization::zero_init();
                                    std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_::constructor_2_1(&raw mut __v, ParameterObject::bind(temporary!(__tmp_13, Constructor::construct((&raw mut __tmp_13), ((& mut begin_ ).bind_lvalue_const(),)) )) , ParameterObject::bind(temporary!(__tmp_14, Constructor::construct((&raw mut __tmp_14), ((& mut end_ ).bind_lvalue_const(),)) )) ) ;
                                    __v
                                };
                            };
                        }
                    }
                }
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
pub static mut take_169: std::cell::LazyCell<std_ranges_views__Take> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__Take>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views__Counted {
    __empty: u8,
}
impl std_ranges_views__Counted {
    pub unsafe fn operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___(
        this: LvalueRef<Const<Self>>,
        i_: ParameterObject<RandomAccessIterator<i32>>,
        mut n_: i64,
    ) -> std_span_int__18446744073709551615_ {
        let i_ = (i_.as_ptr() as *mut RandomAccessIterator<i32>);
        let this = (this.as_ptr() as *const std_ranges_views__Counted);
        {
            return {
                let mut __v: std_span_int__18446744073709551615_ = ZeroInitialization::zero_init();
                std_span_int__18446744073709551615_::constructor_2_1(
                    &raw mut __v,
                    __normal_iterator_std___to_address_170(LvalueRef::bind(i_)),
                    (n_ as usize),
                );
                __v
            };
        }
        panic!("ub: non-void function does not return a value")
    }
}
pub static mut counted_171: std::cell::LazyCell<std_ranges_views__Counted> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__Counted>::default() });
pub static mut elements_172: std::cell::LazyCell<std_ranges_views__Elements_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__Elements_0_>::default() });
pub static mut elements_173: std::cell::LazyCell<std_ranges_views__Elements_1_> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__Elements_1_>::default() });
pub unsafe fn __tuple_transform_174 ( f_: LvalueRef<Const<std_ranges___access__Begin >>, tuple_: LvalueRef<Const<std_tuple_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ >>, ) -> std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____{
    let f_ = (f_.as_ptr() as *const std_ranges___access__Begin);
    let tuple_ = (tuple_.as_ptr() as *const std_tuple_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ );
    return {
        temporary!(__tmp_15: FnPtr<Generic> = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_15 = lambda! ( Generic , { let f_ : *const std_ranges___access__Begin = f_ ;
} , | elts__0: LvalueRef<Const<std_ranges_ref_view_std_vector_int__std_allocator_int___ >>, elts__1: LvalueRef<Const<std_ranges_ref_view_std_vector_char__std_allocator_char___ >>, | -> std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ { let elts__0 = (elts__0.as_ptr() as *const std_ranges_ref_view_std_vector_int__std_allocator_int___ ); let elts__1 = (elts__1.as_ptr() as *const std_ranges_ref_view_std_vector_char__std_allocator_char___ ); return { temporary!(__tmp_16: RandomAccessIterator<i32> = ZeroInitialization::zero_init());temporary!(__tmp_17: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());{ let mut __v: std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____  = ZeroInitialization::zero_init(); std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____::constructor_3_2(&raw mut __v, RvalueRef::bind(temporary!(__tmp_16, __invoke_3 ( &raw mut __tmp_16 , LvalueRef ::bind ( f_ ) , LvalueRef ::bind ( elts__0 ) , ) ) ), RvalueRef::bind(temporary!(__tmp_17, __invoke_4 ( &raw mut __tmp_17 , LvalueRef ::bind ( f_ ) , LvalueRef ::bind ( elts__1 ) , ) ) )) ;
__v } } ;
} ) );
            apply_87(RvalueRef::bind(&mut __tmp_15), LvalueRef::bind(tuple_))
        })
    };
}
pub unsafe fn __tuple_transform_175(
    f_: LvalueRef<FnPtr<Generic>>,
    tuple_: LvalueRef<Const<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >>,
) -> std_tuple_int_ref__char_ref_ {
    let f_ = (f_.as_ptr() as *mut FnPtr<Generic>);
    let tuple_ = (tuple_.as_ptr() as *const std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ );
    return {
        temporary!(__tmp_18: FnPtr<Generic> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_18 = lambda!(
                    Generic,
                    {
                        let f_: *mut FnPtr<Generic> = f_;
                    },
                    |elts__0: LvalueRef<Const<RandomAccessIterator<i32>>>,
                     elts__1: LvalueRef<Const<RandomAccessIterator<libc::c_char>>>|
                     -> std_tuple_int_ref__char_ref_ {
                        let elts__0 = (elts__0.as_ptr() as *const RandomAccessIterator<i32>);
                        let elts__1 =
                            (elts__1.as_ptr() as *const RandomAccessIterator<libc::c_char>);
                        return {
                            let mut __v: std_tuple_int_ref__char_ref_ =
                                ZeroInitialization::zero_init();
                            std_tuple_int_ref__char_ref_::constructor_2_1(
                                &raw mut __v,
                                LvalueRef::bind(
                                    ((__invoke_6(LvalueRef::bind(f_), LvalueRef::bind(elts__0)))
                                        .as_ptr() as *mut i32),
                                ),
                                LvalueRef::bind(
                                    ((__invoke_7(LvalueRef::bind(f_), LvalueRef::bind(elts__1)))
                                        .as_ptr()
                                        as *mut libc::c_char),
                                ),
                            );
                            __v
                        };
                    }
                )
            );
            apply_88(RvalueRef::bind(&mut __tmp_18), LvalueRef::bind(tuple_))
        })
    };
}
pub unsafe fn __tuple_transform_176(
    f_: LvalueRef<Const<std_ranges___access__Size>>,
    tuple_: LvalueRef<Const<std_tuple_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ >>,
) -> std_tuple_unsigned_long__unsigned_long_ {
    let f_ = (f_.as_ptr() as *const std_ranges___access__Size);
    let tuple_ = (tuple_.as_ptr() as *const std_tuple_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ );
    return {
        temporary!(__tmp_19: FnPtr<Generic> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_19 = lambda!(
                    Generic,
                    {
                        let f_: *const std_ranges___access__Size = f_;
                    },
                    |elts__0: LvalueRef<
                        Const<std_ranges_ref_view_std_vector_int__std_allocator_int___>,
                    >,
                     elts__1: LvalueRef<
                        Const<std_ranges_ref_view_std_vector_char__std_allocator_char___>,
                    >|
                     -> std_tuple_unsigned_long__unsigned_long_ {
                        let elts__0 = (elts__0.as_ptr()
                            as *const std_ranges_ref_view_std_vector_int__std_allocator_int___);
                        let elts__1 = (elts__1.as_ptr()
                            as *const std_ranges_ref_view_std_vector_char__std_allocator_char___);
                        return {
                            temporary!(__tmp_20: u64 = ZeroInitialization::zero_init());
                            temporary!(__tmp_21: u64 = ZeroInitialization::zero_init());
                            {
                                let mut __v: std_tuple_unsigned_long__unsigned_long_ =
                                    ZeroInitialization::zero_init();
                                std_tuple_unsigned_long__unsigned_long_::constructor_3_1(
                                    &raw mut __v,
                                    RvalueRef::bind(temporary!(
                                        __tmp_20 = __invoke_9(
                                            LvalueRef::bind(f_),
                                            LvalueRef::bind(elts__0),
                                        )
                                    )),
                                    RvalueRef::bind(temporary!(
                                        __tmp_21 = __invoke_10(
                                            LvalueRef::bind(f_),
                                            LvalueRef::bind(elts__1),
                                        )
                                    )),
                                );
                                __v
                            }
                        };
                    }
                )
            );
            apply_89(RvalueRef::bind(&mut __tmp_19), LvalueRef::bind(tuple_))
        })
    };
}
pub unsafe fn __tuple_transform_177(
    f_: LvalueRef<FnPtr<Generic>>,
    tuple_: LvalueRef<Const<[RandomAccessIterator<i32>; 2]>>,
) -> std_tuple_int_ref__int_ref_ {
    let f_ = (f_.as_ptr() as *mut FnPtr<Generic>);
    let tuple_ = (tuple_.as_ptr() as *const [RandomAccessIterator<i32>; 2]);
    return {
        temporary!(__tmp_22: FnPtr<Generic> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_22 = lambda!(
                    Generic,
                    {
                        let f_: *mut FnPtr<Generic> = f_;
                    },
                    |elts__0: LvalueRef<Const<RandomAccessIterator<i32>>>,
                     elts__1: LvalueRef<Const<RandomAccessIterator<i32>>>|
                     -> std_tuple_int_ref__int_ref_ {
                        let elts__0 = (elts__0.as_ptr() as *const RandomAccessIterator<i32>);
                        let elts__1 = (elts__1.as_ptr() as *const RandomAccessIterator<i32>);
                        return {
                            let mut __v: std_tuple_int_ref__int_ref_ =
                                ZeroInitialization::zero_init();
                            std_tuple_int_ref__int_ref_::constructor_2_1(
                                &raw mut __v,
                                LvalueRef::bind(
                                    ((__invoke_21(LvalueRef::bind(f_), LvalueRef::bind(elts__0)))
                                        .as_ptr() as *mut i32),
                                ),
                                LvalueRef::bind(
                                    ((__invoke_21(LvalueRef::bind(f_), LvalueRef::bind(elts__1)))
                                        .as_ptr() as *mut i32),
                                ),
                            );
                            __v
                        };
                    }
                )
            );
            apply_93(RvalueRef::bind(&mut __tmp_22), LvalueRef::bind(tuple_))
        })
    };
}
pub unsafe fn __tuple_transform_178(
    f_: LvalueRef<FnPtr<Generic>>,
    tuple_: LvalueRef<Const<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >>,
) -> std_tuple_int_ref__char_ref_ {
    let f_ = (f_.as_ptr() as *mut FnPtr<Generic>);
    let tuple_ = (tuple_.as_ptr() as *const std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ );
    return {
        temporary!(__tmp_23: FnPtr<Generic> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_23 = lambda!(
                    Generic,
                    {
                        let f_: *mut FnPtr<Generic> = f_;
                    },
                    |elts__0: LvalueRef<Const<RandomAccessIterator<i32>>>,
                     elts__1: LvalueRef<Const<RandomAccessIterator<libc::c_char>>>|
                     -> std_tuple_int_ref__char_ref_ {
                        let elts__0 = (elts__0.as_ptr() as *const RandomAccessIterator<i32>);
                        let elts__1 =
                            (elts__1.as_ptr() as *const RandomAccessIterator<libc::c_char>);
                        return {
                            let mut __v: std_tuple_int_ref__char_ref_ =
                                ZeroInitialization::zero_init();
                            std_tuple_int_ref__char_ref_::constructor_2_1(
                                &raw mut __v,
                                LvalueRef::bind(
                                    ((__invoke_23(LvalueRef::bind(f_), LvalueRef::bind(elts__0)))
                                        .as_ptr() as *mut i32),
                                ),
                                LvalueRef::bind(
                                    ((__invoke_24(LvalueRef::bind(f_), LvalueRef::bind(elts__1)))
                                        .as_ptr()
                                        as *mut libc::c_char),
                                ),
                            );
                            __v
                        };
                    }
                )
            );
            apply_94(RvalueRef::bind(&mut __tmp_23), LvalueRef::bind(tuple_))
        })
    };
}
pub unsafe fn __tuple_transform_179(
    f_: LvalueRef<Const<std_ranges___imove__IterMove>>,
    tuple_: LvalueRef<Const<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >>,
) -> std_tuple_int_refref__char_refref_ {
    let f_ = (f_.as_ptr() as *const std_ranges___imove__IterMove);
    let tuple_ = (tuple_.as_ptr() as *const std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ );
    return {
        temporary!(__tmp_24: FnPtr<Generic> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_24 = lambda!(
                    Generic,
                    {
                        let f_: *const std_ranges___imove__IterMove = f_;
                    },
                    |elts__0: LvalueRef<Const<RandomAccessIterator<i32>>>,
                     elts__1: LvalueRef<Const<RandomAccessIterator<libc::c_char>>>|
                     -> std_tuple_int_refref__char_refref_ {
                        let elts__0 = (elts__0.as_ptr() as *const RandomAccessIterator<i32>);
                        let elts__1 =
                            (elts__1.as_ptr() as *const RandomAccessIterator<libc::c_char>);
                        return {
                            let mut __v: std_tuple_int_refref__char_refref_ =
                                ZeroInitialization::zero_init();
                            std_tuple_int_refref__char_refref_::constructor_3_1(
                                &raw mut __v,
                                RvalueRef::bind(
                                    ((__invoke_28(LvalueRef::bind(f_), LvalueRef::bind(elts__0)))
                                        .as_ptr() as *mut i32),
                                ),
                                RvalueRef::bind(
                                    ((__invoke_29(LvalueRef::bind(f_), LvalueRef::bind(elts__1)))
                                        .as_ptr()
                                        as *mut libc::c_char),
                                ),
                            );
                            __v
                        };
                    }
                )
            );
            apply_95(RvalueRef::bind(&mut __tmp_24), LvalueRef::bind(tuple_))
        })
    };
}
pub unsafe fn __tuple_transform_180(
    f_: LvalueRef<FnPtr<Generic>>,
    tuple_: LvalueRef<Const<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >>,
) -> std_tuple_int_ref__char_ref_ {
    let f_ = (f_.as_ptr() as *mut FnPtr<Generic>);
    let tuple_ = (tuple_.as_ptr() as *const std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ );
    return {
        temporary!(__tmp_25: FnPtr<Generic> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_25 = lambda!(
                    Generic,
                    {
                        let f_: *mut FnPtr<Generic> = f_;
                    },
                    |elts__0: LvalueRef<Const<RandomAccessIterator<i32>>>,
                     elts__1: LvalueRef<Const<RandomAccessIterator<libc::c_char>>>|
                     -> std_tuple_int_ref__char_ref_ {
                        let elts__0 = (elts__0.as_ptr() as *const RandomAccessIterator<i32>);
                        let elts__1 =
                            (elts__1.as_ptr() as *const RandomAccessIterator<libc::c_char>);
                        return {
                            let mut __v: std_tuple_int_ref__char_ref_ =
                                ZeroInitialization::zero_init();
                            std_tuple_int_ref__char_ref_::constructor_2_1(
                                &raw mut __v,
                                LvalueRef::bind(
                                    ((__invoke_35(LvalueRef::bind(f_), LvalueRef::bind(elts__0)))
                                        .as_ptr() as *mut i32),
                                ),
                                LvalueRef::bind(
                                    ((__invoke_36(LvalueRef::bind(f_), LvalueRef::bind(elts__1)))
                                        .as_ptr()
                                        as *mut libc::c_char),
                                ),
                            );
                            __v
                        };
                    }
                )
            );
            apply_98(RvalueRef::bind(&mut __tmp_25), LvalueRef::bind(tuple_))
        })
    };
}
pub unsafe fn __tuple_transform_181(
    f_: LvalueRef<FnPtr<Generic>>,
    tuple_: LvalueRef<Const<[RandomAccessIterator<i32>; 2]>>,
) -> std_tuple_int_ref__int_ref_ {
    let f_ = (f_.as_ptr() as *mut FnPtr<Generic>);
    let tuple_ = (tuple_.as_ptr() as *const [RandomAccessIterator<i32>; 2]);
    return {
        temporary!(__tmp_26: FnPtr<Generic> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_26 = lambda!(
                    Generic,
                    {
                        let f_: *mut FnPtr<Generic> = f_;
                    },
                    |elts__0: LvalueRef<Const<RandomAccessIterator<i32>>>,
                     elts__1: LvalueRef<Const<RandomAccessIterator<i32>>>|
                     -> std_tuple_int_ref__int_ref_ {
                        let elts__0 = (elts__0.as_ptr() as *const RandomAccessIterator<i32>);
                        let elts__1 = (elts__1.as_ptr() as *const RandomAccessIterator<i32>);
                        return {
                            let mut __v: std_tuple_int_ref__int_ref_ =
                                ZeroInitialization::zero_init();
                            std_tuple_int_ref__int_ref_::constructor_2_1(
                                &raw mut __v,
                                LvalueRef::bind(
                                    ((__invoke_40(LvalueRef::bind(f_), LvalueRef::bind(elts__0)))
                                        .as_ptr() as *mut i32),
                                ),
                                LvalueRef::bind(
                                    ((__invoke_40(LvalueRef::bind(f_), LvalueRef::bind(elts__1)))
                                        .as_ptr() as *mut i32),
                                ),
                            );
                            __v
                        };
                    }
                )
            );
            apply_100(RvalueRef::bind(&mut __tmp_26), LvalueRef::bind(tuple_))
        })
    };
}
pub unsafe fn __tuple_for_each_182(
    f_: LvalueRef<FnPtr<Generic>>,
    tuple_: LvalueRef<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >,
) {
    let f_ = (f_.as_ptr() as *mut FnPtr<Generic>);
    let tuple_ = (tuple_.as_ptr() as *mut std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ );
    {
        temporary!(__tmp_27: FnPtr<Generic> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_27 = lambda!(
                    Generic,
                    {
                        let f_: *mut FnPtr<Generic> = f_;
                    },
                    |elts__0: LvalueRef<RandomAccessIterator<i32>>,
                     elts__1: LvalueRef<RandomAccessIterator<libc::c_char>>| {
                        let elts__0 = (elts__0.as_ptr() as *mut RandomAccessIterator<i32>);
                        let elts__1 = (elts__1.as_ptr() as *mut RandomAccessIterator<libc::c_char>);
                        {
                            __invoke_16(LvalueRef::bind(f_), LvalueRef::bind(elts__0));
                            __invoke_15(LvalueRef::bind(f_), LvalueRef::bind(elts__1))
                        };
                    }
                )
            );
            apply_91(RvalueRef::bind(&mut __tmp_27), LvalueRef::bind(tuple_))
        })
    };
}
pub unsafe fn __tuple_for_each_183(
    f_: RvalueRef<FnPtr<Generic>>,
    tuple_: LvalueRef<std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >,
) {
    let f_ = (f_.as_ptr() as *mut FnPtr<Generic>);
    let tuple_ = (tuple_.as_ptr() as *mut std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ );
    {
        temporary!(__tmp_28: FnPtr<Generic> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_28 = lambda!(
                    Generic,
                    {
                        let f_: *mut FnPtr<Generic> = f_;
                    },
                    |elts__0: LvalueRef<RandomAccessIterator<i32>>,
                     elts__1: LvalueRef<RandomAccessIterator<libc::c_char>>| {
                        let elts__0 = (elts__0.as_ptr() as *mut RandomAccessIterator<i32>);
                        let elts__1 = (elts__1.as_ptr() as *mut RandomAccessIterator<libc::c_char>);
                        {
                            __invoke_19(LvalueRef::bind(f_), LvalueRef::bind(elts__0));
                            __invoke_18(LvalueRef::bind(f_), LvalueRef::bind(elts__1))
                        };
                    }
                )
            );
            apply_92(RvalueRef::bind(&mut __tmp_28), LvalueRef::bind(tuple_))
        })
    };
}
pub unsafe fn operator_eq_184(
    x_: LvalueRef<Const<std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ >>,
    y_: LvalueRef<Const<std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ >>,
) -> bool {
    let x_ = (x_.as_ptr() as *const std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ );
    let y_ = (y_.as_ptr() as *const std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ );
    {
        return ({
            let _a: *const std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____  = & ( * x_ ) . _M_current ;
            let _b: *const std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____  = & ( * y_ ) . _M_current ;
            operator_eq_105(LvalueRef::bind(_a), LvalueRef::bind(_b))
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn operator_cmp_185(
    x_: LvalueRef<Const<std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ >>,
    y_: LvalueRef<Const<std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ >>,
) -> libcc2rs::StrongOrdering {
    let x_ = (x_.as_ptr() as *const std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ );
    let y_ = (y_.as_ptr() as *const std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ );
    return ({
        let _a: *const std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____  = & ( * x_ ) . _M_current ;
        let _b: *const std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____  = & ( * y_ ) . _M_current ;
        operator_cmp_113(LvalueRef::bind(_a), LvalueRef::bind(_b))
    });
}pub unsafe fn operator_add_186 ( i_: LvalueRef<Const<std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ >>, mut n_ : i64 , ) -> std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_{
    let i_ = (i_.as_ptr() as *const std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ );
    let mut r_ : std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ = ( * i_ ) .clone() ;
    std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ :: operator_add_assign ( LvalueRef::bind(&raw mut r_ ) , n_ , ) ;
    return r_.clone();
}
pub unsafe fn iter_move_187(
    i_: LvalueRef<Const<std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ >>,
) -> std_tuple_int_refref__char_refref_ {
    let i_ = (i_.as_ptr() as *const std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ );
    return __tuple_transform_179(
        LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut iter_move_1))),
        LvalueRef::bind(&(*i_)._M_current),
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(
    Clone, VaArg, CppRecord, Destructible, TriviallyDestructible, CopyAssignable, MoveAssignable,
)]
pub struct std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ { pub __base : std_ranges___detail___zip_view_iter_cat_true__std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ , pub _M_current : std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ , }
impl Upcast<std_ranges___detail___zip_view_iter_cat_true__std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____> for std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ { unsafe fn upcast(__p: *mut std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ ) -> *mut std_ranges___detail___zip_view_iter_cat_true__std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____  { (base_ptr!(__p, __base) as *mut std_ranges___detail___zip_view_iter_cat_true__std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ ) } }
impl Downcast<std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_> for std_ranges___detail___zip_view_iter_cat_true__std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ { unsafe fn downcast(__p: *mut std_ranges___detail___zip_view_iter_cat_true__std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ ) -> *mut std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_  { (derived_ptr!(__p, std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_, __base) as *mut std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ ) } }
impl std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ { pub unsafe fn constructor_1(this: *mut Self, mut current_: std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ , ) { (&raw mut (*this).__base).write(<std_ranges___detail___zip_view_iter_cat_true__std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ >::default() ); (&raw mut (*this)._M_current).write(current_ .clone() ); } pub unsafe fn _S_iter_concept ( ) -> RandomAccessIteratorTag { { return RandomAccessIteratorTag ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn constructor_2(this: *mut Self, ) { (&raw mut (*this).__base).write(<std_ranges___detail___zip_view_iter_cat_true__std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ >::default() ); std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____::constructor_1_1(&raw mut (*this)._M_current) ;
} pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> std_tuple_int_ref__char_ref_ { let this = (this.as_ptr() as *const std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ ); let mut f_ : FnPtr<Generic> = lambda! ( Generic , { } , | i_: LvalueRef<Const<RandomAccessIterator<i32> >>, | -> LvalueRef<i32 > { let i_ = (i_.as_ptr() as *const RandomAccessIterator<i32> ); return LvalueRef ::bind ( & mut ( * ((Indirection::indirection((i_ ).bind_lvalue_const())).as_ptr() as *mut i32 ) ) ) ;
} , | i_: LvalueRef<Const<RandomAccessIterator<libc::c_char> >>, | -> LvalueRef<libc::c_char > { let i_ = (i_.as_ptr() as *const RandomAccessIterator<libc::c_char> ); return LvalueRef ::bind ( & mut ( * ((Indirection::indirection((i_ ).bind_lvalue_const())).as_ptr() as *mut libc::c_char ) ) ) ;
} ) ;
;
;
return __tuple_transform_175 ( LvalueRef ::bind ( & mut f_ ) , LvalueRef ::bind ( & ( * this ) . _M_current ) , ) ;
} pub unsafe fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ > { let this = (this.as_ptr() as *mut std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ ); { temporary!(__tmp_29: FnPtr<Generic> = ZeroInitialization::zero_init());( { temporary!(__tmp_29 = lambda! ( Generic , { } , | i_: LvalueRef<RandomAccessIterator<libc::c_char> >, | { let i_ = (i_.as_ptr() as *mut RandomAccessIterator<libc::c_char> ); PrefixIncrement::prefix_increment((i_ ).bind_lvalue()).as_ptr() ;
} , | i_: LvalueRef<RandomAccessIterator<i32> >, | { let i_ = (i_.as_ptr() as *mut RandomAccessIterator<i32> ); PrefixIncrement::prefix_increment((i_ ).bind_lvalue()).as_ptr() ;
} ) ); __tuple_for_each_183 ( RvalueRef ::bind ( & mut __tmp_29 ) , LvalueRef ::bind ( & mut ( * this ) . _M_current ) , ) } ) } ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_add_assign ( this: LvalueRef<Self> , mut x_ : i64 , ) -> LvalueRef<std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ > { let this = (this.as_ptr() as *mut std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ ); let mut f_ : FnPtr<Generic> = lambda! ( Generic , { let x_ : *mut i64 = & mut x_ ;
} , | i_: LvalueRef<RandomAccessIterator<libc::c_char> >, | { let i_ = (i_.as_ptr() as *mut RandomAccessIterator<libc::c_char> ); AdditionAssignment::addition_assignment((i_ ).bind_lvalue(), (&(( ( * x_ ) as isize ) )).bind_lvalue_const()).as_ptr() ;
} , | i_: LvalueRef<RandomAccessIterator<i32> >, | { let i_ = (i_.as_ptr() as *mut RandomAccessIterator<i32> ); AdditionAssignment::addition_assignment((i_ ).bind_lvalue(), (&(( ( * x_ ) as isize ) )).bind_lvalue_const()).as_ptr() ;
} ) ;
;
;
__tuple_for_each_182 ( LvalueRef ::bind ( & mut f_ ) , LvalueRef ::bind ( & mut ( * this ) . _M_current ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl IteratorTraits for std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ { type DifferenceType = i64 ; type ValueType = () ; type Pointer = () ; type Reference = () ; type IteratorCategory = OutputIteratorTag ; }
pub unsafe fn operator_cmp_188(
    x_: LvalueRef<Const<std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_false_ >>,
    y_: LvalueRef<Const<std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_false_ >>,
) -> libcc2rs::StrongOrdering {
    let x_ = (x_.as_ptr() as *const std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_false_ );
    let y_ = (y_.as_ptr() as *const std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_false_ );
    return ({
        let _a: *const std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____  = & ( * x_ ) . _M_current ;
        let _b: *const std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____  = & ( * y_ ) . _M_current ;
        operator_cmp_113(LvalueRef::bind(_a), LvalueRef::bind(_b))
    });
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(
    Clone, VaArg, CppRecord, Destructible, TriviallyDestructible, CopyAssignable, MoveAssignable,
)]
pub struct std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_false_ { pub __base : std_ranges___detail___zip_view_iter_cat_false__std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ , pub _M_current : std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ , }
impl Upcast<std_ranges___detail___zip_view_iter_cat_false__std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____> for std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_false_ { unsafe fn upcast(__p: *mut std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_false_ ) -> *mut std_ranges___detail___zip_view_iter_cat_false__std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____  { (base_ptr!(__p, __base) as *mut std_ranges___detail___zip_view_iter_cat_false__std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ ) } }
impl Downcast<std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_false_> for std_ranges___detail___zip_view_iter_cat_false__std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ { unsafe fn downcast(__p: *mut std_ranges___detail___zip_view_iter_cat_false__std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ ) -> *mut std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_false_  { (derived_ptr!(__p, std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_false_, __base) as *mut std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_false_ ) } }
impl std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_false_ { pub unsafe fn _S_iter_concept ( ) -> RandomAccessIteratorTag { { return RandomAccessIteratorTag ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn constructor_2(this: *mut Self, ) { (&raw mut (*this).__base).write(<std_ranges___detail___zip_view_iter_cat_false__std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ >::default() ); std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____::constructor_1_1(&raw mut (*this)._M_current) ;
} pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> std_tuple_int_ref__char_ref_ { let this = (this.as_ptr() as *const std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_false_ ); let mut f_ : FnPtr<Generic> = lambda! ( Generic , { } , | i_: LvalueRef<Const<RandomAccessIterator<i32> >>, | -> LvalueRef<i32 > { let i_ = (i_.as_ptr() as *const RandomAccessIterator<i32> ); return LvalueRef ::bind ( & mut ( * ((Indirection::indirection((i_ ).bind_lvalue_const())).as_ptr() as *mut i32 ) ) ) ;
} , | i_: LvalueRef<Const<RandomAccessIterator<libc::c_char> >>, | -> LvalueRef<libc::c_char > { let i_ = (i_.as_ptr() as *const RandomAccessIterator<libc::c_char> ); return LvalueRef ::bind ( & mut ( * ((Indirection::indirection((i_ ).bind_lvalue_const())).as_ptr() as *mut libc::c_char ) ) ) ;
} ) ;
;
;
return __tuple_transform_180 ( LvalueRef ::bind ( & mut f_ ) , LvalueRef ::bind ( & ( * this ) . _M_current ) , ) ;
} }
impl IteratorTraits for std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_false_ { type DifferenceType = i64 ; type ValueType = () ; type Pointer = () ; type Reference = () ; type IteratorCategory = OutputIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Copy,
    Clone,
    VaArg,
    CppRecord,
    Destructible,
    TriviallyDestructible,
    CopyAssignable,
    MoveAssignable,
)]
pub struct std_ranges_zip_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ { pub __base : std_ranges_view_interface_std_ranges_zip_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char_____ , _M_views : std_tuple_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ , }
impl Upcast<std_ranges_view_interface_std_ranges_zip_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char_____> for std_ranges_zip_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ { unsafe fn upcast(__p: *mut std_ranges_zip_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ ) -> *mut std_ranges_view_interface_std_ranges_zip_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char_____  { (base_ptr!(__p, __base) as *mut std_ranges_view_interface_std_ranges_zip_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char_____ ) } }
impl Downcast<std_ranges_zip_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____> for std_ranges_view_interface_std_ranges_zip_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char_____ { unsafe fn downcast(__p: *mut std_ranges_view_interface_std_ranges_zip_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char_____ ) -> *mut std_ranges_zip_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____  { (derived_ptr!(__p, std_ranges_zip_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____, __base) as *mut std_ranges_zip_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ ) } }
impl std_ranges_zip_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ { pub unsafe fn constructor_2(this: *mut Self, mut views__0: std_ranges_ref_view_std_vector_int__std_allocator_int___ , mut views__1: std_ranges_ref_view_std_vector_char__std_allocator_char___ , ) { (&raw mut (*this).__base).write(<std_ranges_view_interface_std_ranges_zip_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char_____ >::default() ); std_tuple_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____::constructor_3_1(&raw mut (*this)._M_views, RvalueRef::bind(& mut views__0 ), RvalueRef::bind(& mut views__1 )) ;
} pub unsafe fn begin_4 ( this: LvalueRef<Const<Self>> , ) -> std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ { let this = (this.as_ptr() as *const std_ranges_zip_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ ); return { let mut __v: std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_  = ZeroInitialization::zero_init(); std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_::constructor_1(&raw mut __v, __tuple_transform_174 ( LvalueRef ::bind ( & (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_121)) ) , LvalueRef ::bind ( & ( * this ) . _M_views ) , ) ) ;
__v } ;
} pub unsafe fn end_6 ( this: LvalueRef<Const<Self>> , ) -> std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ { let this = (this.as_ptr() as *const std_ranges_zip_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ ); { { return { temporary!(__tmp_30: std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ = ZeroInitialization::zero_init());( { temporary!(__tmp_30 = std_ranges_zip_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____::begin_4 ( LvalueRef::bind(this ) , ) ); let _n_: i64  = ( std_ranges_zip_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____::size_8 ( LvalueRef::bind(this ) , ) as i64 ) ; operator_add_186 ( LvalueRef ::bind ( & mut __tmp_30 ) , _n_ , ) } ) } ;
} } panic!("ub: non-void function does not return a value") } pub unsafe fn size_8 ( this: LvalueRef<Const<Self>> , ) -> u64 { let this = (this.as_ptr() as *const std_ranges_zip_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ ); return { temporary!(__tmp_31: FnPtr<Generic> = ZeroInitialization::zero_init());temporary!(__tmp_34: std_tuple_unsigned_long__unsigned_long_ = ZeroInitialization::zero_init());( { temporary!(__tmp_31 = lambda! ( Generic , { } , | mut sizes_0 : u64 , mut sizes_1 : u64 , | -> u64 { ;
;
return { temporary!(__tmp_33: [ u64 ; 2] = ZeroInitialization::zero_init());temporary!(__tmp_32: CxxInitializerList<u64> = ZeroInitialization::zero_init());( { temporary!(__tmp_32 = CxxInitializerList::new(((temporary!(__tmp_33 = [ sizes_0 , sizes_1 , ] )  as *const u64 )), 2) ); std_ranges___min_fn :: operator_call_3_unsigned_long_struct_std_identity_struct_std_ranges_less ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut min_145)) ) , ParameterObject::bind(& mut __tmp_32) , <std_ranges_less >::default() , <std_identity >::default() , ) } ) } ;
} ) ); temporary!(__tmp_34 = __tuple_transform_176 ( LvalueRef ::bind ( & (*std::cell::LazyCell::force_mut(&mut *&raw mut size_123)) ) , LvalueRef ::bind ( & ( * this ) . _M_views ) , ) ); apply_90 ( RvalueRef ::bind ( & mut __tmp_31 ) , RvalueRef ::bind ( & mut __tmp_34 ) , ) } ) } ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___detail___zip_view_iter_cat_true__std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____
{
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges___detail___zip_view_iter_cat_false__std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____
{
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views__Zip {
    __empty: u8,
}
impl std_ranges_views__Zip {
    pub unsafe fn operator_call_1_class_std_vector_int__ref_class_std_vector_char__ref ( this: LvalueRef<Const<Self>> , ts__0: LvalueRef<CxxVector<i32> >, ts__1: LvalueRef<CxxVector<libc::c_char> >, ) -> std_ranges_zip_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____{
        let this = (this.as_ptr() as *const std_ranges_views__Zip);
        let ts__0 = (ts__0.as_ptr() as *mut CxxVector<i32>);
        let ts__1 = (ts__1.as_ptr() as *mut CxxVector<libc::c_char>);
        {
            return {
                let mut __v: std_ranges_zip_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____  = ZeroInitialization::zero_init();
                std_ranges_zip_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____::constructor_2(&raw mut __v, { let mut __v: std_ranges_ref_view_std_vector_int__std_allocator_int___  = ZeroInitialization::zero_init(); std_ranges_ref_view_std_vector_int__std_allocator_int___::constructor_1_1(&raw mut __v, LvalueRef::bind(ts__0 )) ;
__v } , { let mut __v: std_ranges_ref_view_std_vector_char__std_allocator_char___  = ZeroInitialization::zero_init(); std_ranges_ref_view_std_vector_char__std_allocator_char___::constructor_1_1(&raw mut __v, LvalueRef::bind(ts__1 )) ;
__v } ) ;
                __v
            };
        }
        panic!("ub: non-void function does not return a value")
    }
}
pub static mut zip_189: std::cell::LazyCell<std_ranges_views__Zip> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__Zip>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char______iter_cat_false_
{
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char______iter_cat_true_
{
    __empty: u8,
}
pub unsafe fn operator_eq_190(
    x_: LvalueRef<Const<std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_false_ >>,
    y_: LvalueRef<Const<std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_false_ >>,
) -> bool {
    let x_ = (x_.as_ptr() as *const std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_false_ );
    let y_ = (y_.as_ptr() as *const std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_false_ );
    return ({
        let _x_: *const std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_  = & ( * x_ ) . _M_inner ;
        let _y_: *const std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_  = & ( * y_ ) . _M_inner ;
        operator_eq_184(LvalueRef::bind(_x_), LvalueRef::bind(_y_))
    });
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Clone, VaArg, CppRecord, Destructible, TriviallyDestructible, CopyAssignable, MoveAssignable,
)]
pub struct std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_false_ { pub __base : std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char______iter_cat_false_ , _M_parent : *mut std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ , _M_inner : std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ , }
impl Upcast<std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char______iter_cat_false_> for std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_false_ { unsafe fn upcast(__p: *mut std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_false_ ) -> *mut std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char______iter_cat_false_  { (base_ptr!(__p, __base) as *mut std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char______iter_cat_false_ ) } }
impl Downcast<std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_false_> for std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char______iter_cat_false_ { unsafe fn downcast(__p: *mut std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char______iter_cat_false_ ) -> *mut std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_false_  { (derived_ptr!(__p, std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_false_, __base) as *mut std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_false_ ) } }
impl std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_false_ { unsafe fn constructor_1(this: *mut Self, parent_: LvalueRef<std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ >, mut inner_: std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ , ) { let parent_ = (parent_.as_ptr() as *mut std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ ); (&raw mut (*this).__base).write(<std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char______iter_cat_false_ >::default() ); (&raw mut (*this)._M_parent).write((parent_ ) ); (&raw mut (*this)._M_inner).write(inner_ .clone() ); } pub unsafe fn constructor_2(this: *mut Self, ) { (&raw mut (*this).__base).write(<std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char______iter_cat_false_ >::default() ); (&raw mut (*this)._M_parent).write(std::ptr::null_mut() ); std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_::constructor_2(&raw mut (*this)._M_inner) ;
} pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> i32 { let this = (this.as_ptr() as *const std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_false_ ); return { temporary!(__tmp_35: FnPtr<Generic> = ZeroInitialization::zero_init());( { temporary!(__tmp_35 = lambda! ( Generic , { let this_ : *const std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_false_ = this ;
} , | iters__0: LvalueRef<Const<RandomAccessIterator<i32> >>, iters__1: LvalueRef<Const<RandomAccessIterator<libc::c_char> >>, | -> i32 { let iters__0 = (iters__0.as_ptr() as *const RandomAccessIterator<i32> ); let iters__1 = (iters__1.as_ptr() as *const RandomAccessIterator<libc::c_char> ); return __invoke_31 ( LvalueRef ::bind ( & mut ( * ((std_ranges___detail___box__lambda_at_ranges_views_cxx23_cpp_73_34__ :: operator_deref_12 ( LvalueRef::bind(&raw mut ( * ( * this_ ) . _M_parent ) . _M_fun ) , ) ).as_ptr() as *mut FnPtr<fn(i32 ,libc::c_char ,) -> i32 > ) ) ) , LvalueRef ::bind ( & mut ( * ((Indirection::indirection((iters__0 ).bind_lvalue_const())).as_ptr() as *mut i32 ) ) ) , LvalueRef ::bind ( & mut ( * ((Indirection::indirection((iters__1 ).bind_lvalue_const())).as_ptr() as *mut libc::c_char ) ) ) , ) ;
} ) ); let _t: *const std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____  = & ( * this ) . _M_inner . _M_current ; apply_96 ( RvalueRef ::bind ( & mut __tmp_35 ) , LvalueRef ::bind ( _t ) , ) } ) } ;
} pub unsafe fn operator_inc_5 ( this: LvalueRef<Self> , ) -> LvalueRef<std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_false_ > { let this = (this.as_ptr() as *mut std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_false_ ); std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ :: operator_inc_6 ( LvalueRef::bind(&raw mut ( * this ) . _M_inner ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Clone, VaArg, CppRecord, Destructible, TriviallyDestructible, CopyAssignable, MoveAssignable,
)]
pub struct std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ { pub __base : std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char______iter_cat_true_ , _M_parent : *const std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ , _M_inner : std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ , }
impl Upcast<std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char______iter_cat_true_> for std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ { unsafe fn upcast(__p: *mut std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ ) -> *mut std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char______iter_cat_true_  { (base_ptr!(__p, __base) as *mut std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char______iter_cat_true_ ) } }
impl Downcast<std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_> for std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char______iter_cat_true_ { unsafe fn downcast(__p: *mut std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char______iter_cat_true_ ) -> *mut std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_  { (derived_ptr!(__p, std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_, __base) as *mut std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ ) } }
impl std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ { pub unsafe fn constructor_2(this: *mut Self, ) { (&raw mut (*this).__base).write(<std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char______iter_cat_true_ >::default() ); (&raw mut (*this)._M_parent).write(std::ptr::null() ); std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_::constructor_2(&raw mut (*this)._M_inner) ;
} pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> i32 { let this = (this.as_ptr() as *const std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ ); return { temporary!(__tmp_36: FnPtr<Generic> = ZeroInitialization::zero_init());( { temporary!(__tmp_36 = lambda! ( Generic , { let this_ : *const std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ = this ;
} , | iters__0: LvalueRef<Const<RandomAccessIterator<i32> >>, iters__1: LvalueRef<Const<RandomAccessIterator<libc::c_char> >>, | -> i32 { let iters__0 = (iters__0.as_ptr() as *const RandomAccessIterator<i32> ); let iters__1 = (iters__1.as_ptr() as *const RandomAccessIterator<libc::c_char> ); return __invoke_38 ( LvalueRef ::bind ( & ( * ((std_ranges___detail___box__lambda_at_ranges_views_cxx23_cpp_73_34__ :: operator_deref_13 ( LvalueRef::bind(&raw const ( * ( * this_ ) . _M_parent ) . _M_fun ) , ) ).as_ptr() as *const FnPtr<fn(i32 ,libc::c_char ,) -> i32 > ) ) ) , LvalueRef ::bind ( & mut ( * ((Indirection::indirection((iters__0 ).bind_lvalue_const())).as_ptr() as *mut i32 ) ) ) , LvalueRef ::bind ( & mut ( * ((Indirection::indirection((iters__1 ).bind_lvalue_const())).as_ptr() as *mut libc::c_char ) ) ) , ) ;
} ) ); let _t: *const std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____  = & ( * this ) . _M_inner . _M_current ; apply_99 ( RvalueRef ::bind ( & mut __tmp_36 ) , LvalueRef ::bind ( _t ) , ) } ) } ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Clone, VaArg, CppRecord, Destructible, TriviallyDestructible, CopyAssignable, MoveAssignable,
)]
pub struct std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ { pub __base : std_ranges_view_interface_std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char_____ , _M_fun : std_ranges___detail___box__lambda_at_ranges_views_cxx23_cpp_73_34__ , _M_zip : std_ranges_zip_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ , }
impl Upcast<std_ranges_view_interface_std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char_____> for std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ { unsafe fn upcast(__p: *mut std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ ) -> *mut std_ranges_view_interface_std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char_____  { (base_ptr!(__p, __base) as *mut std_ranges_view_interface_std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char_____ ) } }
impl Downcast<std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____> for std_ranges_view_interface_std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char_____ { unsafe fn downcast(__p: *mut std_ranges_view_interface_std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char_____ ) -> *mut std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____  { (derived_ptr!(__p, std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____, __base) as *mut std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ ) } }
impl std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ { pub unsafe fn constructor_2(this: *mut Self, mut fun_: FnPtr<fn(i32 ,libc::c_char ,) -> i32 > , mut views__1: std_ranges_ref_view_std_vector_int__std_allocator_int___ , mut views__2: std_ranges_ref_view_std_vector_char__std_allocator_char___ , ) { (&raw mut (*this).__base).write(<std_ranges_view_interface_std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char_____ >::default() ); std_ranges___detail___box__lambda_at_ranges_views_cxx23_cpp_73_34__::constructor_3(&raw mut (*this)._M_fun, RvalueRef::bind(& mut fun_ )) ;
std_ranges_zip_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____::constructor_2(&raw mut (*this)._M_zip, views__1 , views__2 ) ;
} pub unsafe fn begin_3 ( this: LvalueRef<Self> , ) -> std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_false_ { let this = (this.as_ptr() as *mut std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ ); return { let mut __v: std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_false_  = ZeroInitialization::zero_init(); std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_false_::constructor_1(&raw mut __v, LvalueRef::bind(& mut ( * this ) ), std_ranges_zip_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____::begin_4 ( LvalueRef::bind(&raw const ( * this ) . _M_zip ) , ) ) ;
__v } ;
} pub unsafe fn end_5 ( this: LvalueRef<Self> , ) -> std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_false_ { let this = (this.as_ptr() as *mut std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ ); { return { let mut __v: std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_false_  = ZeroInitialization::zero_init(); std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_false_::constructor_1(&raw mut __v, LvalueRef::bind(& mut ( * this ) ), std_ranges_zip_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____::end_6 ( LvalueRef::bind(&raw const ( * this ) . _M_zip ) , ) ) ;
__v } ;
} panic!("ub: non-void function does not return a value") } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views__ZipTransform {
    __empty: u8,
}
impl std_ranges_views__ZipTransform {
    pub unsafe fn operator_call_1_class__lambda_at_ranges_views_cxx23_cpp_73_34__class_std_vector_int__ref_class_std_vector_char__ref ( this: LvalueRef<Const<Self>> , f_: RvalueRef<FnPtr<fn(i32 ,libc::c_char ,) -> i32 > >, ts__1: LvalueRef<CxxVector<i32> >, ts__2: LvalueRef<CxxVector<libc::c_char> >, ) -> std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____{
        let this = (this.as_ptr() as *const std_ranges_views__ZipTransform);
        let f_ = (f_.as_ptr() as *mut FnPtr<fn(i32, libc::c_char) -> i32>);
        let ts__1 = (ts__1.as_ptr() as *mut CxxVector<i32>);
        let ts__2 = (ts__2.as_ptr() as *mut CxxVector<libc::c_char>);
        {
            return {
                let mut __v: std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____  = ZeroInitialization::zero_init();
                std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____::constructor_2(&raw mut __v, ( * f_ ) .move_from() , { let mut __v: std_ranges_ref_view_std_vector_int__std_allocator_int___  = ZeroInitialization::zero_init(); std_ranges_ref_view_std_vector_int__std_allocator_int___::constructor_1_1(&raw mut __v, LvalueRef::bind(ts__1 )) ;
__v } , { let mut __v: std_ranges_ref_view_std_vector_char__std_allocator_char___  = ZeroInitialization::zero_init(); std_ranges_ref_view_std_vector_char__std_allocator_char___::constructor_1_1(&raw mut __v, LvalueRef::bind(ts__2 )) ;
__v } ) ;
                __v
            };
        }
        panic!("ub: non-void function does not return a value")
    }
}
pub static mut zip_transform_191: std::cell::LazyCell<std_ranges_views__ZipTransform> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__ZipTransform>::default() });
pub unsafe fn operator_eq_192(
    x_: LvalueRef<
        Const<std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_true_>,
    >,
    y_: LvalueRef<
        Const<std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_true_>,
    >,
) -> bool {
    let x_ = (x_.as_ptr() as *const std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_true_ );
    let y_ = (y_.as_ptr() as *const std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_true_ );
    return Cpp17EqualityComparable::is_equal(
        ((array_back_193(LvalueRef::bind(&(*x_)._M_current))).as_ptr()
            as *const RandomAccessIterator<i32>)
            .bind_lvalue_const(),
        ((array_back_193(LvalueRef::bind(&(*y_)._M_current))).as_ptr()
            as *const RandomAccessIterator<i32>)
            .bind_lvalue_const(),
    );
}
pub unsafe fn operator_cmp_194(
    x_: LvalueRef<
        Const<std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_true_>,
    >,
    y_: LvalueRef<
        Const<std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_true_>,
    >,
) -> libcc2rs::StrongOrdering {
    let x_ = (x_.as_ptr() as *const std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_true_ );
    let y_ = (y_.as_ptr() as *const std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_true_ );
    return ({
        let _a: *const RandomAccessIterator<i32> =
            ((array_back_193(LvalueRef::bind(&(*x_)._M_current))).as_ptr()
                as *const RandomAccessIterator<i32>);
        let _b: *const RandomAccessIterator<i32> =
            ((array_back_193(LvalueRef::bind(&(*y_)._M_current))).as_ptr()
                as *const RandomAccessIterator<i32>);
        __normal_iterator_operator_Spaceship_107(LvalueRef::bind(_a), LvalueRef::bind(_b))
    });
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_true_ {
    pub _M_current: [RandomAccessIterator<i32>; 2],
}
impl std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_true_ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        first_: ParameterObject<RandomAccessIterator<i32>>,
        last_: ParameterObject<RandomAccessIterator<i32>>,
    ) {
        let first_ = (first_.as_ptr() as *mut RandomAccessIterator<i32>);
        let last_ = (last_.as_ptr() as *mut RandomAccessIterator<i32>);
        (&raw mut (*this)._M_current).write(std::array::from_fn::<_, 2, _>(|_| {
            RandomAccessIterator::default()
        }));
        {
            let mut __begin1: *mut RandomAccessIterator<i32> =
                array_begin_195(LvalueRef::bind(&mut (*this)._M_current));
            let mut __end1: *mut RandomAccessIterator<i32> =
                array_end_196(LvalueRef::bind(&mut (*this)._M_current));
            'loop_: for _ in Iterator::new(
                (&mut __begin1).bind_lvalue(),
                (&mut __end1).bind_lvalue_const(),
            ) {
                let i_: *mut RandomAccessIterator<i32> = &mut (*__begin1);
                CopyAssignable::copy_assign((i_).bind_lvalue(), (first_).bind_lvalue_const())
                    .as_ptr();
                {
                    temporary!(__tmp_37: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                    ({
                        temporary!(
                            __tmp_37,
                            Constructor::construct(
                                (&raw mut __tmp_37),
                                ((last_).bind_lvalue_const(),)
                            )
                        );
                        std_ranges___advance_fn :: operator_call_3_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut advance_133)) ) , LvalueRef ::bind ( first_ ) , 1_i64 , ParameterObject::bind(& mut __tmp_37) , )
                    })
                };
            }
        }
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut _a0: std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2____as_sentinel,
        first_: ParameterObject<RandomAccessIterator<i32>>,
        last_: ParameterObject<RandomAccessIterator<i32>>,
    ) {
        let first_ = (first_.as_ptr() as *mut RandomAccessIterator<i32>);
        let last_ = (last_.as_ptr() as *mut RandomAccessIterator<i32>);
        (&raw mut (*this)._M_current).write(std::array::from_fn::<_, 2, _>(|_| {
            RandomAccessIterator::default()
        }));
        {
            {
                let mut i_: usize = 0_usize;
                'loop_: while ((i_) < (2_u64 as usize)) {
                    'for_body: {
                        CopyAssignable::copy_assign(
                            (&mut (&mut (*this))._M_current[(((2_u64 as u64).wrapping_sub(1_u64)
                                as u64)
                                .wrapping_sub((i_ as u64)))
                                as usize])
                                .bind_lvalue(),
                            (last_).bind_lvalue_const(),
                        )
                        .as_ptr();
                        {
                            temporary!(__tmp_38: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                            ({
                                temporary!(
                                    __tmp_38,
                                    Constructor::construct(
                                        (&raw mut __tmp_38),
                                        ((first_).bind_lvalue_const(),)
                                    )
                                );
                                std_ranges___advance_fn :: operator_call_3_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut advance_133)) ) , LvalueRef ::bind ( last_ ) , ( - 1_i32 as i64 ) , ParameterObject::bind(& mut __tmp_38) , )
                            })
                        };
                    }
                    i_.prefix_inc();
                }
            }
        }
    }
    pub unsafe fn _S_iter_concept() -> RandomAccessIteratorTag {
        {
            return RandomAccessIteratorTag;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn constructor_3(this: *mut Self) {
        (&raw mut (*this)._M_current).write(std::array::from_fn::<_, 2, _>(|_| {
            RandomAccessIterator::default()
        }));
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> std_tuple_int_ref__int_ref_ {
        let this = (this.as_ptr() as *const std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_true_ );
        let mut f_: FnPtr<Generic> = lambda!(Generic, {}, |i_: LvalueRef<
            Const<RandomAccessIterator<i32>>,
        >|
         -> LvalueRef<i32> {
            let i_ = (i_.as_ptr() as *const RandomAccessIterator<i32>);
            return LvalueRef::bind(
                &mut (*((Indirection::indirection((i_).bind_lvalue_const())).as_ptr() as *mut i32)),
            );
        });
        return __tuple_transform_177(
            LvalueRef::bind(&mut f_),
            LvalueRef::bind(&(*this)._M_current),
        );
    }
    pub unsafe fn operator_inc_7(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_true_>
    {
        let this = (this.as_ptr() as *mut std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_true_ );
        {
            let mut __begin1: *mut RandomAccessIterator<i32> =
                array_begin_195(LvalueRef::bind(&mut (*this)._M_current));
            let mut __end1: *mut RandomAccessIterator<i32> =
                array_end_196(LvalueRef::bind(&mut (*this)._M_current));
            'loop_: for _ in Iterator::new(
                (&mut __begin1).bind_lvalue(),
                (&mut __end1).bind_lvalue_const(),
            ) {
                let i_: *mut RandomAccessIterator<i32> = &mut (*__begin1);
                PrefixIncrement::prefix_increment((i_).bind_lvalue()).as_ptr();
            }
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits
    for std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_true_
{
    type DifferenceType = i64;
    type ValueType = (i32, i32);
    type Pointer = ();
    type Reference = std_tuple_int_ref__int_ref_;
    type IteratorCategory = InputIteratorTag;
}
pub unsafe fn operator_cmp_197(
    x_: LvalueRef<
        Const<std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_false_>,
    >,
    y_: LvalueRef<
        Const<std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_false_>,
    >,
) -> libcc2rs::StrongOrdering {
    let x_ = (x_.as_ptr() as *const std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_false_ );
    let y_ = (y_.as_ptr() as *const std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_false_ );
    return ({
        let _a: *const RandomAccessIterator<i32> =
            ((array_back_193(LvalueRef::bind(&(*x_)._M_current))).as_ptr()
                as *const RandomAccessIterator<i32>);
        let _b: *const RandomAccessIterator<i32> =
            ((array_back_193(LvalueRef::bind(&(*y_)._M_current))).as_ptr()
                as *const RandomAccessIterator<i32>);
        __normal_iterator_operator_Spaceship_107(LvalueRef::bind(_a), LvalueRef::bind(_b))
    });
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_false_ {
    pub _M_current: [RandomAccessIterator<i32>; 2],
}
impl std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_false_ {
    pub unsafe fn _S_iter_concept() -> RandomAccessIteratorTag {
        {
            return RandomAccessIteratorTag;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn constructor_3(this: *mut Self) {
        (&raw mut (*this)._M_current).write(std::array::from_fn::<_, 2, _>(|_| {
            RandomAccessIterator::default()
        }));
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> std_tuple_int_ref__int_ref_ {
        let this = (this.as_ptr() as *const std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_false_ );
        let mut f_: FnPtr<Generic> = lambda!(Generic, {}, |i_: LvalueRef<
            Const<RandomAccessIterator<i32>>,
        >|
         -> LvalueRef<i32> {
            let i_ = (i_.as_ptr() as *const RandomAccessIterator<i32>);
            return LvalueRef::bind(
                &mut (*((Indirection::indirection((i_).bind_lvalue_const())).as_ptr() as *mut i32)),
            );
        });
        return __tuple_transform_181(
            LvalueRef::bind(&mut f_),
            LvalueRef::bind(&(*this)._M_current),
        );
    }
}
impl IteratorTraits
    for std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_false_
{
    type DifferenceType = i64;
    type ValueType = (i32, i32);
    type Pointer = ();
    type Reference = std_tuple_int_ref__int_ref_;
    type IteratorCategory = InputIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
struct std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2____as_sentinel {
    __empty: u8,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____2_ { pub __base : std_ranges_view_interface_std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____2__ , pub _M_base : std_ranges_ref_view_std_vector_int__std_allocator_int___ , }
impl Upcast<std_ranges_view_interface_std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____2__> for std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____2_ { unsafe fn upcast(__p: *mut std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____2_ ) -> *mut std_ranges_view_interface_std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____2__  { (base_ptr!(__p, __base) as *mut std_ranges_view_interface_std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____2__ ) } }
impl Downcast<std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____2_> for std_ranges_view_interface_std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____2__ { unsafe fn downcast(__p: *mut std_ranges_view_interface_std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____2__ ) -> *mut std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____2_  { (derived_ptr!(__p, std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____2_, __base) as *mut std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____2_ ) } }
impl std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____2_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut base_: std_ranges_ref_view_std_vector_int__std_allocator_int___,
    ) {
        (&raw mut (*this).__base).write(<std_ranges_view_interface_std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____2__ >::default() );
        (&raw mut (*this)._M_base).write(base_);
    }
    pub unsafe fn begin_4(
        this: LvalueRef<Const<Self>>,
    ) -> std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_true_ {
        let this = (this.as_ptr() as *const std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____2_ );
        {
            temporary!(__tmp_39: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_40: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            return {
                let mut __v: std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_true_  = ZeroInitialization::zero_init();
                std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_true_::constructor_1(&raw mut __v, ParameterObject::bind(temporary!(__tmp_39, std_ranges___access__Begin :: operator_call_2_const_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_121)) ) , &raw mut __tmp_39 , LvalueRef ::bind ( & ( * this ) . _M_base ) , ) )) , ParameterObject::bind(temporary!(__tmp_40, std_ranges___access__End :: operator_call_2_const_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_122)) ) , &raw mut __tmp_40 , LvalueRef ::bind ( & ( * this ) . _M_base ) , ) )) ) ;
                __v
            };
        };
    }
    pub unsafe fn end_6(
        this: LvalueRef<Const<Self>>,
    ) -> std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_true_ {
        let this = (this.as_ptr() as *const std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____2_ );
        {
            {
                temporary!(__tmp_41: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                temporary!(__tmp_42: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                return {
                    let mut __v: std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_true_  = ZeroInitialization::zero_init();
                    std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_true_::constructor_2(&raw mut __v, <std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2____as_sentinel >::default() , ParameterObject::bind(temporary!(__tmp_41, std_ranges___access__Begin :: operator_call_2_const_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_121)) ) , &raw mut __tmp_41 , LvalueRef ::bind ( & ( * this ) . _M_base ) , ) )) , ParameterObject::bind(temporary!(__tmp_42, std_ranges___access__End :: operator_call_2_const_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_122)) ) , &raw mut __tmp_42 , LvalueRef ::bind ( & ( * this ) . _M_base ) , ) )) ) ;
                    __v
                };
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
pub struct std_ranges_views__Adjacent_2_ {
    pub __base: std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__Adjacent_2__,
}
impl Upcast<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__Adjacent_2__>
    for std_ranges_views__Adjacent_2_
{
    unsafe fn upcast(
        __p: *mut std_ranges_views__Adjacent_2_,
    ) -> *mut std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__Adjacent_2__ {
        (base_ptr!(__p, __base)
            as *mut std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__Adjacent_2__)
    }
}
impl Downcast<std_ranges_views__Adjacent_2_>
    for std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__Adjacent_2__
{
    unsafe fn downcast(
        __p: *mut std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__Adjacent_2__,
    ) -> *mut std_ranges_views__Adjacent_2_ {
        (derived_ptr!(__p, std_ranges_views__Adjacent_2_, __base)
            as *mut std_ranges_views__Adjacent_2_)
    }
}
impl std_ranges_views__Adjacent_2_ {
    pub unsafe fn operator_call_1_class_std_vector_int__ref(
        this: LvalueRef<Const<Self>>,
        r_: LvalueRef<CxxVector<i32>>,
    ) -> std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____2_ {
        let this = (this.as_ptr() as *const std_ranges_views__Adjacent_2_);
        let r_ = (r_.as_ptr() as *mut CxxVector<i32>);
        {
            return {
                let mut __v: std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____2_  = ZeroInitialization::zero_init();
                std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____2_::constructor_2(&raw mut __v, { let mut __v: std_ranges_ref_view_std_vector_int__std_allocator_int___  = ZeroInitialization::zero_init(); std_ranges_ref_view_std_vector_int__std_allocator_int___::constructor_1_1(&raw mut __v, LvalueRef::bind(r_ )) ;
__v } ) ;
                __v
            };
        }
        panic!("ub: non-void function does not return a value")
    }
}
pub static mut adjacent_198: std::cell::LazyCell<std_ranges_views__Adjacent_2_> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__Adjacent_2_>::default() });
pub unsafe fn operator_eq_199(
    x_: LvalueRef<Const<std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_82_24___2___Iterator_false_ >>,
    y_: LvalueRef<Const<std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_82_24___2___Iterator_false_ >>,
) -> bool {
    let x_ = (x_.as_ptr() as *const std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_82_24___2___Iterator_false_ );
    let y_ = (y_.as_ptr() as *const std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_82_24___2___Iterator_false_ );
    return ({
        let _x_: *const std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_true_  = & ( * x_ ) . _M_inner ;
        let _y_: *const std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_true_  = & ( * y_ ) . _M_inner ;
        operator_eq_192(LvalueRef::bind(_x_), LvalueRef::bind(_y_))
    });
}
pub unsafe fn operator_cmp_200(
    x_: LvalueRef<Const<std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_82_24___2___Iterator_false_ >>,
    y_: LvalueRef<Const<std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_82_24___2___Iterator_false_ >>,
) -> libcc2rs::StrongOrdering {
    let x_ = (x_.as_ptr() as *const std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_82_24___2___Iterator_false_ );
    let y_ = (y_.as_ptr() as *const std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_82_24___2___Iterator_false_ );
    return ({
        let _x_: *const std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_true_  = & ( * x_ ) . _M_inner ;
        let _y_: *const std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_true_  = & ( * y_ ) . _M_inner ;
        operator_cmp_194(LvalueRef::bind(_x_), LvalueRef::bind(_y_))
    });
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_82_24___2___Iterator_false_ { _M_parent : *mut std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_82_24___2_ , _M_inner : std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_true_ , }
impl std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_82_24___2___Iterator_false_ { unsafe fn constructor_1(this: *mut Self, parent_: LvalueRef<std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_82_24___2_ >, mut inner_: std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_true_ , ) { let parent_ = (parent_.as_ptr() as *mut std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_82_24___2_ ); (&raw mut (*this)._M_parent).write((parent_ ) ); (&raw mut (*this)._M_inner).write(inner_ .clone() ); } unsafe fn _S_iter_cat ( ) -> InputIteratorTag { ;
;
;
;
;
;
;
;
{ return InputIteratorTag ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn constructor_2(this: *mut Self, ) { (&raw mut (*this)._M_parent).write(std::ptr::null_mut() ); std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_true_::constructor_3(&raw mut (*this)._M_inner) ;
} pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> i32 { let this = (this.as_ptr() as *const std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_82_24___2___Iterator_false_ ); return { temporary!(__tmp_43: FnPtr<Generic> = ZeroInitialization::zero_init());( { temporary!(__tmp_43 = lambda! ( Generic , { let this_ : *const std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_82_24___2___Iterator_false_ = this ;
} , | iters__0: LvalueRef<Const<RandomAccessIterator<i32> >>, iters__1: LvalueRef<Const<RandomAccessIterator<i32> >>, | -> i32 { let iters__0 = (iters__0.as_ptr() as *const RandomAccessIterator<i32> ); let iters__1 = (iters__1.as_ptr() as *const RandomAccessIterator<i32> ); return ( { let _args_1: *mut i32  = & mut ( * ((Indirection::indirection((iters__0 ).bind_lvalue_const())).as_ptr() as *mut i32 ) ) ; let _args_2: *mut i32  = & mut ( * ((Indirection::indirection((iters__1 ).bind_lvalue_const())).as_ptr() as *mut i32 ) ) ; __invoke_33 ( LvalueRef ::bind ( & mut ( * ((std_ranges___detail___box__lambda_at_ranges_views_cxx23_cpp_82_24__ :: operator_deref_12 ( LvalueRef::bind(&raw mut ( * ( * this_ ) . _M_parent ) . _M_fun ) , ) ).as_ptr() as *mut FnPtr<fn(i32 ,i32 ,) -> i32 > ) ) ) , LvalueRef ::bind ( _args_1 ) , LvalueRef ::bind ( _args_2 ) , ) } ) ;
} ) ); let _t: *const [RandomAccessIterator<i32>; 2]  = & ( * this ) . _M_inner . _M_current ; apply_97 ( RvalueRef ::bind ( & mut __tmp_43 ) , LvalueRef ::bind ( _t ) , ) } ) } ;
} pub unsafe fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_82_24___2___Iterator_false_ > { let this = (this.as_ptr() as *mut std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_82_24___2___Iterator_false_ ); std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_true_ :: operator_inc_7 ( LvalueRef::bind(&raw mut ( * this ) . _M_inner ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl IteratorTraits for std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_82_24___2___Iterator_false_ { type DifferenceType = i64 ; type ValueType = i32 ; type Pointer = () ; type Reference = i32 ; type IteratorCategory = InputIteratorTag ; }
pub unsafe fn operator_cmp_201(
    x_: LvalueRef<Const<std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_82_24___2___Iterator_true_ >>,
    y_: LvalueRef<Const<std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_82_24___2___Iterator_true_ >>,
) -> libcc2rs::StrongOrdering {
    let x_ = (x_.as_ptr() as *const std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_82_24___2___Iterator_true_ );
    let y_ = (y_.as_ptr() as *const std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_82_24___2___Iterator_true_ );
    return ({
        let _x_: *const std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_true_  = & ( * x_ ) . _M_inner ;
        let _y_: *const std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_true_  = & ( * y_ ) . _M_inner ;
        operator_cmp_194(LvalueRef::bind(_x_), LvalueRef::bind(_y_))
    });
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_82_24___2___Iterator_true_ { _M_parent : *const std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_82_24___2_ , _M_inner : std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_true_ , }
impl std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_82_24___2___Iterator_true_ { unsafe fn _S_iter_cat ( ) -> InputIteratorTag { ;
;
;
;
;
;
;
;
{ return InputIteratorTag ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn constructor_2(this: *mut Self, ) { (&raw mut (*this)._M_parent).write(std::ptr::null() ); std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_true_::constructor_3(&raw mut (*this)._M_inner) ;
} pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> i32 { let this = (this.as_ptr() as *const std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_82_24___2___Iterator_true_ ); return { temporary!(__tmp_44: FnPtr<Generic> = ZeroInitialization::zero_init());( { temporary!(__tmp_44 = lambda! ( Generic , { let this_ : *const std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_82_24___2___Iterator_true_ = this ;
} , | iters__0: LvalueRef<Const<RandomAccessIterator<i32> >>, iters__1: LvalueRef<Const<RandomAccessIterator<i32> >>, | -> i32 { let iters__0 = (iters__0.as_ptr() as *const RandomAccessIterator<i32> ); let iters__1 = (iters__1.as_ptr() as *const RandomAccessIterator<i32> ); return ( { let _args_1: *mut i32  = & mut ( * ((Indirection::indirection((iters__0 ).bind_lvalue_const())).as_ptr() as *mut i32 ) ) ; let _args_2: *mut i32  = & mut ( * ((Indirection::indirection((iters__1 ).bind_lvalue_const())).as_ptr() as *mut i32 ) ) ; __invoke_42 ( LvalueRef ::bind ( & ( * ((std_ranges___detail___box__lambda_at_ranges_views_cxx23_cpp_82_24__ :: operator_deref_13 ( LvalueRef::bind(&raw const ( * ( * this_ ) . _M_parent ) . _M_fun ) , ) ).as_ptr() as *const FnPtr<fn(i32 ,i32 ,) -> i32 > ) ) ) , LvalueRef ::bind ( _args_1 ) , LvalueRef ::bind ( _args_2 ) , ) } ) ;
} ) ); let _t: *const [RandomAccessIterator<i32>; 2]  = & ( * this ) . _M_inner . _M_current ; apply_101 ( RvalueRef ::bind ( & mut __tmp_44 ) , LvalueRef ::bind ( _t ) , ) } ) } ;
} }
impl IteratorTraits for std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_82_24___2___Iterator_true_ { type DifferenceType = i64 ; type ValueType = i32 ; type Pointer = () ; type Reference = i32 ; type IteratorCategory = InputIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_82_24___2_ { pub __base : std_ranges_view_interface_std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_82_24___2__ , _M_fun : std_ranges___detail___box__lambda_at_ranges_views_cxx23_cpp_82_24__ , _M_inner : std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____2_ , }
impl Upcast<std_ranges_view_interface_std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_82_24___2__> for std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_82_24___2_ { unsafe fn upcast(__p: *mut std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_82_24___2_ ) -> *mut std_ranges_view_interface_std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_82_24___2__  { (base_ptr!(__p, __base) as *mut std_ranges_view_interface_std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_82_24___2__ ) } }
impl Downcast<std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_82_24___2_> for std_ranges_view_interface_std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_82_24___2__ { unsafe fn downcast(__p: *mut std_ranges_view_interface_std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_82_24___2__ ) -> *mut std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_82_24___2_  { (derived_ptr!(__p, std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_82_24___2_, __base) as *mut std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_82_24___2_ ) } }
impl std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_82_24___2_ { pub unsafe fn constructor_2(this: *mut Self, mut base_: std_ranges_ref_view_std_vector_int__std_allocator_int___ , mut fun_: FnPtr<fn(i32 ,i32 ,) -> i32 > , ) { (&raw mut (*this).__base).write(<std_ranges_view_interface_std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_82_24___2__ >::default() ); std_ranges___detail___box__lambda_at_ranges_views_cxx23_cpp_82_24__::constructor_3(&raw mut (*this)._M_fun, RvalueRef::bind(& mut fun_ )) ;
std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____2_::constructor_2(&raw mut (*this)._M_inner, base_ ) ;
} pub unsafe fn begin_3 ( this: LvalueRef<Self> , ) -> std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_82_24___2___Iterator_false_ { let this = (this.as_ptr() as *mut std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_82_24___2_ ); return { let mut __v: std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_82_24___2___Iterator_false_  = ZeroInitialization::zero_init(); std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_82_24___2___Iterator_false_::constructor_1(&raw mut __v, LvalueRef::bind(& mut ( * this ) ), std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____2_::begin_4 ( LvalueRef::bind(&raw const ( * this ) . _M_inner ) , ) ) ;
__v } ;
} pub unsafe fn end_5 ( this: LvalueRef<Self> , ) -> std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_82_24___2___Iterator_false_ { let this = (this.as_ptr() as *mut std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_82_24___2_ ); { return { let mut __v: std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_82_24___2___Iterator_false_  = ZeroInitialization::zero_init(); std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_82_24___2___Iterator_false_::constructor_1(&raw mut __v, LvalueRef::bind(& mut ( * this ) ), std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____2_::end_6 ( LvalueRef::bind(&raw const ( * this ) . _M_inner ) , ) ) ;
__v } ;
} panic!("ub: non-void function does not return a value") } }
pub static mut _S_arity_202: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 2 });
pub static mut _S_has_simple_extra_args_203: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views__AdjacentTransform_2_ {
    pub __base: std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__AdjacentTransform_2__,
}
impl Upcast<std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__AdjacentTransform_2__>
    for std_ranges_views__AdjacentTransform_2_
{
    unsafe fn upcast(
        __p: *mut std_ranges_views__AdjacentTransform_2_,
    ) -> *mut std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__AdjacentTransform_2__ {
        (base_ptr!(__p, __base) as *mut std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__AdjacentTransform_2__ )
    }
}
impl Downcast<std_ranges_views__AdjacentTransform_2_>
    for std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__AdjacentTransform_2__
{
    unsafe fn downcast(
        __p: *mut std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__AdjacentTransform_2__,
    ) -> *mut std_ranges_views__AdjacentTransform_2_ {
        (derived_ptr!(__p, std_ranges_views__AdjacentTransform_2_, __base)
            as *mut std_ranges_views__AdjacentTransform_2_)
    }
}
impl std_ranges_views__AdjacentTransform_2_ {
    pub unsafe fn operator_call_1_class_std_vector_int__ref_const_class__lambda_at_ranges_views_cxx23_cpp_82_24__ref ( this: LvalueRef<Const<Self>> , r_: LvalueRef<CxxVector<i32> >, f_: LvalueRef<Const<FnPtr<fn(i32 ,i32 ,) -> i32 > >>, ) -> std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_82_24___2_{
        let this = (this.as_ptr() as *const std_ranges_views__AdjacentTransform_2_);
        let r_ = (r_.as_ptr() as *mut CxxVector<i32>);
        let f_ = (f_.as_ptr() as *const FnPtr<fn(i32, i32) -> i32>);
        {
            return {
                let mut __v: std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_82_24___2_  = ZeroInitialization::zero_init();
                std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_82_24___2_::constructor_2(&raw mut __v, { let mut __v: std_ranges_ref_view_std_vector_int__std_allocator_int___  = ZeroInitialization::zero_init(); std_ranges_ref_view_std_vector_int__std_allocator_int___::constructor_1_1(&raw mut __v, LvalueRef::bind(r_ )) ;
__v } , ( * f_ ) .copy_from() ) ;
                __v
            };
        }
        panic!("ub: non-void function does not return a value")
    }
}
pub static mut adjacent_transform_204: std::cell::LazyCell<std_ranges_views__AdjacentTransform_2_> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__AdjacentTransform_2_>::default() });
pub unsafe fn operator_eq_205(
    x_: LvalueRef<
        Const<std_ranges_chunk_view_std_ranges_ref_view_std_vector_int_____Iterator_true_>,
    >,
    y_: LvalueRef<
        Const<std_ranges_chunk_view_std_ranges_ref_view_std_vector_int_____Iterator_true_>,
    >,
) -> bool {
    let x_ = (x_.as_ptr()
        as *const std_ranges_chunk_view_std_ranges_ref_view_std_vector_int_____Iterator_true_);
    let y_ = (y_.as_ptr()
        as *const std_ranges_chunk_view_std_ranges_ref_view_std_vector_int_____Iterator_true_);
    return Cpp17EqualityComparable::is_equal(
        (&(*x_)._M_current).bind_lvalue_const(),
        (&(*y_)._M_current).bind_lvalue_const(),
    );
}
pub unsafe fn operator_cmp_206(
    x_: LvalueRef<
        Const<std_ranges_chunk_view_std_ranges_ref_view_std_vector_int_____Iterator_true_>,
    >,
    y_: LvalueRef<
        Const<std_ranges_chunk_view_std_ranges_ref_view_std_vector_int_____Iterator_true_>,
    >,
) -> libcc2rs::StrongOrdering {
    let x_ = (x_.as_ptr()
        as *const std_ranges_chunk_view_std_ranges_ref_view_std_vector_int_____Iterator_true_);
    let y_ = (y_.as_ptr()
        as *const std_ranges_chunk_view_std_ranges_ref_view_std_vector_int_____Iterator_true_);
    return ({
        let _a: *const RandomAccessIterator<i32> = &(*x_)._M_current;
        let _b: *const RandomAccessIterator<i32> = &(*y_)._M_current;
        __normal_iterator_operator_Spaceship_107(LvalueRef::bind(_a), LvalueRef::bind(_b))
    });
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_chunk_view_std_ranges_ref_view_std_vector_int_____Iterator_true_ {
    _M_current: RandomAccessIterator<i32>,
    _M_end: RandomAccessIterator<i32>,
    _M_n: i64,
    _M_missing: i64,
}
impl std_ranges_chunk_view_std_ranges_ref_view_std_vector_int_____Iterator_true_ {
    unsafe fn constructor_1(
        this: *mut Self,
        mut parent_: *const std_ranges_chunk_view_std_ranges_ref_view_std_vector_int__std_allocator_int____,
        current_: ParameterObject<RandomAccessIterator<i32>>,
        mut missing_: i64,
    ) {
        let current_ = (current_.as_ptr() as *mut RandomAccessIterator<i32>);
        Constructor::construct(
            (&raw mut (*this)._M_current),
            ((current_).bind_lvalue_const(),),
        );
        std_ranges___access__End :: operator_call_2_const_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_122)) ) , &raw mut (*this)._M_end , LvalueRef ::bind ( & ( * parent_ ) . _M_base ) , ) ;
        (&raw mut (*this)._M_n).write((*parent_)._M_n);
        (&raw mut (*this)._M_missing).write(missing_);
    }
    unsafe fn _S_iter_cat() -> RandomAccessIteratorTag {
        {
            return RandomAccessIteratorTag;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn constructor_2(this: *mut Self) {
        (&raw mut (*this)._M_current).write(RandomAccessIterator::default());
        (&raw mut (*this)._M_end).write(RandomAccessIterator::default());
        (&raw mut (*this)._M_n).write(0_i64);
        (&raw mut (*this)._M_missing).write(0_i64);
    }    pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_{
        let this = (this.as_ptr()
            as *const std_ranges_chunk_view_std_ranges_ref_view_std_vector_int_____Iterator_true_);
        let mut __do_while = true;
        'loop_: while __do_while || (false) {
            __do_while = false;
            {}
        }
        return {
            temporary!(__tmp_46: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_47: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_45: std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_45, std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_::constructor_2_1(&raw mut __tmp_45, ParameterObject::bind(temporary!(__tmp_46, Constructor::construct((&raw mut __tmp_46), ((& ( * this ) . _M_current ).bind_lvalue_const(),)) )) , ParameterObject::bind(temporary!(__tmp_47, Constructor::construct((&raw mut __tmp_47), ((& ( * this ) . _M_end ).bind_lvalue_const(),)) )) ) );
                let _n_: i64 = (*this)._M_n;
                std_ranges_views__Take :: operator_call_1_class_std_ranges_subrange_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int______long ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut take_169)) ) , RvalueRef ::bind ( & mut __tmp_45 ) , _n_ , )
            })
        };
    }
    pub unsafe fn operator_inc_7(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_ranges_chunk_view_std_ranges_ref_view_std_vector_int_____Iterator_true_>
    {
        let this = (this.as_ptr()
            as *mut std_ranges_chunk_view_std_ranges_ref_view_std_vector_int_____Iterator_true_);
        let mut __do_while = true;
        'loop_: while __do_while || (false) {
            __do_while = false;
            {}
        }
        {
            temporary!(__tmp_48: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            (*this)._M_missing = ({
                let _it_: *mut RandomAccessIterator<i32> = &mut (*this)._M_current;
                let _n_: i64 = (*this)._M_n;
                temporary!(
                    __tmp_48,
                    Constructor::construct(
                        (&raw mut __tmp_48),
                        ((&mut (*this)._M_end).bind_lvalue_const(),)
                    )
                );
                std_ranges___advance_fn :: operator_call_3_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut advance_133)) ) , LvalueRef ::bind ( _it_ ) , _n_ , ParameterObject::bind(& mut __tmp_48) , )
            })
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits
    for std_ranges_chunk_view_std_ranges_ref_view_std_vector_int_____Iterator_true_
{
    type DifferenceType = i64;
    type ValueType = std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ ;
    type Pointer = ();
    type Reference = std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ ;
    type IteratorCategory = InputIteratorTag;
}
pub unsafe fn operator_cmp_207(
    x_: LvalueRef<
        Const<std_ranges_chunk_view_std_ranges_ref_view_std_vector_int_____Iterator_false_>,
    >,
    y_: LvalueRef<
        Const<std_ranges_chunk_view_std_ranges_ref_view_std_vector_int_____Iterator_false_>,
    >,
) -> libcc2rs::StrongOrdering {
    let x_ = (x_.as_ptr()
        as *const std_ranges_chunk_view_std_ranges_ref_view_std_vector_int_____Iterator_false_);
    let y_ = (y_.as_ptr()
        as *const std_ranges_chunk_view_std_ranges_ref_view_std_vector_int_____Iterator_false_);
    return ({
        let _a: *const RandomAccessIterator<i32> = &(*x_)._M_current;
        let _b: *const RandomAccessIterator<i32> = &(*y_)._M_current;
        __normal_iterator_operator_Spaceship_107(LvalueRef::bind(_a), LvalueRef::bind(_b))
    });
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_chunk_view_std_ranges_ref_view_std_vector_int_____Iterator_false_ {
    _M_current: RandomAccessIterator<i32>,
    _M_end: RandomAccessIterator<i32>,
    _M_n: i64,
    _M_missing: i64,
}
impl std_ranges_chunk_view_std_ranges_ref_view_std_vector_int_____Iterator_false_ {
    unsafe fn _S_iter_cat() -> RandomAccessIteratorTag {
        {
            return RandomAccessIteratorTag;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn constructor_2(this: *mut Self) {
        (&raw mut (*this)._M_current).write(RandomAccessIterator::default());
        (&raw mut (*this)._M_end).write(RandomAccessIterator::default());
        (&raw mut (*this)._M_n).write(0_i64);
        (&raw mut (*this)._M_missing).write(0_i64);
    }
}
impl IteratorTraits
    for std_ranges_chunk_view_std_ranges_ref_view_std_vector_int_____Iterator_false_
{
    type DifferenceType = i64;
    type ValueType = std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ ;
    type Pointer = ();
    type Reference = std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ ;
    type IteratorCategory = InputIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_chunk_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ { pub __base : std_ranges_view_interface_std_ranges_chunk_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____ , _M_base : std_ranges_ref_view_std_vector_int__std_allocator_int___ , _M_n : i64 , }
impl Upcast<std_ranges_view_interface_std_ranges_chunk_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____> for std_ranges_chunk_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ { unsafe fn upcast(__p: *mut std_ranges_chunk_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ ) -> *mut std_ranges_view_interface_std_ranges_chunk_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____  { (base_ptr!(__p, __base) as *mut std_ranges_view_interface_std_ranges_chunk_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____ ) } }
impl Downcast<std_ranges_chunk_view_std_ranges_ref_view_std_vector_int__std_allocator_int____> for std_ranges_view_interface_std_ranges_chunk_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____ { unsafe fn downcast(__p: *mut std_ranges_view_interface_std_ranges_chunk_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____ ) -> *mut std_ranges_chunk_view_std_ranges_ref_view_std_vector_int__std_allocator_int____  { (derived_ptr!(__p, std_ranges_chunk_view_std_ranges_ref_view_std_vector_int__std_allocator_int____, __base) as *mut std_ranges_chunk_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ ) } }
impl std_ranges_chunk_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut base_: std_ranges_ref_view_std_vector_int__std_allocator_int___,
        mut n_: i64,
    ) {
        (&raw mut (*this).__base).write(<std_ranges_view_interface_std_ranges_chunk_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____ >::default() );
        (&raw mut (*this)._M_base).write(base_);
        (&raw mut (*this)._M_n).write(n_);
        let mut __do_while = true;
        'loop_: while __do_while || (false) {
            __do_while = false;
            {}
        }
    }
    pub unsafe fn begin_5(
        this: LvalueRef<Const<Self>>,
    ) -> std_ranges_chunk_view_std_ranges_ref_view_std_vector_int_____Iterator_true_ {
        let this = (this.as_ptr() as *const std_ranges_chunk_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ );
        {
            temporary!(__tmp_49: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            return {
                let mut __v: std_ranges_chunk_view_std_ranges_ref_view_std_vector_int_____Iterator_true_  = ZeroInitialization::zero_init();
                std_ranges_chunk_view_std_ranges_ref_view_std_vector_int_____Iterator_true_::constructor_1(&raw mut __v, this , ParameterObject::bind(temporary!(__tmp_49, std_ranges___access__Begin :: operator_call_2_const_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_121)) ) , &raw mut __tmp_49 , LvalueRef ::bind ( & ( * this ) . _M_base ) , ) )) , 0_i64 ) ;
                __v
            };
        };
    }
    pub unsafe fn end_7(
        this: LvalueRef<Const<Self>>,
    ) -> std_ranges_chunk_view_std_ranges_ref_view_std_vector_int_____Iterator_true_ {
        let this = (this.as_ptr() as *const std_ranges_chunk_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ );
        {
            let mut missing_ : i64 = ( ( ( ( ( ( * this ) . _M_n ) - ( ( ( std_ranges___distance_fn :: operator_call_3_const_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut distance_134)) ) , LvalueRef ::bind ( & ( * this ) . _M_base ) , ) ) % ( ( * this ) . _M_n ) ) ) ) ) ) % ( ( * this ) . _M_n ) ) ;
            {
                temporary!(__tmp_50: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                return {
                    let mut __v: std_ranges_chunk_view_std_ranges_ref_view_std_vector_int_____Iterator_true_  = ZeroInitialization::zero_init();
                    std_ranges_chunk_view_std_ranges_ref_view_std_vector_int_____Iterator_true_::constructor_1(&raw mut __v, this , ParameterObject::bind(temporary!(__tmp_50, std_ranges___access__End :: operator_call_2_const_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_122)) ) , &raw mut __tmp_50 , LvalueRef ::bind ( & ( * this ) . _M_base ) , ) )) , missing_ ) ;
                    __v
                };
            };
        }
        panic!("ub: non-void function does not return a value")
    }
}
pub static mut _S_arity_208: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 2 });
pub static mut _S_has_simple_extra_args_209: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views__Chunk {
    pub __base: std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Chunk_,
}
impl Upcast<std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Chunk_>
    for std_ranges_views__Chunk
{
    unsafe fn upcast(
        __p: *mut std_ranges_views__Chunk,
    ) -> *mut std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Chunk_ {
        (base_ptr!(__p, __base)
            as *mut std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Chunk_)
    }
}
impl Downcast<std_ranges_views__Chunk>
    for std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Chunk_
{
    unsafe fn downcast(
        __p: *mut std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Chunk_,
    ) -> *mut std_ranges_views__Chunk {
        (derived_ptr!(__p, std_ranges_views__Chunk, __base) as *mut std_ranges_views__Chunk)
    }
}
impl std_ranges_views__Chunk {
    pub unsafe fn operator_call_1_class_std_vector_int__ref_long(
        this: LvalueRef<Const<Self>>,
        r_: LvalueRef<CxxVector<i32>>,
        mut n_: i64,
    ) -> std_ranges_chunk_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ {
        let this = (this.as_ptr() as *const std_ranges_views__Chunk);
        let r_ = (r_.as_ptr() as *mut CxxVector<i32>);
        return {
            let mut __v: std_ranges_chunk_view_std_ranges_ref_view_std_vector_int__std_allocator_int____  = ZeroInitialization::zero_init();
            std_ranges_chunk_view_std_ranges_ref_view_std_vector_int__std_allocator_int____::constructor_1(&raw mut __v, { let mut __v: std_ranges_ref_view_std_vector_int__std_allocator_int___  = ZeroInitialization::zero_init(); std_ranges_ref_view_std_vector_int__std_allocator_int___::constructor_1_1(&raw mut __v, LvalueRef::bind(r_ )) ;
__v } , n_ ) ;
            __v
        };
    }
}
pub static mut chunk_210: std::cell::LazyCell<std_ranges_views__Chunk> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__Chunk>::default() });
static mut _S_last_elt_present_211: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub unsafe fn operator_eq_212(
    x_: LvalueRef<
        Const<std_ranges_slide_view_std_ranges_ref_view_std_vector_int_____Iterator_true_>,
    >,
    y_: LvalueRef<
        Const<std_ranges_slide_view_std_ranges_ref_view_std_vector_int_____Iterator_true_>,
    >,
) -> bool {
    let x_ = (x_.as_ptr()
        as *const std_ranges_slide_view_std_ranges_ref_view_std_vector_int_____Iterator_true_);
    let y_ = (y_.as_ptr()
        as *const std_ranges_slide_view_std_ranges_ref_view_std_vector_int_____Iterator_true_);
    {
        return Cpp17EqualityComparable::is_equal(
            (&(*x_)._M_current).bind_lvalue_const(),
            (&(*y_)._M_current).bind_lvalue_const(),
        );
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn operator_cmp_213(
    x_: LvalueRef<
        Const<std_ranges_slide_view_std_ranges_ref_view_std_vector_int_____Iterator_true_>,
    >,
    y_: LvalueRef<
        Const<std_ranges_slide_view_std_ranges_ref_view_std_vector_int_____Iterator_true_>,
    >,
) -> libcc2rs::StrongOrdering {
    let x_ = (x_.as_ptr()
        as *const std_ranges_slide_view_std_ranges_ref_view_std_vector_int_____Iterator_true_);
    let y_ = (y_.as_ptr()
        as *const std_ranges_slide_view_std_ranges_ref_view_std_vector_int_____Iterator_true_);
    return ({
        let _a: *const RandomAccessIterator<i32> = &(*x_)._M_current;
        let _b: *const RandomAccessIterator<i32> = &(*y_)._M_current;
        __normal_iterator_operator_Spaceship_107(LvalueRef::bind(_a), LvalueRef::bind(_b))
    });
}
pub unsafe fn operator_add_214(
    i_: LvalueRef<
        Const<std_ranges_slide_view_std_ranges_ref_view_std_vector_int_____Iterator_true_>,
    >,
    mut n_: i64,
) -> std_ranges_slide_view_std_ranges_ref_view_std_vector_int_____Iterator_true_ {
    let i_ = (i_.as_ptr()
        as *const std_ranges_slide_view_std_ranges_ref_view_std_vector_int_____Iterator_true_);
    let mut r_: std_ranges_slide_view_std_ranges_ref_view_std_vector_int_____Iterator_true_ =
        (*i_).clone();
    std_ranges_slide_view_std_ranges_ref_view_std_vector_int_____Iterator_true_ :: operator_add_assign ( LvalueRef::bind(&raw mut r_ ) , n_ , ) ;
    return r_.clone();
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_slide_view_std_ranges_ref_view_std_vector_int_____Iterator_true_ { _M_current : RandomAccessIterator<i32> , _M_last_elt : std_ranges___detail__Absent___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____0_ , _M_n : i64 , }
impl std_ranges_slide_view_std_ranges_ref_view_std_vector_int_____Iterator_true_ {
    unsafe fn constructor_1(
        this: *mut Self,
        current_: ParameterObject<RandomAccessIterator<i32>>,
        mut n_: i64,
    ) {
        let current_ = (current_.as_ptr() as *mut RandomAccessIterator<i32>);
        Constructor::construct(
            (&raw mut (*this)._M_current),
            ((current_).bind_lvalue_const(),),
        );
        (&raw mut (*this)._M_last_elt).write(<std_ranges___detail__Absent___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____0_ >::default() );
        (&raw mut (*this)._M_n).write(n_);
    }
    unsafe fn _S_iter_concept() -> RandomAccessIteratorTag {
        {
            return RandomAccessIteratorTag;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn constructor_3(this: *mut Self) {
        (&raw mut (*this)._M_current).write(RandomAccessIterator::default());
        (&raw mut (*this)._M_last_elt).write(<std_ranges___detail__Absent___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____0_ >::default() );
        (&raw mut (*this)._M_n).write(0_i64);
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> std_span_int__18446744073709551615_ {
        let this = (this.as_ptr()
            as *const std_ranges_slide_view_std_ranges_ref_view_std_vector_int_____Iterator_true_);
        {
            temporary!(__tmp_51: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            return ({
                temporary!(
                    __tmp_51,
                    Constructor::construct(
                        (&raw mut __tmp_51),
                        ((&(*this)._M_current).bind_lvalue_const(),)
                    )
                );
                let _n_: i64 = (*this)._M_n;
                std_ranges_views__Counted :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut counted_171)) ) , ParameterObject::bind(& mut __tmp_51) , _n_ , )
            });
        };
    }
    pub unsafe fn operator_inc_7(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_ranges_slide_view_std_ranges_ref_view_std_vector_int_____Iterator_true_>
    {
        let this = (this.as_ptr()
            as *mut std_ranges_slide_view_std_ranges_ref_view_std_vector_int_____Iterator_true_);
        PrefixIncrement::prefix_increment((&mut (*this)._M_current).bind_lvalue()).as_ptr();
        {}
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_add_assign(
        this: LvalueRef<Self>,
        mut x_: i64,
    ) -> LvalueRef<std_ranges_slide_view_std_ranges_ref_view_std_vector_int_____Iterator_true_>
    {
        let this = (this.as_ptr()
            as *mut std_ranges_slide_view_std_ranges_ref_view_std_vector_int_____Iterator_true_);
        AdditionAssignment::addition_assignment(
            (&mut (*this)._M_current).bind_lvalue(),
            (&(x_ as isize)).bind_lvalue_const(),
        )
        .as_ptr();
        {}
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits
    for std_ranges_slide_view_std_ranges_ref_view_std_vector_int_____Iterator_true_
{
    type DifferenceType = i64;
    type ValueType = std_span_int__18446744073709551615_;
    type Pointer = ();
    type Reference = std_span_int__18446744073709551615_;
    type IteratorCategory = InputIteratorTag;
}
static mut _S_last_elt_present_215: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
pub unsafe fn operator_cmp_216(
    x_: LvalueRef<
        Const<std_ranges_slide_view_std_ranges_ref_view_std_vector_int_____Iterator_false_>,
    >,
    y_: LvalueRef<
        Const<std_ranges_slide_view_std_ranges_ref_view_std_vector_int_____Iterator_false_>,
    >,
) -> libcc2rs::StrongOrdering {
    let x_ = (x_.as_ptr()
        as *const std_ranges_slide_view_std_ranges_ref_view_std_vector_int_____Iterator_false_);
    let y_ = (y_.as_ptr()
        as *const std_ranges_slide_view_std_ranges_ref_view_std_vector_int_____Iterator_false_);
    return ({
        let _a: *const RandomAccessIterator<i32> = &(*x_)._M_current;
        let _b: *const RandomAccessIterator<i32> = &(*y_)._M_current;
        __normal_iterator_operator_Spaceship_107(LvalueRef::bind(_a), LvalueRef::bind(_b))
    });
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_slide_view_std_ranges_ref_view_std_vector_int_____Iterator_false_ { _M_current : RandomAccessIterator<i32> , _M_last_elt : std_ranges___detail__Absent___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____0_ , _M_n : i64 , }
impl std_ranges_slide_view_std_ranges_ref_view_std_vector_int_____Iterator_false_ {
    unsafe fn _S_iter_concept() -> RandomAccessIteratorTag {
        {
            return RandomAccessIteratorTag;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn constructor_3(this: *mut Self) {
        (&raw mut (*this)._M_current).write(RandomAccessIterator::default());
        (&raw mut (*this)._M_last_elt).write(<std_ranges___detail__Absent___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____0_ >::default() );
        (&raw mut (*this)._M_n).write(0_i64);
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> std_span_int__18446744073709551615_ {
        let this = (this.as_ptr()
            as *const std_ranges_slide_view_std_ranges_ref_view_std_vector_int_____Iterator_false_);
        {
            temporary!(__tmp_52: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            return ({
                temporary!(
                    __tmp_52,
                    Constructor::construct(
                        (&raw mut __tmp_52),
                        ((&(*this)._M_current).bind_lvalue_const(),)
                    )
                );
                let _n_: i64 = (*this)._M_n;
                std_ranges_views__Counted :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut counted_171)) ) , ParameterObject::bind(& mut __tmp_52) , _n_ , )
            });
        };
    }
}
impl IteratorTraits
    for std_ranges_slide_view_std_ranges_ref_view_std_vector_int_____Iterator_false_
{
    type DifferenceType = i64;
    type ValueType = std_span_int__18446744073709551615_;
    type Pointer = ();
    type Reference = std_span_int__18446744073709551615_;
    type IteratorCategory = InputIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
struct std_ranges_slide_view_std_ranges_ref_view_std_vector_int_____Sentinel {
    _M_end: RandomAccessIterator<i32>,
}
impl std_ranges_slide_view_std_ranges_ref_view_std_vector_int_____Sentinel {
    pub unsafe fn constructor_2(this: *mut Self) {
        (&raw mut (*this)._M_end).write(RandomAccessIterator::default());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_slide_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ { pub __base : std_ranges_view_interface_std_ranges_slide_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____ , _M_base : std_ranges_ref_view_std_vector_int__std_allocator_int___ , _M_n : i64 , _M_cached_begin : std_ranges___detail__Absent_std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int______0_ , _M_cached_end : std_ranges___detail__Absent_std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int______1_ , }
impl Upcast<std_ranges_view_interface_std_ranges_slide_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____> for std_ranges_slide_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ { unsafe fn upcast(__p: *mut std_ranges_slide_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ ) -> *mut std_ranges_view_interface_std_ranges_slide_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____  { (base_ptr!(__p, __base) as *mut std_ranges_view_interface_std_ranges_slide_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____ ) } }
impl Downcast<std_ranges_slide_view_std_ranges_ref_view_std_vector_int__std_allocator_int____> for std_ranges_view_interface_std_ranges_slide_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____ { unsafe fn downcast(__p: *mut std_ranges_view_interface_std_ranges_slide_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____ ) -> *mut std_ranges_slide_view_std_ranges_ref_view_std_vector_int__std_allocator_int____  { (derived_ptr!(__p, std_ranges_slide_view_std_ranges_ref_view_std_vector_int__std_allocator_int____, __base) as *mut std_ranges_slide_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ ) } }
impl std_ranges_slide_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut base_: std_ranges_ref_view_std_vector_int__std_allocator_int___,
        mut n_: i64,
    ) {
        (&raw mut (*this).__base).write(<std_ranges_view_interface_std_ranges_slide_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____ >::default() );
        (&raw mut (*this)._M_base).write(base_);
        (&raw mut (*this)._M_n).write(n_);
        (&raw mut (*this)._M_cached_begin).write(<std_ranges___detail__Absent_std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int______0_ >::default() );
        (&raw mut (*this)._M_cached_end).write(<std_ranges___detail__Absent_std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int______1_ >::default() );
        let mut __do_while = true;
        'loop_: while __do_while || (false) {
            __do_while = false;
            {}
        }
    }
    pub unsafe fn begin_3(
        this: LvalueRef<Const<Self>>,
    ) -> std_ranges_slide_view_std_ranges_ref_view_std_vector_int_____Iterator_true_ {
        let this = (this.as_ptr() as *const std_ranges_slide_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ );
        {
            temporary!(__tmp_53: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            return {
                let mut __v: std_ranges_slide_view_std_ranges_ref_view_std_vector_int_____Iterator_true_  = ZeroInitialization::zero_init();
                std_ranges_slide_view_std_ranges_ref_view_std_vector_int_____Iterator_true_::constructor_1(&raw mut __v, ParameterObject::bind(temporary!(__tmp_53, std_ranges___access__Begin :: operator_call_2_const_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_121)) ) , &raw mut __tmp_53 , LvalueRef ::bind ( & ( * this ) . _M_base ) , ) )) , ( * this ) . _M_n ) ;
                __v
            };
        };
    }
    pub unsafe fn end_5(
        this: LvalueRef<Const<Self>>,
    ) -> std_ranges_slide_view_std_ranges_ref_view_std_vector_int_____Iterator_true_ {
        let this = (this.as_ptr() as *const std_ranges_slide_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ );
        return {
            temporary!(__tmp_54: std_ranges_slide_view_std_ranges_ref_view_std_vector_int_____Iterator_true_ = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_54 = std_ranges_slide_view_std_ranges_ref_view_std_vector_int__std_allocator_int____::begin_3 ( LvalueRef::bind(this ) , ) );
                let _n_: i64  = ( std_ranges_slide_view_std_ranges_ref_view_std_vector_int__std_allocator_int____::size_7 ( LvalueRef::bind(this ) , ) as i64 ) ;
                operator_add_214(LvalueRef::bind(&mut __tmp_54), _n_)
            })
        };
    }
    pub unsafe fn size_7(this: LvalueRef<Const<Self>>) -> u64 {
        let this = (this.as_ptr() as *const std_ranges_slide_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ );
        let mut sz_ : i64 = ( ( ( ( std_ranges___distance_fn :: operator_call_3_const_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut distance_134)) ) , LvalueRef ::bind ( & ( * this ) . _M_base ) , ) ) - ( ( * this ) . _M_n ) ) ) + ( 1_i64 ) ) ;
        if ((sz_) < (0_i64)) {
            sz_ = 0_i64;
        }
        return __to_unsigned_like_120(sz_);
    }
}
pub static mut _S_arity_217: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 2 });
pub static mut _S_has_simple_extra_args_218: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views__Slide {
    pub __base: std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Slide_,
}
impl Upcast<std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Slide_>
    for std_ranges_views__Slide
{
    unsafe fn upcast(
        __p: *mut std_ranges_views__Slide,
    ) -> *mut std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Slide_ {
        (base_ptr!(__p, __base)
            as *mut std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Slide_)
    }
}
impl Downcast<std_ranges_views__Slide>
    for std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Slide_
{
    unsafe fn downcast(
        __p: *mut std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Slide_,
    ) -> *mut std_ranges_views__Slide {
        (derived_ptr!(__p, std_ranges_views__Slide, __base) as *mut std_ranges_views__Slide)
    }
}
impl std_ranges_views__Slide {
    pub unsafe fn operator_call_1_class_std_vector_int__ref_long(
        this: LvalueRef<Const<Self>>,
        r_: LvalueRef<CxxVector<i32>>,
        mut n_: i64,
    ) -> std_ranges_slide_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ {
        let this = (this.as_ptr() as *const std_ranges_views__Slide);
        let r_ = (r_.as_ptr() as *mut CxxVector<i32>);
        return {
            let mut __v: std_ranges_slide_view_std_ranges_ref_view_std_vector_int__std_allocator_int____  = ZeroInitialization::zero_init();
            std_ranges_slide_view_std_ranges_ref_view_std_vector_int__std_allocator_int____::constructor_1(&raw mut __v, { let mut __v: std_ranges_ref_view_std_vector_int__std_allocator_int___  = ZeroInitialization::zero_init(); std_ranges_ref_view_std_vector_int__std_allocator_int___::constructor_1_1(&raw mut __v, LvalueRef::bind(r_ )) ;
__v } , n_ ) ;
            __v
        };
    }
}
pub static mut slide_219: std::cell::LazyCell<std_ranges_views__Slide> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__Slide>::default() });
pub unsafe fn operator_eq_220(
    x_: LvalueRef<Const<std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_63_33____Iterator >>,
    y_: LvalueRef<Const<std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_63_33____Iterator >>,
) -> bool {
    let x_ = (x_.as_ptr() as *const std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_63_33____Iterator );
    let y_ = (y_.as_ptr() as *const std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_63_33____Iterator );
    return Cpp17EqualityComparable::is_equal(
        (&(*x_)._M_current).bind_lvalue_const(),
        (&(*y_)._M_current).bind_lvalue_const(),
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
struct std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_63_33____Iterator { _M_parent : *mut std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_63_33__ , _M_current : RandomAccessIterator<i32> , _M_next : RandomAccessIterator<i32> , }
impl std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_63_33____Iterator { unsafe fn constructor_1(this: *mut Self, parent_: LvalueRef<std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_63_33__ >, current_: ParameterObject<RandomAccessIterator<i32> >, next_: ParameterObject<RandomAccessIterator<i32> >, ) { let current_ = (current_.as_ptr() as *mut RandomAccessIterator<i32> ); let next_ = (next_.as_ptr() as *mut RandomAccessIterator<i32> ); let parent_ = (parent_.as_ptr() as *mut std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_63_33__ ); (&raw mut (*this)._M_parent).write((parent_ ) ); Constructor::construct((&raw mut (*this)._M_current), ((current_ ).bind_lvalue_const(),)) ;
Constructor::construct((&raw mut (*this)._M_next), ((next_ ).bind_lvalue_const(),)) ;
} unsafe fn _S_iter_concept ( ) -> BidirectionalIteratorTag { { return BidirectionalIteratorTag ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn constructor_2(this: *mut Self, ) { (&raw mut (*this)._M_parent).write(std::ptr::null_mut() ); (&raw mut (*this)._M_current).write(RandomAccessIterator::default() ); (&raw mut (*this)._M_next).write(RandomAccessIterator::default() ); } pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ { let this = (this.as_ptr() as *const std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_63_33____Iterator ); let mut __do_while = true ;
'loop_: while __do_while || ( false ) { __do_while = false ;
{ } } { temporary!(__tmp_55: RandomAccessIterator<i32> = ZeroInitialization::zero_init());temporary!(__tmp_56: RandomAccessIterator<i32> = ZeroInitialization::zero_init());return { let mut __v: std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_  = ZeroInitialization::zero_init(); std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_::constructor_2_1(&raw mut __v, ParameterObject::bind(temporary!(__tmp_55, Constructor::construct((&raw mut __tmp_55), ((& ( * this ) . _M_current ).bind_lvalue_const(),)) )) , ParameterObject::bind(temporary!(__tmp_56, Constructor::construct((&raw mut __tmp_56), ((& ( * this ) . _M_next ).bind_lvalue_const(),)) )) ) ;
__v } } ;
} pub unsafe fn operator_inc_5 ( this: LvalueRef<Self> , ) -> LvalueRef<std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_63_33____Iterator > { let this = (this.as_ptr() as *mut std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_63_33____Iterator ); let mut __do_while = true ;
'loop_: while __do_while || ( false ) { __do_while = false ;
{ } } CopyAssignable::copy_assign((& mut ( * this ) . _M_current ).bind_lvalue(), (& mut ( * this ) . _M_next ).bind_lvalue_const()).as_ptr() ;
{ temporary!(__tmp_58: RandomAccessIterator<i32> = ZeroInitialization::zero_init());temporary!(__tmp_57: RandomAccessIterator<i32> = ZeroInitialization::zero_init());MoveAssignable::move_assign((& mut ( * this ) . _M_next ).bind_lvalue(), (temporary!(__tmp_57, ( { temporary!(__tmp_58, Constructor::construct((&raw mut __tmp_58), ((& mut ( * this ) . _M_current ).bind_lvalue_const(),)) ); std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_63_33__::_M_find_next ( LvalueRef::bind(&raw mut ( * ( * this ) . _M_parent ) ) , &raw mut __tmp_57 , ParameterObject::bind(& mut __tmp_58) , ) } ) )).bind_rvalue()).as_ptr() } ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} }
impl IteratorTraits for std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_63_33____Iterator { type DifferenceType = i64 ; type ValueType = std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ ; type Pointer = () ; type Reference = std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ ; type IteratorCategory = InputIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_63_33__ { pub __base : std_ranges_view_interface_std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_63_33___ , pub _M_base : std_ranges_ref_view_std_vector_int__std_allocator_int___ , _M_pred : std_ranges___detail___box__lambda_at_ranges_views_cxx23_cpp_63_33__ , _M_cached_begin : std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____ , }
impl Upcast<std_ranges_view_interface_std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_63_33___> for std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_63_33__ { unsafe fn upcast(__p: *mut std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_63_33__ ) -> *mut std_ranges_view_interface_std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_63_33___  { (base_ptr!(__p, __base) as *mut std_ranges_view_interface_std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_63_33___ ) } }
impl Downcast<std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_63_33__> for std_ranges_view_interface_std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_63_33___ { unsafe fn downcast(__p: *mut std_ranges_view_interface_std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_63_33___ ) -> *mut std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_63_33__  { (derived_ptr!(__p, std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_63_33__, __base) as *mut std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_63_33__ ) } }
impl std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_63_33__ { unsafe fn _M_find_next ( this: LvalueRef<Self> , __return: *mut RandomAccessIterator<i32> , current_ : ParameterObject<RandomAccessIterator<i32> > , ) { let current_ = (current_.as_ptr() as *mut RandomAccessIterator<i32> ); let this = (this.as_ptr() as *mut std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_63_33__ ); let mut __do_while = true ;
'loop_: while __do_while || ( false ) { __do_while = false ;
{ } } let mut pred_ : FnPtr<Generic> = lambda! ( Generic , { let this_ : *mut std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_63_33__ = this ;
} , | x_: LvalueRef<i32 >, y_: LvalueRef<i32 >, | -> bool { let x_ = (x_.as_ptr() as *mut i32 ); let y_ = (y_.as_ptr() as *mut i32 ); return ! ( ( { let _x: i32  = ( * x_ ) ; let _y: i32  = ( * y_ ) ; ( ( * ((std_ranges___detail___box__lambda_at_ranges_views_cxx23_cpp_63_33__ :: operator_deref_12 ( LvalueRef::bind(&raw mut ( * this_ ) . _M_pred ) , ) ).as_ptr() as *mut FnPtr<fn(i32 ,i32 ,) -> bool > ) ) ) .call ( _x , _y , ) } ) ) ;
} ) ;
;
;
object!(it_, (RandomAccessIterator<i32> ), |it_| { temporary!(__tmp_59: RandomAccessIterator<i32> = ZeroInitialization::zero_init());temporary!(__tmp_60: RandomAccessIterator<i32> = ZeroInitialization::zero_init());( { temporary!(__tmp_59, Constructor::construct((&raw mut __tmp_59), ((current_ ).bind_lvalue_const(),)) ); temporary!(__tmp_60, std_ranges___access__End :: operator_call_2_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_122)) ) , &raw mut __tmp_60 , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) ); std_ranges___adjacent_find_fn :: operator_call_1_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____struct_std_identity_class__lambda_at__usr_lib_gcc_x86_64neglinuxneggnu_14_____________include_c___14_ranges_6918_21_ ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut adjacent_find_146)) ) , it_ , ParameterObject::bind(& mut __tmp_59) , ParameterObject::bind(& mut __tmp_60) , pred_ .copy_from() , <std_identity >::default() , ) } )  }); ;
;
{ temporary!(__tmp_61: RandomAccessIterator<i32> = ZeroInitialization::zero_init());temporary!(__tmp_62: RandomAccessIterator<i32> = ZeroInitialization::zero_init());( { temporary!(__tmp_61, Constructor::construct((&raw mut __tmp_61), ((& mut it_ ).bind_lvalue_const(),)) ); temporary!(__tmp_62, std_ranges___access__End :: operator_call_2_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_122)) ) , &raw mut __tmp_62 , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) ); std_ranges___next_fn :: operator_call_4_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut next_135)) ) , __return , ParameterObject::bind(& mut __tmp_61) , 1_i64 , ParameterObject::bind(& mut __tmp_62) , ) } ) } ;
return ;
;
} pub unsafe fn constructor_2(this: *mut Self, mut base_: std_ranges_ref_view_std_vector_int__std_allocator_int___ , mut pred_: FnPtr<fn(i32 ,i32 ,) -> bool > , ) { (&raw mut (*this).__base).write(<std_ranges_view_interface_std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_63_33___ >::default() ); (&raw mut (*this)._M_base).write(base_ ); std_ranges___detail___box__lambda_at_ranges_views_cxx23_cpp_63_33__::constructor_3(&raw mut (*this)._M_pred, RvalueRef::bind(& mut pred_ )) ;
(&raw mut (*this)._M_cached_begin).write(<std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____ >::default() ); } pub unsafe fn begin ( this: LvalueRef<Self> , ) -> std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_63_33____Iterator { let this = (this.as_ptr() as *mut std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_63_33__ ); let mut __do_while = true ;
'loop_: while __do_while || ( false ) { __do_while = false ;
{ } } let mut it_ : RandomAccessIterator<i32> = RandomAccessIterator::default() ;
;
;
if std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____::_M_has_value ( LvalueRef::bind(&raw const ( * this ) . _M_cached_begin ) , ) { { temporary!(__tmp_63: RandomAccessIterator<i32> = ZeroInitialization::zero_init());MoveAssignable::move_assign((& mut it_ ).bind_lvalue(), (temporary!(__tmp_63, ( { let _r_: *mut std_ranges_ref_view_std_vector_int__std_allocator_int___  = & mut ( * this ) . _M_base ; std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____::_M_get ( LvalueRef::bind(&raw const ( * this ) . _M_cached_begin ) , &raw mut __tmp_63 , LvalueRef ::bind ( _r_ ) , ) } ) )).bind_rvalue()).as_ptr() } ;
} else { { temporary!(__tmp_65: RandomAccessIterator<i32> = ZeroInitialization::zero_init());temporary!(__tmp_64: RandomAccessIterator<i32> = ZeroInitialization::zero_init());MoveAssignable::move_assign((& mut it_ ).bind_lvalue(), (temporary!(__tmp_64, ( { temporary!(__tmp_65, std_ranges___access__Begin :: operator_call_2_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_121)) ) , &raw mut __tmp_65 , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) ); std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_63_33__::_M_find_next ( LvalueRef::bind(this ) , &raw mut __tmp_64 , ParameterObject::bind(& mut __tmp_65) , ) } ) )).bind_rvalue()).as_ptr() } ;
( { let _r_: *mut std_ranges_ref_view_std_vector_int__std_allocator_int___  = & mut ( * this ) . _M_base ; std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____::_M_set ( LvalueRef::bind(&raw mut ( * this ) . _M_cached_begin ) , LvalueRef ::bind ( _r_ ) , LvalueRef ::bind ( & it_ ) , ) } ) ;
} { temporary!(__tmp_66: RandomAccessIterator<i32> = ZeroInitialization::zero_init());temporary!(__tmp_67: RandomAccessIterator<i32> = ZeroInitialization::zero_init());return { let mut __v: std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_63_33____Iterator  = ZeroInitialization::zero_init(); std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_63_33____Iterator::constructor_1(&raw mut __v, LvalueRef::bind(& mut ( * this ) ), ParameterObject::bind(temporary!(__tmp_66, std_ranges___access__Begin :: operator_call_2_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_121)) ) , &raw mut __tmp_66 , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) )) , ParameterObject::bind(temporary!(__tmp_67, Constructor::construct((&raw mut __tmp_67), ((& mut it_ ).bind_lvalue_const(),)) )) ) ;
__v } } ;
} pub unsafe fn end ( this: LvalueRef<Self> , ) -> std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_63_33____Iterator { let this = (this.as_ptr() as *mut std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_63_33__ ); { { temporary!(__tmp_68: RandomAccessIterator<i32> = ZeroInitialization::zero_init());temporary!(__tmp_69: RandomAccessIterator<i32> = ZeroInitialization::zero_init());return { let mut __v: std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_63_33____Iterator  = ZeroInitialization::zero_init(); std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_63_33____Iterator::constructor_1(&raw mut __v, LvalueRef::bind(& mut ( * this ) ), ParameterObject::bind(temporary!(__tmp_68, std_ranges___access__End :: operator_call_2_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_122)) ) , &raw mut __tmp_68 , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) )) , ParameterObject::bind(temporary!(__tmp_69, std_ranges___access__End :: operator_call_2_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_122)) ) , &raw mut __tmp_69 , LvalueRef ::bind ( & mut ( * this ) . _M_base ) , ) )) ) ;
__v } } ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_63_33__ >, ) { let _a0 = (_a0.as_ptr() as *mut std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_63_33__ ); (&raw mut (*this).__base).write(( * _a0 ) . __base ); (&raw mut (*this)._M_base).write(( * _a0 ) . _M_base ); (&raw mut (*this)._M_pred).write(( * _a0 ) . _M_pred .clone() ); std_ranges___detail__CachedPosition_std_ranges_ref_view_std_vector_int__std_allocator_int____::constructor_3(&raw mut (*this)._M_cached_begin, RvalueRef::bind(& mut ( * _a0 ) . _M_cached_begin )) ;
} }
pub static mut _S_arity_221: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 2 });
pub static mut _S_has_simple_extra_args_222: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views__ChunkBy {
    pub __base: std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__ChunkBy_,
}
impl Upcast<std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__ChunkBy_>
    for std_ranges_views__ChunkBy
{
    unsafe fn upcast(
        __p: *mut std_ranges_views__ChunkBy,
    ) -> *mut std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__ChunkBy_ {
        (base_ptr!(__p, __base)
            as *mut std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__ChunkBy_)
    }
}
impl Downcast<std_ranges_views__ChunkBy>
    for std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__ChunkBy_
{
    unsafe fn downcast(
        __p: *mut std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__ChunkBy_,
    ) -> *mut std_ranges_views__ChunkBy {
        (derived_ptr!(__p, std_ranges_views__ChunkBy, __base) as *mut std_ranges_views__ChunkBy)
    }
}
impl std_ranges_views__ChunkBy {
    pub unsafe fn operator_call_1_class_std_vector_int__ref_const_class__lambda_at_ranges_views_cxx23_cpp_63_33__ref(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_63_33__,
        r_: LvalueRef<CxxVector<i32>>,
        pred_: LvalueRef<Const<FnPtr<fn(i32, i32) -> bool>>>,
    ) {
        let this = (this.as_ptr() as *const std_ranges_views__ChunkBy);
        let r_ = (r_.as_ptr() as *mut CxxVector<i32>);
        let pred_ = (pred_.as_ptr() as *const FnPtr<fn(i32, i32) -> bool>);
        std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_63_33__::constructor_2(__return, { let mut __v: std_ranges_ref_view_std_vector_int__std_allocator_int___  = ZeroInitialization::zero_init(); std_ranges_ref_view_std_vector_int__std_allocator_int___::constructor_1_1(&raw mut __v, LvalueRef::bind(r_ )) ;
__v } , ( * pred_ ) .copy_from() ) ;
        return;
    }
}
pub static mut chunk_by_223: std::cell::LazyCell<std_ranges_views__ChunkBy> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__ChunkBy>::default() });
pub unsafe fn operator_eq_224(
    x_: LvalueRef<Const<std_ranges_repeat_view_int__int___Iterator>>,
    y_: LvalueRef<Const<std_ranges_repeat_view_int__int___Iterator>>,
) -> bool {
    let x_ = (x_.as_ptr() as *const std_ranges_repeat_view_int__int___Iterator);
    let y_ = (y_.as_ptr() as *const std_ranges_repeat_view_int__int___Iterator);
    return (((*x_)._M_current) == ((*y_)._M_current));
}
pub unsafe fn operator_cmp_225(
    x_: LvalueRef<Const<std_ranges_repeat_view_int__int___Iterator>>,
    y_: LvalueRef<Const<std_ranges_repeat_view_int__int___Iterator>>,
) -> libcc2rs::StrongOrdering {
    let x_ = (x_.as_ptr() as *const std_ranges_repeat_view_int__int___Iterator);
    let y_ = (y_.as_ptr() as *const std_ranges_repeat_view_int__int___Iterator);
    return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
        &((*x_)._M_current),
        &((*y_)._M_current),
    ));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
struct std_ranges_repeat_view_int__int___Iterator {
    _M_value: *const i32,
    _M_current: i32,
}
impl std_ranges_repeat_view_int__int___Iterator {
    unsafe fn constructor_1(this: *mut Self, mut value_: *const i32, mut bound_: i32) {
        (&raw mut (*this)._M_value).write(value_);
        (&raw mut (*this)._M_current).write(bound_);
        {
            let mut __do_while = true;
            'loop_: while __do_while || (false) {
                __do_while = false;
                {}
            }
        }
    }
    pub unsafe fn constructor_2(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = (this.as_ptr() as *const std_ranges_repeat_view_int__int___Iterator);
        return LvalueRef::bind(&(*(*this)._M_value));
    }
    pub unsafe fn operator_inc_4(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_ranges_repeat_view_int__int___Iterator> {
        let this = (this.as_ptr() as *mut std_ranges_repeat_view_int__int___Iterator);
        (*this)._M_current.prefix_inc();
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std_ranges_repeat_view_int__int___Iterator {
    type DifferenceType = i32;
    type ValueType = i32;
    type Pointer = ();
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
impl Default for std_ranges_repeat_view_int__int___Iterator {
    fn default() -> Self {
        unsafe {
            std_ranges_repeat_view_int__int___Iterator {
                _M_value: std::ptr::null(),
                _M_current: 0_i32,
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_repeat_view_int__int_ {
    pub __base: std_ranges_view_interface_std_ranges_repeat_view_int__int__,
    _M_value: std_ranges___detail___box_int_,
    _M_bound: i32,
}
impl Upcast<std_ranges_view_interface_std_ranges_repeat_view_int__int__>
    for std_ranges_repeat_view_int__int_
{
    unsafe fn upcast(
        __p: *mut std_ranges_repeat_view_int__int_,
    ) -> *mut std_ranges_view_interface_std_ranges_repeat_view_int__int__ {
        (base_ptr!(__p, __base) as *mut std_ranges_view_interface_std_ranges_repeat_view_int__int__)
    }
}
impl Downcast<std_ranges_repeat_view_int__int_>
    for std_ranges_view_interface_std_ranges_repeat_view_int__int__
{
    unsafe fn downcast(
        __p: *mut std_ranges_view_interface_std_ranges_repeat_view_int__int__,
    ) -> *mut std_ranges_repeat_view_int__int_ {
        (derived_ptr!(__p, std_ranges_repeat_view_int__int_, __base)
            as *mut std_ranges_repeat_view_int__int_)
    }
}
impl std_ranges_repeat_view_int__int_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_3(this: *mut Self, value_: RvalueRef<i32>, mut bound_: i32) {
        let value_ = (value_.as_ptr() as *mut i32);
        (&raw mut (*this).__base)
            .write(<std_ranges_view_interface_std_ranges_repeat_view_int__int__>::default());
        std_ranges___detail___box_int_::constructor_3(
            &raw mut (*this)._M_value,
            RvalueRef::bind(value_),
        );
        (&raw mut (*this)._M_bound).write(bound_);
    }
    pub unsafe fn begin(
        this: LvalueRef<Const<Self>>,
    ) -> std_ranges_repeat_view_int__int___Iterator {
        let this = (this.as_ptr() as *const std_ranges_repeat_view_int__int_);
        return {
            let mut __v: std_ranges_repeat_view_int__int___Iterator =
                ZeroInitialization::zero_init();
            std_ranges_repeat_view_int__int___Iterator::constructor_1(
                &raw mut __v,
                ((std_ranges___detail___box_int_::operator_deref_13(LvalueRef::bind(
                    &raw const (*this)._M_value,
                )))
                .as_ptr() as *const i32),
                0_i32,
            );
            __v
        };
    }
    pub unsafe fn end_6(
        this: LvalueRef<Const<Self>>,
    ) -> std_ranges_repeat_view_int__int___Iterator {
        let this = (this.as_ptr() as *const std_ranges_repeat_view_int__int_);
        return {
            let mut __v: std_ranges_repeat_view_int__int___Iterator =
                ZeroInitialization::zero_init();
            std_ranges_repeat_view_int__int___Iterator::constructor_1(
                &raw mut __v,
                ((std_ranges___detail___box_int_::operator_deref_13(LvalueRef::bind(
                    &raw const (*this)._M_value,
                )))
                .as_ptr() as *const i32),
                (*this)._M_bound,
            );
            __v
        };
    }
}
impl Default for std_ranges_repeat_view_int__int_ {
    fn default() -> Self {
        unsafe {
            std_ranges_repeat_view_int__int_ {
                __base: <std_ranges_view_interface_std_ranges_repeat_view_int__int__>::default(),
                _M_value: <std_ranges___detail___box_int_>::default(),
                _M_bound: 0_i32,
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views__Repeat {
    __empty: u8,
}
impl std_ranges_views__Repeat {
    pub unsafe fn operator_call_2_int_int(
        this: LvalueRef<Const<Self>>,
        value_: RvalueRef<i32>,
        mut bound_: i32,
    ) -> std_ranges_repeat_view_int__int_ {
        let this = (this.as_ptr() as *const std_ranges_views__Repeat);
        let value_ = (value_.as_ptr() as *mut i32);
        return {
            let mut __v: std_ranges_repeat_view_int__int_ = ZeroInitialization::zero_init();
            std_ranges_repeat_view_int__int_::constructor_3(
                &raw mut __v,
                RvalueRef::bind(value_),
                bound_,
            );
            __v
        };
    }
}
pub static mut repeat_226: std::cell::LazyCell<std_ranges_views__Repeat> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__Repeat>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_stride_view_std_ranges_ref_view_std_vector_int______iter_cat_true_ {
    __empty: u8,
}
impl std_ranges_stride_view_std_ranges_ref_view_std_vector_int______iter_cat_true_ {
    unsafe fn _S_iter_cat() -> RandomAccessIteratorTag {
        {
            return RandomAccessIteratorTag;
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_stride_view_std_ranges_ref_view_std_vector_int______iter_cat_false_ {
    __empty: u8,
}
impl std_ranges_stride_view_std_ranges_ref_view_std_vector_int______iter_cat_false_ {
    unsafe fn _S_iter_cat() -> RandomAccessIteratorTag {
        {
            return RandomAccessIteratorTag;
        }
        panic!("ub: non-void function does not return a value")
    }
}
pub unsafe fn operator_eq_227(
    x_: LvalueRef<
        Const<std_ranges_stride_view_std_ranges_ref_view_std_vector_int_____Iterator_true_>,
    >,
    y_: LvalueRef<
        Const<std_ranges_stride_view_std_ranges_ref_view_std_vector_int_____Iterator_true_>,
    >,
) -> bool {
    let x_ = (x_.as_ptr()
        as *const std_ranges_stride_view_std_ranges_ref_view_std_vector_int_____Iterator_true_);
    let y_ = (y_.as_ptr()
        as *const std_ranges_stride_view_std_ranges_ref_view_std_vector_int_____Iterator_true_);
    return Cpp17EqualityComparable::is_equal(
        (&(*x_)._M_current).bind_lvalue_const(),
        (&(*y_)._M_current).bind_lvalue_const(),
    );
}
pub unsafe fn operator_cmp_228(
    x_: LvalueRef<
        Const<std_ranges_stride_view_std_ranges_ref_view_std_vector_int_____Iterator_true_>,
    >,
    y_: LvalueRef<
        Const<std_ranges_stride_view_std_ranges_ref_view_std_vector_int_____Iterator_true_>,
    >,
) -> libcc2rs::StrongOrdering {
    let x_ = (x_.as_ptr()
        as *const std_ranges_stride_view_std_ranges_ref_view_std_vector_int_____Iterator_true_);
    let y_ = (y_.as_ptr()
        as *const std_ranges_stride_view_std_ranges_ref_view_std_vector_int_____Iterator_true_);
    return ({
        let _a: *const RandomAccessIterator<i32> = &(*x_)._M_current;
        let _b: *const RandomAccessIterator<i32> = &(*y_)._M_current;
        __normal_iterator_operator_Spaceship_107(LvalueRef::bind(_a), LvalueRef::bind(_b))
    });
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_stride_view_std_ranges_ref_view_std_vector_int_____Iterator_true_ {
    pub __base: std_ranges_stride_view_std_ranges_ref_view_std_vector_int______iter_cat_true_,
    _M_current: RandomAccessIterator<i32>,
    _M_end: RandomAccessIterator<i32>,
    _M_stride: i64,
    _M_missing: i64,
}
impl Upcast<std_ranges_stride_view_std_ranges_ref_view_std_vector_int______iter_cat_true_>
    for std_ranges_stride_view_std_ranges_ref_view_std_vector_int_____Iterator_true_
{
    unsafe fn upcast(
        __p: *mut std_ranges_stride_view_std_ranges_ref_view_std_vector_int_____Iterator_true_,
    ) -> *mut std_ranges_stride_view_std_ranges_ref_view_std_vector_int______iter_cat_true_ {
        (base_ptr!(__p, __base)
            as *mut std_ranges_stride_view_std_ranges_ref_view_std_vector_int______iter_cat_true_)
    }
}
impl Downcast<std_ranges_stride_view_std_ranges_ref_view_std_vector_int_____Iterator_true_>
    for std_ranges_stride_view_std_ranges_ref_view_std_vector_int______iter_cat_true_
{
    unsafe fn downcast(
        __p: *mut std_ranges_stride_view_std_ranges_ref_view_std_vector_int______iter_cat_true_,
    ) -> *mut std_ranges_stride_view_std_ranges_ref_view_std_vector_int_____Iterator_true_ {
        (derived_ptr!(
            __p,
            std_ranges_stride_view_std_ranges_ref_view_std_vector_int_____Iterator_true_,
            __base
        )
            as *mut std_ranges_stride_view_std_ranges_ref_view_std_vector_int_____Iterator_true_)
    }
}
impl std_ranges_stride_view_std_ranges_ref_view_std_vector_int_____Iterator_true_ {
    unsafe fn constructor_1(
        this: *mut Self,
        mut parent_: *const std_ranges_stride_view_std_ranges_ref_view_std_vector_int__std_allocator_int____,
        current_: ParameterObject<RandomAccessIterator<i32>>,
        mut missing_: i64,
    ) {
        let current_ = (current_.as_ptr() as *mut RandomAccessIterator<i32>);
        (&raw mut (*this).__base).write(<std_ranges_stride_view_std_ranges_ref_view_std_vector_int______iter_cat_true_ >::default() );
        Constructor::construct((&raw mut (*this)._M_current), ((current_).bind_rvalue(),));
        std_ranges___access__End :: operator_call_2_const_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_122)) ) , &raw mut (*this)._M_end , LvalueRef ::bind ( & ( * parent_ ) . _M_base ) , ) ;
        (&raw mut (*this)._M_stride).write((*parent_)._M_stride);
        (&raw mut (*this)._M_missing).write(missing_);
    }
    unsafe fn _S_iter_concept() -> RandomAccessIteratorTag {
        {
            return RandomAccessIteratorTag;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn constructor_2(this: *mut Self) {
        (&raw mut (*this).__base).write(<std_ranges_stride_view_std_ranges_ref_view_std_vector_int______iter_cat_true_ >::default() );
        (&raw mut (*this)._M_current).write(RandomAccessIterator::default());
        (&raw mut (*this)._M_end).write(RandomAccessIterator::default());
        (&raw mut (*this)._M_stride).write(0_i64);
        (&raw mut (*this)._M_missing).write(0_i64);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = (this.as_ptr()
            as *const std_ranges_stride_view_std_ranges_ref_view_std_vector_int_____Iterator_true_);
        return LvalueRef::bind(
            &mut (*((Indirection::indirection((&(*this)._M_current).bind_lvalue_const())).as_ptr()
                as *mut i32)),
        );
    }
    pub unsafe fn operator_inc_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_ranges_stride_view_std_ranges_ref_view_std_vector_int_____Iterator_true_>
    {
        let this = (this.as_ptr()
            as *mut std_ranges_stride_view_std_ranges_ref_view_std_vector_int_____Iterator_true_);
        let mut __do_while = true;
        'loop_: while __do_while || (false) {
            __do_while = false;
            {}
        }
        {
            temporary!(__tmp_70: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            (*this)._M_missing = ({
                let _it_: *mut RandomAccessIterator<i32> = &mut (*this)._M_current;
                let _n_: i64 = (*this)._M_stride;
                temporary!(
                    __tmp_70,
                    Constructor::construct(
                        (&raw mut __tmp_70),
                        ((&mut (*this)._M_end).bind_lvalue_const(),)
                    )
                );
                std_ranges___advance_fn :: operator_call_3_class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int____class___gnu_cxx___normal_iterator_int_ptr__class_std_vector_int___ ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut advance_133)) ) , LvalueRef ::bind ( _it_ ) , _n_ , ParameterObject::bind(& mut __tmp_70) , )
            })
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits
    for std_ranges_stride_view_std_ranges_ref_view_std_vector_int_____Iterator_true_
{
    type DifferenceType = i64;
    type ValueType = i32;
    type Pointer = ();
    type Reference = LvalueRef<i32>;
    type IteratorCategory = RandomAccessIteratorTag;
}
pub unsafe fn operator_cmp_229(
    x_: LvalueRef<
        Const<std_ranges_stride_view_std_ranges_ref_view_std_vector_int_____Iterator_false_>,
    >,
    y_: LvalueRef<
        Const<std_ranges_stride_view_std_ranges_ref_view_std_vector_int_____Iterator_false_>,
    >,
) -> libcc2rs::StrongOrdering {
    let x_ = (x_.as_ptr()
        as *const std_ranges_stride_view_std_ranges_ref_view_std_vector_int_____Iterator_false_);
    let y_ = (y_.as_ptr()
        as *const std_ranges_stride_view_std_ranges_ref_view_std_vector_int_____Iterator_false_);
    return ({
        let _a: *const RandomAccessIterator<i32> = &(*x_)._M_current;
        let _b: *const RandomAccessIterator<i32> = &(*y_)._M_current;
        __normal_iterator_operator_Spaceship_107(LvalueRef::bind(_a), LvalueRef::bind(_b))
    });
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_stride_view_std_ranges_ref_view_std_vector_int_____Iterator_false_ {
    pub __base: std_ranges_stride_view_std_ranges_ref_view_std_vector_int______iter_cat_false_,
    _M_current: RandomAccessIterator<i32>,
    _M_end: RandomAccessIterator<i32>,
    _M_stride: i64,
    _M_missing: i64,
}
impl Upcast<std_ranges_stride_view_std_ranges_ref_view_std_vector_int______iter_cat_false_>
    for std_ranges_stride_view_std_ranges_ref_view_std_vector_int_____Iterator_false_
{
    unsafe fn upcast(
        __p: *mut std_ranges_stride_view_std_ranges_ref_view_std_vector_int_____Iterator_false_,
    ) -> *mut std_ranges_stride_view_std_ranges_ref_view_std_vector_int______iter_cat_false_ {
        (base_ptr!(__p, __base)
            as *mut std_ranges_stride_view_std_ranges_ref_view_std_vector_int______iter_cat_false_)
    }
}
impl Downcast<std_ranges_stride_view_std_ranges_ref_view_std_vector_int_____Iterator_false_>
    for std_ranges_stride_view_std_ranges_ref_view_std_vector_int______iter_cat_false_
{
    unsafe fn downcast(
        __p: *mut std_ranges_stride_view_std_ranges_ref_view_std_vector_int______iter_cat_false_,
    ) -> *mut std_ranges_stride_view_std_ranges_ref_view_std_vector_int_____Iterator_false_ {
        (derived_ptr!(
            __p,
            std_ranges_stride_view_std_ranges_ref_view_std_vector_int_____Iterator_false_,
            __base
        )
            as *mut std_ranges_stride_view_std_ranges_ref_view_std_vector_int_____Iterator_false_)
    }
}
impl std_ranges_stride_view_std_ranges_ref_view_std_vector_int_____Iterator_false_ {
    unsafe fn _S_iter_concept() -> RandomAccessIteratorTag {
        {
            return RandomAccessIteratorTag;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn constructor_2(this: *mut Self) {
        (&raw mut (*this).__base).write(<std_ranges_stride_view_std_ranges_ref_view_std_vector_int______iter_cat_false_ >::default() );
        (&raw mut (*this)._M_current).write(RandomAccessIterator::default());
        (&raw mut (*this)._M_end).write(RandomAccessIterator::default());
        (&raw mut (*this)._M_stride).write(0_i64);
        (&raw mut (*this)._M_missing).write(0_i64);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = (this.as_ptr() as *const std_ranges_stride_view_std_ranges_ref_view_std_vector_int_____Iterator_false_ );
        return LvalueRef::bind(
            &mut (*((Indirection::indirection((&(*this)._M_current).bind_lvalue_const())).as_ptr()
                as *mut i32)),
        );
    }
}
impl IteratorTraits
    for std_ranges_stride_view_std_ranges_ref_view_std_vector_int_____Iterator_false_
{
    type DifferenceType = i64;
    type ValueType = i32;
    type Pointer = ();
    type Reference = LvalueRef<i32>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_stride_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ { pub __base : std_ranges_view_interface_std_ranges_stride_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____ , _M_base : std_ranges_ref_view_std_vector_int__std_allocator_int___ , _M_stride : i64 , }
impl Upcast<std_ranges_view_interface_std_ranges_stride_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____> for std_ranges_stride_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ { unsafe fn upcast(__p: *mut std_ranges_stride_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ ) -> *mut std_ranges_view_interface_std_ranges_stride_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____  { (base_ptr!(__p, __base) as *mut std_ranges_view_interface_std_ranges_stride_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____ ) } }
impl Downcast<std_ranges_stride_view_std_ranges_ref_view_std_vector_int__std_allocator_int____> for std_ranges_view_interface_std_ranges_stride_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____ { unsafe fn downcast(__p: *mut std_ranges_view_interface_std_ranges_stride_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____ ) -> *mut std_ranges_stride_view_std_ranges_ref_view_std_vector_int__std_allocator_int____  { (derived_ptr!(__p, std_ranges_stride_view_std_ranges_ref_view_std_vector_int__std_allocator_int____, __base) as *mut std_ranges_stride_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ ) } }
impl std_ranges_stride_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut base_: std_ranges_ref_view_std_vector_int__std_allocator_int___,
        mut stride_: i64,
    ) {
        (&raw mut (*this).__base).write(<std_ranges_view_interface_std_ranges_stride_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____ >::default() );
        (&raw mut (*this)._M_base).write(base_);
        (&raw mut (*this)._M_stride).write(stride_);
        let mut __do_while = true;
        'loop_: while __do_while || (false) {
            __do_while = false;
            {}
        }
    }
    pub unsafe fn begin_6(
        this: LvalueRef<Const<Self>>,
    ) -> std_ranges_stride_view_std_ranges_ref_view_std_vector_int_____Iterator_true_ {
        let this = (this.as_ptr() as *const std_ranges_stride_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ );
        {
            temporary!(__tmp_71: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            return {
                let mut __v: std_ranges_stride_view_std_ranges_ref_view_std_vector_int_____Iterator_true_  = ZeroInitialization::zero_init();
                std_ranges_stride_view_std_ranges_ref_view_std_vector_int_____Iterator_true_::constructor_1(&raw mut __v, this , ParameterObject::bind(temporary!(__tmp_71, std_ranges___access__Begin :: operator_call_2_const_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_121)) ) , &raw mut __tmp_71 , LvalueRef ::bind ( & ( * this ) . _M_base ) , ) )) , 0_i64 ) ;
                __v
            };
        };
    }
    pub unsafe fn end_8(
        this: LvalueRef<Const<Self>>,
    ) -> std_ranges_stride_view_std_ranges_ref_view_std_vector_int_____Iterator_true_ {
        let this = (this.as_ptr() as *const std_ranges_stride_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ );
        {
            let mut missing_ : i64 = ( ( ( ( ( ( * this ) . _M_stride ) - ( ( ( std_ranges___distance_fn :: operator_call_3_const_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut distance_134)) ) , LvalueRef ::bind ( & ( * this ) . _M_base ) , ) ) % ( ( * this ) . _M_stride ) ) ) ) ) ) % ( ( * this ) . _M_stride ) ) ;
            {
                temporary!(__tmp_72: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                return {
                    let mut __v: std_ranges_stride_view_std_ranges_ref_view_std_vector_int_____Iterator_true_  = ZeroInitialization::zero_init();
                    std_ranges_stride_view_std_ranges_ref_view_std_vector_int_____Iterator_true_::constructor_1(&raw mut __v, this , ParameterObject::bind(temporary!(__tmp_72, std_ranges___access__End :: operator_call_2_const_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_122)) ) , &raw mut __tmp_72 , LvalueRef ::bind ( & ( * this ) . _M_base ) , ) )) , missing_ ) ;
                    __v
                };
            };
        }
        panic!("ub: non-void function does not return a value")
    }
}
pub static mut _S_arity_230: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 2 });
pub static mut _S_has_simple_extra_args_231: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views__Stride {
    pub __base: std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Stride_,
}
impl Upcast<std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Stride_>
    for std_ranges_views__Stride
{
    unsafe fn upcast(
        __p: *mut std_ranges_views__Stride,
    ) -> *mut std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Stride_ {
        (base_ptr!(__p, __base)
            as *mut std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Stride_)
    }
}
impl Downcast<std_ranges_views__Stride>
    for std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Stride_
{
    unsafe fn downcast(
        __p: *mut std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Stride_,
    ) -> *mut std_ranges_views__Stride {
        (derived_ptr!(__p, std_ranges_views__Stride, __base) as *mut std_ranges_views__Stride)
    }
}
impl std_ranges_views__Stride {
    pub unsafe fn operator_call_1_class_std_vector_int__ref_long(
        this: LvalueRef<Const<Self>>,
        r_: LvalueRef<CxxVector<i32>>,
        mut n_: i64,
    ) -> std_ranges_stride_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ {
        let this = (this.as_ptr() as *const std_ranges_views__Stride);
        let r_ = (r_.as_ptr() as *mut CxxVector<i32>);
        return {
            let mut __v: std_ranges_stride_view_std_ranges_ref_view_std_vector_int__std_allocator_int____  = ZeroInitialization::zero_init();
            std_ranges_stride_view_std_ranges_ref_view_std_vector_int__std_allocator_int____::constructor_1(&raw mut __v, { let mut __v: std_ranges_ref_view_std_vector_int__std_allocator_int___  = ZeroInitialization::zero_init(); std_ranges_ref_view_std_vector_int__std_allocator_int___::constructor_1_1(&raw mut __v, LvalueRef::bind(r_ )) ;
__v } , n_ ) ;
            __v
        };
    }
}
pub static mut stride_232: std::cell::LazyCell<std_ranges_views__Stride> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__Stride>::default() });
pub unsafe fn __cartesian_common_arg_end_233(
    __return: *mut RandomAccessIterator<i32>,
    r_: LvalueRef<Const<std_ranges_ref_view_std_vector_int__std_allocator_int___>>,
) {
    let r_ = (r_.as_ptr() as *const std_ranges_ref_view_std_vector_int__std_allocator_int___);
    {
        std_ranges___access__End :: operator_call_2_const_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_122)) ) , __return , LvalueRef ::bind ( r_ ) , ) ;
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn operator_cmp_234(
    x_: LvalueRef<Const<std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_false_ >>,
    y_: LvalueRef<Const<std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_false_ >>,
) -> libcc2rs::StrongOrdering {
    let x_ = (x_.as_ptr() as *const std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_false_ );
    let y_ = (y_.as_ptr() as *const std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_false_ );
    return ({
        let _a: *const std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____  = & ( * x_ ) . _M_current ;
        let _b: *const std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____  = & ( * y_ ) . _M_current ;
        operator_cmp_113(LvalueRef::bind(_a), LvalueRef::bind(_b))
    });
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(
    Clone, VaArg, CppRecord, Destructible, TriviallyDestructible, CopyAssignable, MoveAssignable,
)]
pub struct std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_false_ { _M_parent : *mut std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ , _M_current : std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ , }
impl std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_false_ { unsafe fn _S_iter_concept ( ) -> RandomAccessIteratorTag { { return RandomAccessIteratorTag ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn constructor_2(this: *mut Self, ) { (&raw mut (*this)._M_parent).write(std::ptr::null_mut() ); std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____::constructor_1_1(&raw mut (*this)._M_current) ;
} }
impl IteratorTraits for std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_false_ { type DifferenceType = i64 ; type ValueType = std_tuple_int__char_ ; type Pointer = () ; type Reference = std_tuple_int_ref__char_ref_ ; type IteratorCategory = InputIteratorTag ; }
pub unsafe fn operator_eq_235(
    x_: LvalueRef<Const<std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ >>,
    y_: LvalueRef<Const<std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ >>,
) -> bool {
    let x_ = (x_.as_ptr() as *const std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ );
    let y_ = (y_.as_ptr() as *const std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ );
    return ({
        let _a: *const std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____  = & ( * x_ ) . _M_current ;
        let _b: *const std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____  = & ( * y_ ) . _M_current ;
        operator_eq_105(LvalueRef::bind(_a), LvalueRef::bind(_b))
    });
}
pub unsafe fn operator_cmp_236(
    x_: LvalueRef<Const<std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ >>,
    y_: LvalueRef<Const<std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ >>,
) -> libcc2rs::StrongOrdering {
    let x_ = (x_.as_ptr() as *const std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ );
    let y_ = (y_.as_ptr() as *const std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ );
    return ({
        let _a: *const std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____  = & ( * x_ ) . _M_current ;
        let _b: *const std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____  = & ( * y_ ) . _M_current ;
        operator_cmp_113(LvalueRef::bind(_a), LvalueRef::bind(_b))
    });
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(
    Clone, VaArg, CppRecord, Destructible, TriviallyDestructible, CopyAssignable, MoveAssignable,
)]
pub struct std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ { _M_parent : *const std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ , _M_current : std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ , }
impl std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ { unsafe fn constructor_1(this: *mut Self, parent_: LvalueRef<Const<std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ >>, mut current_: std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ , ) { let parent_ = (parent_.as_ptr() as *const std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ ); (&raw mut (*this)._M_parent).write((parent_ ) ); (&raw mut (*this)._M_current).write(current_ .clone() ); } unsafe fn _S_iter_concept ( ) -> RandomAccessIteratorTag { { return RandomAccessIteratorTag ;
} panic!("ub: non-void function does not return a value") } pub unsafe fn constructor_2(this: *mut Self, ) { (&raw mut (*this)._M_parent).write(std::ptr::null() ); std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____::constructor_1_1(&raw mut (*this)._M_current) ;
} pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> std_tuple_int_ref__char_ref_ { let this = (this.as_ptr() as *const std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ ); let mut f_ : FnPtr<Generic> = lambda! ( Generic , { } , | i_: LvalueRef<Const<RandomAccessIterator<i32> >>, | -> LvalueRef<i32 > { let i_ = (i_.as_ptr() as *const RandomAccessIterator<i32> ); return LvalueRef ::bind ( & mut ( * ((Indirection::indirection((i_ ).bind_lvalue_const())).as_ptr() as *mut i32 ) ) ) ;
} , | i_: LvalueRef<Const<RandomAccessIterator<libc::c_char> >>, | -> LvalueRef<libc::c_char > { let i_ = (i_.as_ptr() as *const RandomAccessIterator<libc::c_char> ); return LvalueRef ::bind ( & mut ( * ((Indirection::indirection((i_ ).bind_lvalue_const())).as_ptr() as *mut libc::c_char ) ) ) ;
} ) ;
;
;
return __tuple_transform_178 ( LvalueRef ::bind ( & mut f_ ) , LvalueRef ::bind ( & ( * this ) . _M_current ) , ) ;
} pub unsafe fn operator_inc_6 ( this: LvalueRef<Self> , ) -> LvalueRef<std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ > { let this = (this.as_ptr() as *mut std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ ); std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_::_M_next_14_1 ( LvalueRef::bind(this ) , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} unsafe fn _M_next_14_1 ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ ); let it_ : *mut RandomAccessIterator<libc::c_char> = ((get_59 ( LvalueRef ::bind ( & mut ( * this ) . _M_current ) , ) ).as_ptr() as *mut RandomAccessIterator<libc::c_char> ) ;
;
;
PrefixIncrement::prefix_increment((it_ ).bind_lvalue()).as_ptr() ;
{ if { temporary!(__tmp_73: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());Cpp17EqualityComparable::is_equal((it_ ).bind_lvalue_const(), (temporary!(__tmp_73, std_ranges___access__End :: operator_call_2_const_class_std_ranges_ref_view_class_std_vector_char____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_122)) ) , &raw mut __tmp_73 , LvalueRef ::bind ( ((get_61 ( LvalueRef ::bind ( & ( * ( * this ) . _M_parent ) . _M_bases ) , ) ).as_ptr() as *const std_ranges_ref_view_std_vector_char__std_allocator_char___ ) ) , ) )).bind_lvalue_const()) } { { temporary!(__tmp_74: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());MoveAssignable::move_assign((it_ ).bind_lvalue(), (temporary!(__tmp_74, std_ranges___access__Begin :: operator_call_2_const_class_std_ranges_ref_view_class_std_vector_char____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_121)) ) , &raw mut __tmp_74 , LvalueRef ::bind ( ((get_61 ( LvalueRef ::bind ( & ( * ( * this ) . _M_parent ) . _M_bases ) , ) ).as_ptr() as *const std_ranges_ref_view_std_vector_char__std_allocator_char___ ) ) , ) )).bind_rvalue()).as_ptr() } ;
std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_::_M_next_14_0 ( LvalueRef::bind(this ) , ) ;
} } } unsafe fn _M_next_14_0 ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ ); let it_ : *mut RandomAccessIterator<i32> = ((get_58 ( LvalueRef ::bind ( & mut ( * this ) . _M_current ) , ) ).as_ptr() as *mut RandomAccessIterator<i32> ) ;
;
;
PrefixIncrement::prefix_increment((it_ ).bind_lvalue()).as_ptr() ;
{ } } }
impl IteratorTraits for std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ { type DifferenceType = i64 ; type ValueType = std_tuple_int__char_ ; type Pointer = () ; type Reference = std_tuple_int_ref__char_ref_ ; type IteratorCategory = InputIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Copy,
    Clone,
    VaArg,
    CppRecord,
    Destructible,
    TriviallyDestructible,
    CopyAssignable,
    MoveAssignable,
)]
pub struct std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ { pub __base : std_ranges_view_interface_std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char_____ , _M_bases : std_tuple_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ , }
impl Upcast<std_ranges_view_interface_std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char_____> for std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ { unsafe fn upcast(__p: *mut std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ ) -> *mut std_ranges_view_interface_std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char_____  { (base_ptr!(__p, __base) as *mut std_ranges_view_interface_std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char_____ ) } }
impl Downcast<std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____> for std_ranges_view_interface_std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char_____ { unsafe fn downcast(__p: *mut std_ranges_view_interface_std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char_____ ) -> *mut std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____  { (derived_ptr!(__p, std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____, __base) as *mut std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ ) } }
impl std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ { unsafe fn _S_difference_type ( ) -> i64 { return 0_i64 ;
} pub unsafe fn constructor_2(this: *mut Self, mut first_: std_ranges_ref_view_std_vector_int__std_allocator_int___ , mut rest_: std_ranges_ref_view_std_vector_char__std_allocator_char___ , ) { (&raw mut (*this).__base).write(<std_ranges_view_interface_std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char_____ >::default() ); std_tuple_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____::constructor_3_1(&raw mut (*this)._M_bases, RvalueRef::bind(& mut first_ ), RvalueRef::bind(& mut rest_ )) ;
} pub unsafe fn begin_5 ( this: LvalueRef<Const<Self>> , ) -> std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ { let this = (this.as_ptr() as *const std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ ); return { let mut __v: std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_  = ZeroInitialization::zero_init(); std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_::constructor_1(&raw mut __v, LvalueRef::bind(& ( * this ) ), __tuple_transform_174 ( LvalueRef ::bind ( & (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_121)) ) , LvalueRef ::bind ( & ( * this ) . _M_bases ) , ) ) ;
__v } ;
} pub unsafe fn end_7 ( this: LvalueRef<Const<Self>> , ) -> std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ { let this = (this.as_ptr() as *const std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ ); let mut its_ : std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ = lambda! ( Generic , { let this_ : *const std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ = this ;
} , | mut _a0 : std_integer_sequence_unsigned_long__0_ , | -> std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ { ;
;
let mut empty_tail_ : bool = std_ranges___access__Empty :: operator_call_2_const_class_std_ranges_ref_view_class_std_vector_char____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut empty_124)) ) , LvalueRef ::bind ( ((get_61 ( LvalueRef ::bind ( & ( * this_ ) . _M_bases ) , ) ).as_ptr() as *const std_ranges_ref_view_std_vector_char__std_allocator_char___ ) ) , ) ;
;
;
let first_ : *const std_ranges_ref_view_std_vector_int__std_allocator_int___ = ((get_60 ( LvalueRef ::bind ( & ( * this_ ) . _M_bases ) , ) ).as_ptr() as *const std_ranges_ref_view_std_vector_int__std_allocator_int___ ) ;
;
;
return { temporary!(__tmp_75: RandomAccessIterator<i32> = ZeroInitialization::zero_init());temporary!(__tmp_76: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());{ let mut __v: std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____  = ZeroInitialization::zero_init(); std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____::constructor_3_2(&raw mut __v, RvalueRef::bind(temporary!(__tmp_75, if empty_tail_ { std_ranges___access__Begin :: operator_call_2_const_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_121)) ) , &raw mut __tmp_75 , LvalueRef ::bind ( first_ ) , ) ;
} else { __cartesian_common_arg_end_233 ( &raw mut __tmp_75 , LvalueRef ::bind ( first_ ) , ) ;
} ) ), RvalueRef::bind(temporary!(__tmp_76, std_ranges___access__Begin :: operator_call_2_const_class_std_ranges_ref_view_class_std_vector_char____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_121)) ) , &raw mut __tmp_76 , LvalueRef ::bind ( ((get_61 ( LvalueRef ::bind ( & ( * this_ ) . _M_bases ) , ) ).as_ptr() as *const std_ranges_ref_view_std_vector_char__std_allocator_char___ ) ) , ) ) )) ;
__v } } ;
} ) .spec::<fn(std_integer_sequence_unsigned_long__0_ ,) -> std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ >(0) .call ( <std_integer_sequence_unsigned_long__0_ >::default() , ) ;
;
;
return { let mut __v: std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_  = ZeroInitialization::zero_init(); std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_::constructor_1(&raw mut __v, LvalueRef::bind(& ( * this ) ), its_ .clone() ) ;
__v } ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views__CartesianProduct {
    __empty: u8,
}
impl std_ranges_views__CartesianProduct {
    pub unsafe fn operator_call_1_class_std_vector_int__ref_class_std_vector_char__ref ( this: LvalueRef<Const<Self>> , ts__0: LvalueRef<CxxVector<i32> >, ts__1: LvalueRef<CxxVector<libc::c_char> >, ) -> std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____{
        let this = (this.as_ptr() as *const std_ranges_views__CartesianProduct);
        let ts__0 = (ts__0.as_ptr() as *mut CxxVector<i32>);
        let ts__1 = (ts__1.as_ptr() as *mut CxxVector<libc::c_char>);
        {
            return {
                let mut __v: std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____  = ZeroInitialization::zero_init();
                std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____::constructor_2(&raw mut __v, { let mut __v: std_ranges_ref_view_std_vector_int__std_allocator_int___  = ZeroInitialization::zero_init(); std_ranges_ref_view_std_vector_int__std_allocator_int___::constructor_1_1(&raw mut __v, LvalueRef::bind(ts__0 )) ;
__v } , { let mut __v: std_ranges_ref_view_std_vector_char__std_allocator_char___  = ZeroInitialization::zero_init(); std_ranges_ref_view_std_vector_char__std_allocator_char___::constructor_1_1(&raw mut __v, LvalueRef::bind(ts__1 )) ;
__v } ) ;
                __v
            };
        }
        panic!("ub: non-void function does not return a value")
    }
}
pub static mut cartesian_product_237: std::cell::LazyCell<std_ranges_views__CartesianProduct> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__CartesianProduct>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_as_rvalue_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ { pub __base : std_ranges_view_interface_std_ranges_as_rvalue_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____ , pub _M_base : std_ranges_ref_view_std_vector_int__std_allocator_int___ , }
impl Upcast<std_ranges_view_interface_std_ranges_as_rvalue_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____> for std_ranges_as_rvalue_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ { unsafe fn upcast(__p: *mut std_ranges_as_rvalue_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ ) -> *mut std_ranges_view_interface_std_ranges_as_rvalue_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____  { (base_ptr!(__p, __base) as *mut std_ranges_view_interface_std_ranges_as_rvalue_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____ ) } }
impl Downcast<std_ranges_as_rvalue_view_std_ranges_ref_view_std_vector_int__std_allocator_int____> for std_ranges_view_interface_std_ranges_as_rvalue_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____ { unsafe fn downcast(__p: *mut std_ranges_view_interface_std_ranges_as_rvalue_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____ ) -> *mut std_ranges_as_rvalue_view_std_ranges_ref_view_std_vector_int__std_allocator_int____  { (derived_ptr!(__p, std_ranges_as_rvalue_view_std_ranges_ref_view_std_vector_int__std_allocator_int____, __base) as *mut std_ranges_as_rvalue_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ ) } }
impl std_ranges_as_rvalue_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut base_: std_ranges_ref_view_std_vector_int__std_allocator_int___,
    ) {
        (&raw mut (*this).__base).write(<std_ranges_view_interface_std_ranges_as_rvalue_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____ >::default() );
        (&raw mut (*this)._M_base).write(base_);
    }
    pub unsafe fn begin_6(
        this: LvalueRef<Const<Self>>,
    ) -> std_move_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____
    {
        let this = (this.as_ptr() as *const std_ranges_as_rvalue_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ );
        {
            temporary!(__tmp_77: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            return {
                let mut __v: std_move_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  = ZeroInitialization::zero_init();
                std_move_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_77, std_ranges___access__Begin :: operator_call_2_const_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_121)) ) , &raw mut __tmp_77 , LvalueRef ::bind ( & ( * this ) . _M_base ) , ) )) ) ;
                __v
            };
        };
    }
    pub unsafe fn end_8(
        this: LvalueRef<Const<Self>>,
    ) -> std_move_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____
    {
        let this = (this.as_ptr() as *const std_ranges_as_rvalue_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ );
        {
            {
                temporary!(__tmp_78: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                return {
                    let mut __v: std_move_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  = ZeroInitialization::zero_init();
                    std_move_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_78, std_ranges___access__End :: operator_call_2_const_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_122)) ) , &raw mut __tmp_78 , LvalueRef ::bind ( & ( * this ) . _M_base ) , ) )) ) ;
                    __v
                };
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
pub struct std_ranges_views__AsRvalue {
    pub __base: std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__AsRvalue_,
}
impl Upcast<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__AsRvalue_>
    for std_ranges_views__AsRvalue
{
    unsafe fn upcast(
        __p: *mut std_ranges_views__AsRvalue,
    ) -> *mut std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__AsRvalue_ {
        (base_ptr!(__p, __base)
            as *mut std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__AsRvalue_)
    }
}
impl Downcast<std_ranges_views__AsRvalue>
    for std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__AsRvalue_
{
    unsafe fn downcast(
        __p: *mut std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__AsRvalue_,
    ) -> *mut std_ranges_views__AsRvalue {
        (derived_ptr!(__p, std_ranges_views__AsRvalue, __base) as *mut std_ranges_views__AsRvalue)
    }
}
impl std_ranges_views__AsRvalue {
    pub unsafe fn operator_call_1_class_std_vector_int__ref(
        this: LvalueRef<Const<Self>>,
        r_: LvalueRef<CxxVector<i32>>,
    ) -> std_ranges_as_rvalue_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ {
        let this = (this.as_ptr() as *const std_ranges_views__AsRvalue);
        let r_ = (r_.as_ptr() as *mut CxxVector<i32>);
        {
            return {
                let mut __v: std_ranges_as_rvalue_view_std_ranges_ref_view_std_vector_int__std_allocator_int____  = ZeroInitialization::zero_init();
                std_ranges_as_rvalue_view_std_ranges_ref_view_std_vector_int__std_allocator_int____::constructor_2(&raw mut __v, { let mut __v: std_ranges_ref_view_std_vector_int__std_allocator_int___  = ZeroInitialization::zero_init(); std_ranges_ref_view_std_vector_int__std_allocator_int___::constructor_1_1(&raw mut __v, LvalueRef::bind(r_ )) ;
__v } ) ;
                __v
            };
        }
        panic!("ub: non-void function does not return a value")
    }
}
pub static mut as_rvalue_238: std::cell::LazyCell<std_ranges_views__AsRvalue> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__AsRvalue>::default() });
pub unsafe fn operator_eq_239(
    x_: LvalueRef<
        Const<std_ranges_enumerate_view_std_ranges_ref_view_std_vector_int_____Iterator_true_>,
    >,
    y_: LvalueRef<
        Const<std_ranges_enumerate_view_std_ranges_ref_view_std_vector_int_____Iterator_true_>,
    >,
) -> bool {
    let x_ = (x_.as_ptr()
        as *const std_ranges_enumerate_view_std_ranges_ref_view_std_vector_int_____Iterator_true_);
    let y_ = (y_.as_ptr()
        as *const std_ranges_enumerate_view_std_ranges_ref_view_std_vector_int_____Iterator_true_);
    return (((*x_)._M_pos) == ((*y_)._M_pos));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_enumerate_view_std_ranges_ref_view_std_vector_int_____Iterator_true_ {
    _M_current: RandomAccessIterator<i32>,
    _M_pos: i64,
}
impl std_ranges_enumerate_view_std_ranges_ref_view_std_vector_int_____Iterator_true_ {
    unsafe fn _S_iter_concept() -> RandomAccessIteratorTag {
        {
            return RandomAccessIteratorTag;
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn constructor_1(
        this: *mut Self,
        current_: ParameterObject<RandomAccessIterator<i32>>,
        mut pos_: i64,
    ) {
        let current_ = (current_.as_ptr() as *mut RandomAccessIterator<i32>);
        Constructor::construct((&raw mut (*this)._M_current), ((current_).bind_rvalue(),));
        (&raw mut (*this)._M_pos).write(pos_);
    }
    pub unsafe fn constructor_2(this: *mut Self) {
        (&raw mut (*this)._M_current).write(RandomAccessIterator::default());
        (&raw mut (*this)._M_pos).write(0_i64);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> std_tuple_long__int_ref_ {
        let this = (this.as_ptr() as *const std_ranges_enumerate_view_std_ranges_ref_view_std_vector_int_____Iterator_true_ );
        return {
            let mut __v: std_tuple_long__int_ref_ = ZeroInitialization::zero_init();
            std_tuple_long__int_ref_::constructor_2_1(
                &raw mut __v,
                LvalueRef::bind(&(*this)._M_pos),
                LvalueRef::bind(
                    &mut (*((Indirection::indirection((&(*this)._M_current).bind_lvalue_const()))
                        .as_ptr() as *mut i32)),
                ),
            );
            __v
        };
    }
    pub unsafe fn operator_inc_9(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_ranges_enumerate_view_std_ranges_ref_view_std_vector_int_____Iterator_true_>
    {
        let this = (this.as_ptr() as *mut std_ranges_enumerate_view_std_ranges_ref_view_std_vector_int_____Iterator_true_ );
        PrefixIncrement::prefix_increment((&mut (*this)._M_current).bind_lvalue()).as_ptr();
        (*this)._M_pos.prefix_inc();
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits
    for std_ranges_enumerate_view_std_ranges_ref_view_std_vector_int_____Iterator_true_
{
    type DifferenceType = i64;
    type ValueType = ();
    type Pointer = ();
    type Reference = ();
    type IteratorCategory = OutputIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ranges_enumerate_view_std_ranges_ref_view_std_vector_int_____Iterator_false_ {
    _M_current: RandomAccessIterator<i32>,
    _M_pos: i64,
}
impl std_ranges_enumerate_view_std_ranges_ref_view_std_vector_int_____Iterator_false_ {
    unsafe fn _S_iter_concept() -> RandomAccessIteratorTag {
        {
            return RandomAccessIteratorTag;
        }
        panic!("ub: non-void function does not return a value")
    }
    pub unsafe fn constructor_2(this: *mut Self) {
        (&raw mut (*this)._M_current).write(RandomAccessIterator::default());
        (&raw mut (*this)._M_pos).write(0_i64);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> std_tuple_long__int_ref_ {
        let this = (this.as_ptr() as *const std_ranges_enumerate_view_std_ranges_ref_view_std_vector_int_____Iterator_false_ );
        return {
            let mut __v: std_tuple_long__int_ref_ = ZeroInitialization::zero_init();
            std_tuple_long__int_ref_::constructor_2_1(
                &raw mut __v,
                LvalueRef::bind(&(*this)._M_pos),
                LvalueRef::bind(
                    &mut (*((Indirection::indirection((&(*this)._M_current).bind_lvalue_const()))
                        .as_ptr() as *mut i32)),
                ),
            );
            __v
        };
    }
}
impl IteratorTraits
    for std_ranges_enumerate_view_std_ranges_ref_view_std_vector_int_____Iterator_false_
{
    type DifferenceType = i64;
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
pub struct std_ranges_enumerate_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ { pub __base : std_ranges_view_interface_std_ranges_enumerate_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____ , pub _M_base : std_ranges_ref_view_std_vector_int__std_allocator_int___ , }
impl Upcast<std_ranges_view_interface_std_ranges_enumerate_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____> for std_ranges_enumerate_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ { unsafe fn upcast(__p: *mut std_ranges_enumerate_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ ) -> *mut std_ranges_view_interface_std_ranges_enumerate_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____  { (base_ptr!(__p, __base) as *mut std_ranges_view_interface_std_ranges_enumerate_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____ ) } }
impl Downcast<std_ranges_enumerate_view_std_ranges_ref_view_std_vector_int__std_allocator_int____> for std_ranges_view_interface_std_ranges_enumerate_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____ { unsafe fn downcast(__p: *mut std_ranges_view_interface_std_ranges_enumerate_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____ ) -> *mut std_ranges_enumerate_view_std_ranges_ref_view_std_vector_int__std_allocator_int____  { (derived_ptr!(__p, std_ranges_enumerate_view_std_ranges_ref_view_std_vector_int__std_allocator_int____, __base) as *mut std_ranges_enumerate_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ ) } }
impl std_ranges_enumerate_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut base_: std_ranges_ref_view_std_vector_int__std_allocator_int___,
    ) {
        (&raw mut (*this).__base).write(<std_ranges_view_interface_std_ranges_enumerate_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____ >::default() );
        (&raw mut (*this)._M_base).write(base_);
    }
    pub unsafe fn begin_4(
        this: LvalueRef<Const<Self>>,
    ) -> std_ranges_enumerate_view_std_ranges_ref_view_std_vector_int_____Iterator_true_ {
        let this = (this.as_ptr() as *const std_ranges_enumerate_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ );
        {
            temporary!(__tmp_79: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            return {
                let mut __v: std_ranges_enumerate_view_std_ranges_ref_view_std_vector_int_____Iterator_true_  = ZeroInitialization::zero_init();
                std_ranges_enumerate_view_std_ranges_ref_view_std_vector_int_____Iterator_true_::constructor_1(&raw mut __v, ParameterObject::bind(temporary!(__tmp_79, std_ranges___access__Begin :: operator_call_2_const_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut begin_121)) ) , &raw mut __tmp_79 , LvalueRef ::bind ( & ( * this ) . _M_base ) , ) )) , 0_i64 ) ;
                __v
            };
        };
    }
    pub unsafe fn end_6(
        this: LvalueRef<Const<Self>>,
    ) -> std_ranges_enumerate_view_std_ranges_ref_view_std_vector_int_____Iterator_true_ {
        let this = (this.as_ptr() as *const std_ranges_enumerate_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ );
        {
            {
                temporary!(__tmp_80: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                return {
                    let mut __v: std_ranges_enumerate_view_std_ranges_ref_view_std_vector_int_____Iterator_true_  = ZeroInitialization::zero_init();
                    std_ranges_enumerate_view_std_ranges_ref_view_std_vector_int_____Iterator_true_::constructor_1(&raw mut __v, ParameterObject::bind(temporary!(__tmp_80, std_ranges___access__End :: operator_call_2_const_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut end_122)) ) , &raw mut __tmp_80 , LvalueRef ::bind ( & ( * this ) . _M_base ) , ) )) , std_ranges___distance_fn :: operator_call_3_const_class_std_ranges_ref_view_class_std_vector_int____ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut distance_134)) ) , LvalueRef ::bind ( & ( * this ) . _M_base ) , ) ) ;
                    __v
                };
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
pub struct std_ranges_views__Enumerate {
    pub __base: std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__Enumerate_,
}
impl Upcast<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__Enumerate_>
    for std_ranges_views__Enumerate
{
    unsafe fn upcast(
        __p: *mut std_ranges_views__Enumerate,
    ) -> *mut std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__Enumerate_ {
        (base_ptr!(__p, __base)
            as *mut std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__Enumerate_)
    }
}
impl Downcast<std_ranges_views__Enumerate>
    for std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__Enumerate_
{
    unsafe fn downcast(
        __p: *mut std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__Enumerate_,
    ) -> *mut std_ranges_views__Enumerate {
        (derived_ptr!(__p, std_ranges_views__Enumerate, __base) as *mut std_ranges_views__Enumerate)
    }
}
impl std_ranges_views__Enumerate {
    pub unsafe fn operator_call_1_class_std_vector_int__ref(
        this: LvalueRef<Const<Self>>,
        r_: LvalueRef<CxxVector<i32>>,
    ) -> std_ranges_enumerate_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ {
        let this = (this.as_ptr() as *const std_ranges_views__Enumerate);
        let r_ = (r_.as_ptr() as *mut CxxVector<i32>);
        return {
            let mut __v: std_ranges_enumerate_view_std_ranges_ref_view_std_vector_int__std_allocator_int____  = ZeroInitialization::zero_init();
            std_ranges_enumerate_view_std_ranges_ref_view_std_vector_int__std_allocator_int____::constructor_2(&raw mut __v, { let mut __v: std_ranges_ref_view_std_vector_int__std_allocator_int___  = ZeroInitialization::zero_init(); std_ranges_ref_view_std_vector_int__std_allocator_int___::constructor_1_1(&raw mut __v, LvalueRef::bind(r_ )) ;
__v } ) ;
            __v
        };
    }
}
pub static mut enumerate_240: std::cell::LazyCell<std_ranges_views__Enumerate> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__Enumerate>::default() });
pub static mut __is_ref_view_241: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ranges_views__AsConst {
    pub __base: std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__AsConst_,
}
impl Upcast<std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__AsConst_>
    for std_ranges_views__AsConst
{
    unsafe fn upcast(
        __p: *mut std_ranges_views__AsConst,
    ) -> *mut std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__AsConst_ {
        (base_ptr!(__p, __base)
            as *mut std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__AsConst_)
    }
}
impl Downcast<std_ranges_views__AsConst>
    for std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__AsConst_
{
    unsafe fn downcast(
        __p: *mut std_ranges_views___adaptor__RangeAdaptorClosure_std_ranges_views__AsConst_,
    ) -> *mut std_ranges_views__AsConst {
        (derived_ptr!(__p, std_ranges_views__AsConst, __base) as *mut std_ranges_views__AsConst)
    }
}
impl std_ranges_views__AsConst {
    pub unsafe fn operator_call_1_class_std_vector_int__ref(
        this: LvalueRef<Const<Self>>,
        r_: LvalueRef<CxxVector<i32>>,
    ) -> std_ranges_ref_view_const_std_vector_int__std_allocator_int___ {
        let this = (this.as_ptr() as *const std_ranges_views__AsConst);
        let r_ = (r_.as_ptr() as *mut CxxVector<i32>);
        {
            {
                {
                    {
                        {
                            return {
                                let mut __v: std_ranges_ref_view_const_std_vector_int__std_allocator_int___  = ZeroInitialization::zero_init();
                                std_ranges_ref_view_const_std_vector_int__std_allocator_int___::constructor_1_1(&raw mut __v, LvalueRef::bind(r_ )) ;
                                __v
                            };
                        }
                    }
                }
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
pub static mut as_const_242: std::cell::LazyCell<std_ranges_views__AsConst> =
    std::cell::LazyCell::new(|| unsafe { <std_ranges_views__AsConst>::default() });
pub static mut a_243: std::cell::LazyCell<CxxVector<i32>> = std::cell::LazyCell::new(|| unsafe {
    {
        let __static: CxxVector<i32> = {
            let mut __v: CxxVector<i32> = ZeroInitialization::zero_init();
            Constructor::construct(
                (&raw mut __v),
                (
                    (&mut (CxxInitializerList::new((&mut ([1, 2, 3, 4, 5]) as *const i32), 5)))
                        .bind_parameter_object(),
                ),
            );
            __v
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                std::cell::LazyCell::force_mut(&mut *&raw mut a_243),
            ))
        });
        __static
    }
});
pub static mut b_244: std::cell::LazyCell<CxxVector<libc::c_char>> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: CxxVector<libc::c_char> = {
                let mut __v: CxxVector<libc::c_char> = ZeroInitialization::zero_init();
                Constructor::construct(
                    (&raw mut __v),
                    ((&mut (CxxInitializerList::new(
                        (&mut ([
                            ('a' as libc::c_char),
                            ('b' as libc::c_char),
                            ('c' as libc::c_char),
                        ]) as *const libc::c_char),
                        3,
                    )))
                        .bind_parameter_object(),),
                );
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    std::cell::LazyCell::force_mut(&mut *&raw mut b_244),
                ))
            });
            __static
        }
    });
pub unsafe fn test_zip_245() {
    {
        temporary!(__tmp_81: std_ranges_zip_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ = ZeroInitialization::zero_init());
        let __range1 : *mut std_ranges_zip_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ = temporary!(__tmp_81 = std_ranges_views__Zip :: operator_call_1_class_std_vector_int__ref_class_std_vector_char__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut zip_189)) ) , LvalueRef ::bind ( & mut (*std::cell::LazyCell::force_mut(&mut *&raw mut a_243)) ) , LvalueRef ::bind ( & mut (*std::cell::LazyCell::force_mut(&mut *&raw mut b_244)) ) , ) ) ;
        let mut __begin1 : std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ = std_ranges_zip_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____::begin_4 ( LvalueRef::bind(&raw const ( * __range1 ) ) , ) ;
        let mut __end1 : std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ = std_ranges_zip_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____::end_6 ( LvalueRef::bind(&raw const ( * __range1 ) ) , ) ;
        'loop_: while !({
            let _x_: *const std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_  = & __begin1 ;
            operator_eq_184(LvalueRef::bind(_x_), LvalueRef::bind(&__end1))
        }) {
            'for_body: {
                let mut __decomp_246 : std_tuple_int_ref__char_ref_ = std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ :: operator_deref ( LvalueRef::bind(&raw const __begin1 ) , ) ;
                let x: *mut i32 =
                    ((get_66(RvalueRef::bind(&mut __decomp_246))).as_ptr() as *mut i32);
                let y: *mut libc::c_char =
                    ((get_67(RvalueRef::bind(&mut __decomp_246))).as_ptr() as *mut libc::c_char);
                {
                    {
                        (*libcc2rs::cout_unsafe()).put((*x));
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put((*y));
                    }
                };
            }
            std_ranges_zip_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ :: operator_inc_6 ( LvalueRef::bind(&raw mut __begin1 ) , ) ;
        }
    }
    {
        (*libcc2rs::cout_unsafe()).put_str(
            ::std::ffi::CStr::from_ptr((c"\n".as_ptr()) as *const libc::c_char).to_bytes(),
        );
    };
}
pub unsafe fn test_enumerate_247() {
    {
        temporary!(__tmp_82: std_ranges_enumerate_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ = ZeroInitialization::zero_init());
        let __range1 : *mut std_ranges_enumerate_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ = temporary!(__tmp_82 = std_ranges_views__Enumerate :: operator_call_1_class_std_vector_int__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut enumerate_240)) ) , LvalueRef ::bind ( & mut (*std::cell::LazyCell::force_mut(&mut *&raw mut a_243)) ) , ) ) ;
        let mut __begin1 : std_ranges_enumerate_view_std_ranges_ref_view_std_vector_int_____Iterator_true_ = std_ranges_enumerate_view_std_ranges_ref_view_std_vector_int__std_allocator_int____::begin_4 ( LvalueRef::bind(&raw const ( * __range1 ) ) , ) ;
        let mut __end1 : std_ranges_enumerate_view_std_ranges_ref_view_std_vector_int_____Iterator_true_ = std_ranges_enumerate_view_std_ranges_ref_view_std_vector_int__std_allocator_int____::end_6 ( LvalueRef::bind(&raw const ( * __range1 ) ) , ) ;
        'loop_: while !({
            let _x_: *const std_ranges_enumerate_view_std_ranges_ref_view_std_vector_int_____Iterator_true_  = & __begin1 ;
            operator_eq_239(LvalueRef::bind(_x_), LvalueRef::bind(&__end1))
        }) {
            'for_body: {
                let mut __decomp_248 : std_tuple_long__int_ref_ = std_ranges_enumerate_view_std_ranges_ref_view_std_vector_int_____Iterator_true_ :: operator_deref ( LvalueRef::bind(&raw const __begin1 ) , ) ;
                let i: *mut i64 =
                    ((get_68(RvalueRef::bind(&mut __decomp_248))).as_ptr() as *mut i64);
                let x: *mut i32 =
                    ((get_69(RvalueRef::bind(&mut __decomp_248))).as_ptr() as *mut i32);
                {
                    {
                        (*libcc2rs::cout_unsafe()).put((*i));
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put((*x));
                    }
                };
            }
            std_ranges_enumerate_view_std_ranges_ref_view_std_vector_int_____Iterator_true_ :: operator_inc_9 ( LvalueRef::bind(&raw mut __begin1 ) , ) ;
        }
    }
    {
        (*libcc2rs::cout_unsafe()).put_str(
            ::std::ffi::CStr::from_ptr((c"\n".as_ptr()) as *const libc::c_char).to_bytes(),
        );
    };
}
pub unsafe fn test_chunk_249() {
    {
        temporary!(__tmp_85: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_84: std_ranges_views___adaptor__Partial_std_ranges_views__Chunk__int_ = ZeroInitialization::zero_init());
        temporary!(__tmp_83: std_ranges_chunk_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ = ZeroInitialization::zero_init());
        let __range1 : *mut std_ranges_chunk_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ = temporary!(__tmp_83 = ( { let _r_: *mut CxxVector<i32>  = & mut (*std::cell::LazyCell::force_mut(&mut *&raw mut a_243)) ; temporary!(__tmp_84 = ( { temporary!(__tmp_85 = 2 ); std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Chunk_ :: operator_call_1_int ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut chunk_210)) . __base ) , RvalueRef ::bind ( & mut __tmp_85 ) , ) } ) ); operator_bitor_154 ( LvalueRef ::bind ( _r_ ) , RvalueRef ::bind ( & mut __tmp_84 ) , ) } ) ) ;
        let mut __begin1 : std_ranges_chunk_view_std_ranges_ref_view_std_vector_int_____Iterator_true_ = std_ranges_chunk_view_std_ranges_ref_view_std_vector_int__std_allocator_int____::begin_5 ( LvalueRef::bind(&raw const ( * __range1 ) ) , ) ;
        let mut __end1 : std_ranges_chunk_view_std_ranges_ref_view_std_vector_int_____Iterator_true_ = std_ranges_chunk_view_std_ranges_ref_view_std_vector_int__std_allocator_int____::end_7 ( LvalueRef::bind(&raw const ( * __range1 ) ) , ) ;
        'loop_: while !({
            let _x_: *const std_ranges_chunk_view_std_ranges_ref_view_std_vector_int_____Iterator_true_  = & __begin1 ;
            operator_eq_205(LvalueRef::bind(_x_), LvalueRef::bind(&__end1))
        }) {
            'for_body: {
                let mut c : std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ = std_ranges_chunk_view_std_ranges_ref_view_std_vector_int_____Iterator_true_ :: operator_deref ( LvalueRef::bind(&raw const __begin1 ) , ) ;
                {
                    object!(__begin2, (RandomAccessIterator<i32>), |__begin2| {
                        std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_::begin_8 ( LvalueRef::bind(&raw const c ) , __begin2 , )
                    });
                    object!(__end2, (RandomAccessIterator<i32>), |__end2| {
                        std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_::end ( LvalueRef::bind(&raw const c ) , __end2 , )
                    });
                    'loop_: for _ in Iterator::new(
                        (&mut __begin2).bind_lvalue(),
                        (&mut __end2).bind_lvalue_const(),
                    ) {
                        let mut x: i32 =
                            (*((Indirection::indirection((&mut __begin2).bind_lvalue_const()))
                                .as_ptr() as *mut i32));
                        {
                            (*libcc2rs::cout_unsafe()).put((x));
                        };
                    }
                }
                {
                    (*libcc2rs::cout_unsafe()).put_str(
                        ::std::ffi::CStr::from_ptr((c"|".as_ptr()) as *const libc::c_char)
                            .to_bytes(),
                    );
                };
            }
            std_ranges_chunk_view_std_ranges_ref_view_std_vector_int_____Iterator_true_ :: operator_inc_7 ( LvalueRef::bind(&raw mut __begin1 ) , ) ;
        }
    }
    {
        (*libcc2rs::cout_unsafe()).put_str(
            ::std::ffi::CStr::from_ptr((c"\n".as_ptr()) as *const libc::c_char).to_bytes(),
        );
    };
}
pub unsafe fn test_slide_250() {
    {
        temporary!(__tmp_88: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_87: std_ranges_views___adaptor__Partial_std_ranges_views__Slide__int_ = ZeroInitialization::zero_init());
        temporary!(__tmp_86: std_ranges_slide_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ = ZeroInitialization::zero_init());
        let __range1 : *mut std_ranges_slide_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ = temporary!(__tmp_86 = ( { let _r_: *mut CxxVector<i32>  = & mut (*std::cell::LazyCell::force_mut(&mut *&raw mut a_243)) ; temporary!(__tmp_87 = ( { temporary!(__tmp_88 = 3 ); std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Slide_ :: operator_call_1_int ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut slide_219)) . __base ) , RvalueRef ::bind ( & mut __tmp_88 ) , ) } ) ); operator_bitor_155 ( LvalueRef ::bind ( _r_ ) , RvalueRef ::bind ( & mut __tmp_87 ) , ) } ) ) ;
        let mut __begin1 : std_ranges_slide_view_std_ranges_ref_view_std_vector_int_____Iterator_true_ = std_ranges_slide_view_std_ranges_ref_view_std_vector_int__std_allocator_int____::begin_3 ( LvalueRef::bind(&raw const ( * __range1 ) ) , ) ;
        let mut __end1 : std_ranges_slide_view_std_ranges_ref_view_std_vector_int_____Iterator_true_ = std_ranges_slide_view_std_ranges_ref_view_std_vector_int__std_allocator_int____::end_5 ( LvalueRef::bind(&raw const ( * __range1 ) ) , ) ;
        'loop_: while !({
            let _x_: *const std_ranges_slide_view_std_ranges_ref_view_std_vector_int_____Iterator_true_  = & __begin1 ;
            operator_eq_212(LvalueRef::bind(_x_), LvalueRef::bind(&__end1))
        }) {
            'for_body: {
                let mut c : std_span_int__18446744073709551615_ = std_ranges_slide_view_std_ranges_ref_view_std_vector_int_____Iterator_true_ :: operator_deref ( LvalueRef::bind(&raw const __begin1 ) , ) ;
                {
                    let mut __begin2: *mut i32 =
                        std_span_int__18446744073709551615_::begin(LvalueRef::bind(&raw const c));
                    let mut __end2: *mut i32 =
                        std_span_int__18446744073709551615_::end(LvalueRef::bind(&raw const c));
                    'loop_: for _ in Iterator::new(
                        (&mut __begin2).bind_lvalue(),
                        (&mut __end2).bind_lvalue_const(),
                    ) {
                        let mut x: i32 = (*__begin2);
                        {
                            (*libcc2rs::cout_unsafe()).put((x));
                        };
                    }
                }
                {
                    (*libcc2rs::cout_unsafe()).put_str(
                        ::std::ffi::CStr::from_ptr((c"|".as_ptr()) as *const libc::c_char)
                            .to_bytes(),
                    );
                };
            }
            std_ranges_slide_view_std_ranges_ref_view_std_vector_int_____Iterator_true_ :: operator_inc_7 ( LvalueRef::bind(&raw mut __begin1 ) , ) ;
        }
    }
    {
        (*libcc2rs::cout_unsafe()).put_str(
            ::std::ffi::CStr::from_ptr((c"\n".as_ptr()) as *const libc::c_char).to_bytes(),
        );
    };
}
pub unsafe fn test_adjacent_251() {
    {
        temporary!(__tmp_89: std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____2_ = ZeroInitialization::zero_init());
        let __range1 : *mut std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____2_ = temporary!(__tmp_89 = ( { let _r_: *mut CxxVector<i32>  = & mut (*std::cell::LazyCell::force_mut(&mut *&raw mut a_243)) ; operator_bitor_156 ( LvalueRef ::bind ( _r_ ) , LvalueRef ::bind ( & (*std::cell::LazyCell::force_mut(&mut *&raw mut adjacent_198)) ) , ) } ) ) ;
        let mut __begin1 : std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_true_ = std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____2_::begin_4 ( LvalueRef::bind(&raw const ( * __range1 ) ) , ) ;
        let mut __end1 : std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_true_ = std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____2_::end_6 ( LvalueRef::bind(&raw const ( * __range1 ) ) , ) ;
        'loop_: while !({
            let _x_: *const std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_true_  = & __begin1 ;
            operator_eq_192(LvalueRef::bind(_x_), LvalueRef::bind(&__end1))
        }) {
            'for_body: {
                let mut __decomp_252 : std_tuple_int_ref__int_ref_ = std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_true_ :: operator_deref ( LvalueRef::bind(&raw const __begin1 ) , ) ;
                let x: *mut i32 =
                    ((get_70(RvalueRef::bind(&mut __decomp_252))).as_ptr() as *mut i32);
                let y: *mut i32 =
                    ((get_71(RvalueRef::bind(&mut __decomp_252))).as_ptr() as *mut i32);
                {
                    (*libcc2rs::cout_unsafe()).put(((*x) * (*y)));
                };
            }
            std_ranges_adjacent_view_std_ranges_ref_view_std_vector_int____2___Iterator_true_ :: operator_inc_7 ( LvalueRef::bind(&raw mut __begin1 ) , ) ;
        }
    }
    {
        (*libcc2rs::cout_unsafe()).put_str(
            ::std::ffi::CStr::from_ptr((c"\n".as_ptr()) as *const libc::c_char).to_bytes(),
        );
    };
}
pub unsafe fn test_stride_253() {
    {
        temporary!(__tmp_92: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_91: std_ranges_views___adaptor__Partial_std_ranges_views__Stride__int_ = ZeroInitialization::zero_init());
        temporary!(__tmp_90: std_ranges_stride_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ = ZeroInitialization::zero_init());
        let __range1 : *mut std_ranges_stride_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ = temporary!(__tmp_90 = ( { let _r_: *mut CxxVector<i32>  = & mut (*std::cell::LazyCell::force_mut(&mut *&raw mut a_243)) ; temporary!(__tmp_91 = ( { temporary!(__tmp_92 = 2 ); std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__Stride_ :: operator_call_1_int ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut stride_232)) . __base ) , RvalueRef ::bind ( & mut __tmp_92 ) , ) } ) ); operator_bitor_157 ( LvalueRef ::bind ( _r_ ) , RvalueRef ::bind ( & mut __tmp_91 ) , ) } ) ) ;
        let mut __begin1 : std_ranges_stride_view_std_ranges_ref_view_std_vector_int_____Iterator_true_ = std_ranges_stride_view_std_ranges_ref_view_std_vector_int__std_allocator_int____::begin_6 ( LvalueRef::bind(&raw const ( * __range1 ) ) , ) ;
        let mut __end1 : std_ranges_stride_view_std_ranges_ref_view_std_vector_int_____Iterator_true_ = std_ranges_stride_view_std_ranges_ref_view_std_vector_int__std_allocator_int____::end_8 ( LvalueRef::bind(&raw const ( * __range1 ) ) , ) ;
        'loop_: while !({
            let _x_: *const std_ranges_stride_view_std_ranges_ref_view_std_vector_int_____Iterator_true_  = & __begin1 ;
            operator_eq_227(LvalueRef::bind(_x_), LvalueRef::bind(&__end1))
        }) {
            'for_body: {
                let mut x : i32 = ( * ((std_ranges_stride_view_std_ranges_ref_view_std_vector_int_____Iterator_true_ :: operator_deref ( LvalueRef::bind(&raw const __begin1 ) , ) ).as_ptr() as *mut i32 ) ) ;
                {
                    (*libcc2rs::cout_unsafe()).put((x));
                };
            }
            std_ranges_stride_view_std_ranges_ref_view_std_vector_int_____Iterator_true_ :: operator_inc_8 ( LvalueRef::bind(&raw mut __begin1 ) , ) ;
        }
    }
    {
        (*libcc2rs::cout_unsafe()).put_str(
            ::std::ffi::CStr::from_ptr((c"\n".as_ptr()) as *const libc::c_char).to_bytes(),
        );
    };
}
pub unsafe fn test_cartesian_product_254() {
    {
        temporary!(__tmp_93: std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ = ZeroInitialization::zero_init());
        let __range1 : *mut std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ = temporary!(__tmp_93 = std_ranges_views__CartesianProduct :: operator_call_1_class_std_vector_int__ref_class_std_vector_char__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut cartesian_product_237)) ) , LvalueRef ::bind ( & mut (*std::cell::LazyCell::force_mut(&mut *&raw mut a_243)) ) , LvalueRef ::bind ( & mut (*std::cell::LazyCell::force_mut(&mut *&raw mut b_244)) ) , ) ) ;
        let mut __begin1 : std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ = std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____::begin_5 ( LvalueRef::bind(&raw const ( * __range1 ) ) , ) ;
        let mut __end1 : std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ = std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____::end_7 ( LvalueRef::bind(&raw const ( * __range1 ) ) , ) ;
        'loop_: while !({
            let _x_: *const std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_  = & __begin1 ;
            operator_eq_235(LvalueRef::bind(_x_), LvalueRef::bind(&__end1))
        }) {
            'for_body: {
                let mut __decomp_255 : std_tuple_int_ref__char_ref_ = std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ :: operator_deref ( LvalueRef::bind(&raw const __begin1 ) , ) ;
                let x: *mut i32 =
                    ((get_66(RvalueRef::bind(&mut __decomp_255))).as_ptr() as *mut i32);
                let y: *mut libc::c_char =
                    ((get_67(RvalueRef::bind(&mut __decomp_255))).as_ptr() as *mut libc::c_char);
                {
                    {
                        (*libcc2rs::cout_unsafe()).put((*x));
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put((*y));
                    }
                };
            }
            std_ranges_cartesian_product_view_std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_true_ :: operator_inc_6 ( LvalueRef::bind(&raw mut __begin1 ) , ) ;
        }
    }
    {
        (*libcc2rs::cout_unsafe()).put_str(
            ::std::ffi::CStr::from_ptr((c"\n".as_ptr()) as *const libc::c_char).to_bytes(),
        );
    };
}
pub unsafe fn test_chunk_by_256() {
    {
        temporary!(__tmp_96: FnPtr<fn(i32 ,i32 ,) -> bool > = ZeroInitialization::zero_init());
        temporary!(__tmp_95: std_ranges_views___adaptor__Partial_std_ranges_views__ChunkBy___lambda_at_ranges_views_cxx23_cpp_63_33__ = ZeroInitialization::zero_init());
        temporary!(__tmp_94: std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_63_33__ = ZeroInitialization::zero_init());
        let __range1 : *mut std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_63_33__ = temporary!(__tmp_94, ( { let _r_: *mut CxxVector<i32>  = & mut (*std::cell::LazyCell::force_mut(&mut *&raw mut a_243)) ; temporary!(__tmp_95 = ( { temporary!(__tmp_96 = FnPtr::<fn(i32 ,i32 ,) -> bool >::new ( | mut x : i32 , mut y : i32 , | -> bool { unsafe { return ( ( ( ( y ) % ( 3 ) ) ) != ( 0 ) ) ;
} } ) ); std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__ChunkBy_ :: operator_call_1_class__lambda_at_ranges_views_cxx23_cpp_63_33_ ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut chunk_by_223)) . __base ) , RvalueRef ::bind ( & mut __tmp_96 ) , ) } ) ); operator_bitor_158 ( &raw mut __tmp_94 , LvalueRef ::bind ( _r_ ) , RvalueRef ::bind ( & mut __tmp_95 ) , ) } ) ) ;
        let mut __begin1 : std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_63_33____Iterator = std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_63_33__::begin ( LvalueRef::bind(&raw mut ( * __range1 ) ) , ) ;
        let mut __end1 : std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_63_33____Iterator = std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_63_33__::end ( LvalueRef::bind(&raw mut ( * __range1 ) ) , ) ;
        'loop_: while !({
            let _x_: *const std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_63_33____Iterator  = & __begin1 ;
            operator_eq_220(LvalueRef::bind(_x_), LvalueRef::bind(&__end1))
        }) {
            'for_body: {
                let mut g : std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_ = std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_63_33____Iterator :: operator_deref ( LvalueRef::bind(&raw const __begin1 ) , ) ;
                {
                    object!(__begin2, (RandomAccessIterator<i32>), |__begin2| {
                        std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_::begin_8 ( LvalueRef::bind(&raw const g ) , __begin2 , )
                    });
                    object!(__end2, (RandomAccessIterator<i32>), |__end2| {
                        std_ranges_subrange___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_____std_ranges_subrange_kind_sized_::end ( LvalueRef::bind(&raw const g ) , __end2 , )
                    });
                    'loop_: for _ in Iterator::new(
                        (&mut __begin2).bind_lvalue(),
                        (&mut __end2).bind_lvalue_const(),
                    ) {
                        let mut x: i32 =
                            (*((Indirection::indirection((&mut __begin2).bind_lvalue_const()))
                                .as_ptr() as *mut i32));
                        {
                            (*libcc2rs::cout_unsafe()).put((x));
                        };
                    }
                }
                {
                    (*libcc2rs::cout_unsafe()).put_str(
                        ::std::ffi::CStr::from_ptr((c"|".as_ptr()) as *const libc::c_char)
                            .to_bytes(),
                    );
                };
            }
            std_ranges_chunk_by_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_63_33____Iterator :: operator_inc_5 ( LvalueRef::bind(&raw mut __begin1 ) , ) ;
        }
    }
    {
        (*libcc2rs::cout_unsafe()).put_str(
            ::std::ffi::CStr::from_ptr((c"\n".as_ptr()) as *const libc::c_char).to_bytes(),
        );
    };
}
pub unsafe fn test_zip_transform_and_repeat_257() {
    {
        temporary!(__tmp_98: FnPtr<fn(i32 ,libc::c_char ,) -> i32 > = ZeroInitialization::zero_init());
        temporary!(__tmp_97: std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ = ZeroInitialization::zero_init());
        let __range1 : *mut std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ = temporary!(__tmp_97 = ( { temporary!(__tmp_98 = FnPtr::<fn(i32 ,libc::c_char ,) -> i32 >::new ( | mut x : i32 , mut c : libc::c_char , | -> i32 { unsafe { return ( ( x ) + ( ( c as i32 ) ) ) ;
} } ) ); std_ranges_views__ZipTransform :: operator_call_1_class__lambda_at_ranges_views_cxx23_cpp_73_34__class_std_vector_int__ref_class_std_vector_char__ref ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut zip_transform_191)) ) , RvalueRef ::bind ( & mut __tmp_98 ) , LvalueRef ::bind ( & mut (*std::cell::LazyCell::force_mut(&mut *&raw mut a_243)) ) , LvalueRef ::bind ( & mut (*std::cell::LazyCell::force_mut(&mut *&raw mut b_244)) ) , ) } ) ) ;
        let mut __begin1 : std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_false_ = std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____::begin_3 ( LvalueRef::bind(&raw mut ( * __range1 ) ) , ) ;
        let mut __end1 : std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_false_ = std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____::end_5 ( LvalueRef::bind(&raw mut ( * __range1 ) ) , ) ;
        'loop_: while !({
            let _x_: *const std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_false_  = & __begin1 ;
            operator_eq_190(LvalueRef::bind(_x_), LvalueRef::bind(&__end1))
        }) {
            'for_body: {
                let mut x : i32 = std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_false_ :: operator_deref ( LvalueRef::bind(&raw const __begin1 ) , ) ;
                {
                    (*libcc2rs::cout_unsafe()).put((x));
                };
            }
            std_ranges_zip_transform_view__lambda_at_ranges_views_cxx23_cpp_73_34___std_ranges_ref_view_std_vector_int____std_ranges_ref_view_std_vector_char_____Iterator_false_ :: operator_inc_5 ( LvalueRef::bind(&raw mut __begin1 ) , ) ;
        }
    }
    {
        temporary!(__tmp_100: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_99: std_ranges_repeat_view_int__int_ = ZeroInitialization::zero_init());
        let __range1: *mut std_ranges_repeat_view_int__int_ = temporary!(
            __tmp_99 = ({
                temporary!(__tmp_100 = 7);
                std_ranges_views__Repeat::operator_call_2_int_int(
                    LvalueRef::bind(
                        &raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut repeat_226)),
                    ),
                    RvalueRef::bind(&mut __tmp_100),
                    2,
                )
            })
        );
        let mut __begin1: std_ranges_repeat_view_int__int___Iterator =
            std_ranges_repeat_view_int__int_::begin(LvalueRef::bind(&raw const (*__range1)));
        let mut __end1: std_ranges_repeat_view_int__int___Iterator =
            std_ranges_repeat_view_int__int_::end_6(LvalueRef::bind(&raw const (*__range1)));
        'loop_: while !({
            let _x_: *const std_ranges_repeat_view_int__int___Iterator = &__begin1;
            operator_eq_224(LvalueRef::bind(_x_), LvalueRef::bind(&__end1))
        }) {
            'for_body: {
                let mut x: i32 = (*((std_ranges_repeat_view_int__int___Iterator::operator_deref(
                    LvalueRef::bind(&raw const __begin1),
                ))
                .as_ptr() as *const i32));
                {
                    (*libcc2rs::cout_unsafe()).put((x));
                };
            }
            std_ranges_repeat_view_int__int___Iterator::operator_inc_4(LvalueRef::bind(
                &raw mut __begin1,
            ));
        }
    }
    {
        (*libcc2rs::cout_unsafe()).put_str(
            ::std::ffi::CStr::from_ptr((c"\n".as_ptr()) as *const libc::c_char).to_bytes(),
        );
    };
}
pub unsafe fn test_as_rvalue_and_as_const_258() {
    {
        temporary!(__tmp_103: FnPtr<fn(i32 ,i32 ,) -> i32 > = ZeroInitialization::zero_init());
        temporary!(__tmp_102: std_ranges_views___adaptor__Partial_std_ranges_views__AdjacentTransform_2____lambda_at_ranges_views_cxx23_cpp_82_24__ = ZeroInitialization::zero_init());
        temporary!(__tmp_101: std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_82_24___2_ = ZeroInitialization::zero_init());
        let __range1 : *mut std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_82_24___2_ = temporary!(__tmp_101 = ( { let _r_: *mut CxxVector<i32>  = & mut (*std::cell::LazyCell::force_mut(&mut *&raw mut a_243)) ; temporary!(__tmp_102 = ( { temporary!(__tmp_103 = FnPtr::<fn(i32 ,i32 ,) -> i32 >::new ( | mut x : i32 , mut y : i32 , | -> i32 { unsafe { return ( ( x ) * ( y ) ) ;
} } ) ); std_ranges_views___adaptor__RangeAdaptor_std_ranges_views__AdjacentTransform_2__ :: operator_call_1_class__lambda_at_ranges_views_cxx23_cpp_82_24_ ( LvalueRef::bind(&raw const (*std::cell::LazyCell::force_mut(&mut *&raw mut adjacent_transform_204)) . __base ) , RvalueRef ::bind ( & mut __tmp_103 ) , ) } ) ); operator_bitor_159 ( LvalueRef ::bind ( _r_ ) , RvalueRef ::bind ( & mut __tmp_102 ) , ) } ) ) ;
        let mut __begin1 : std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_82_24___2___Iterator_false_ = std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_82_24___2_::begin_3 ( LvalueRef::bind(&raw mut ( * __range1 ) ) , ) ;
        let mut __end1 : std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_82_24___2___Iterator_false_ = std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int__std_allocator_int______lambda_at_ranges_views_cxx23_cpp_82_24___2_::end_5 ( LvalueRef::bind(&raw mut ( * __range1 ) ) , ) ;
        'loop_: while !({
            let _x_: *const std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_82_24___2___Iterator_false_  = & __begin1 ;
            operator_eq_199(LvalueRef::bind(_x_), LvalueRef::bind(&__end1))
        }) {
            'for_body: {
                let mut x : i32 = std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_82_24___2___Iterator_false_ :: operator_deref ( LvalueRef::bind(&raw const __begin1 ) , ) ;
                {
                    (*libcc2rs::cout_unsafe()).put((x));
                };
            }
            std_ranges_adjacent_transform_view_std_ranges_ref_view_std_vector_int_____lambda_at_ranges_views_cxx23_cpp_82_24___2___Iterator_false_ :: operator_inc_6 ( LvalueRef::bind(&raw mut __begin1 ) , ) ;
        }
    }
    {
        temporary!(__tmp_104: std_ranges_as_rvalue_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ = ZeroInitialization::zero_init());
        let __range1 : *mut std_ranges_as_rvalue_view_std_ranges_ref_view_std_vector_int__std_allocator_int____ = temporary!(__tmp_104 = ( { let _r_: *mut CxxVector<i32>  = & mut (*std::cell::LazyCell::force_mut(&mut *&raw mut a_243)) ; operator_bitor_160 ( LvalueRef ::bind ( _r_ ) , LvalueRef ::bind ( & (*std::cell::LazyCell::force_mut(&mut *&raw mut as_rvalue_238)) ) , ) } ) ) ;
        let mut __begin1 : std_move_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ = std_ranges_as_rvalue_view_std_ranges_ref_view_std_vector_int__std_allocator_int____::begin_6 ( LvalueRef::bind(&raw const ( * __range1 ) ) , ) ;
        let mut __end1 : std_move_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ = std_ranges_as_rvalue_view_std_ranges_ref_view_std_vector_int__std_allocator_int____::end_8 ( LvalueRef::bind(&raw const ( * __range1 ) ) , ) ;
        'loop_: while !({
            let _a: *const std_move_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  = & __begin1 ;
            operator_eq_2(LvalueRef::bind(_a), LvalueRef::bind(&__end1))
        }) {
            'for_body: {
                let x : *mut i32 = & mut ( * ((std_move_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ :: operator_deref ( LvalueRef::bind(&raw const __begin1 ) , ) ).as_ptr() as *mut i32 ) ) ;
                {
                    (*libcc2rs::cout_unsafe()).put((*x));
                };
            }
            std_move_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ :: operator_inc_11 ( LvalueRef::bind(&raw mut __begin1 ) , ) ;
        }
    }
    {
        temporary!(__tmp_105: std_ranges_ref_view_const_std_vector_int__std_allocator_int___ = ZeroInitialization::zero_init());
        let __range1: *mut std_ranges_ref_view_const_std_vector_int__std_allocator_int___ = temporary!(
            __tmp_105 = ({
                let _r_: *mut CxxVector<i32> =
                    &mut (*std::cell::LazyCell::force_mut(&mut *&raw mut a_243));
                operator_bitor_161(
                    LvalueRef::bind(_r_),
                    LvalueRef::bind(
                        &(*std::cell::LazyCell::force_mut(&mut *&raw mut as_const_242)),
                    ),
                )
            })
        );
        object!(__begin1, (RandomAccessIterator<i32>), |__begin1| {
            std_ranges_ref_view_const_std_vector_int__std_allocator_int___::begin(
                LvalueRef::bind(&raw const (*__range1)),
                __begin1,
            )
        });
        object!(__end1, (RandomAccessIterator<i32>), |__end1| {
            std_ranges_ref_view_const_std_vector_int__std_allocator_int___::end(
                LvalueRef::bind(&raw const (*__range1)),
                __end1,
            )
        });
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let x: *const i32 = &(*((Indirection::indirection((&mut __begin1).bind_lvalue_const()))
                .as_ptr() as *const i32));
            {
                (*libcc2rs::cout_unsafe()).put((*x));
            };
        }
    }
    {
        (*libcc2rs::cout_unsafe()).put_str(
            ::std::ffi::CStr::from_ptr((c"\n".as_ptr()) as *const libc::c_char).to_bytes(),
        );
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_zip_245();
    test_enumerate_247();
    test_chunk_249();
    test_slide_250();
    test_adjacent_251();
    test_stride_253();
    test_cartesian_product_254();
    test_chunk_by_256();
    test_zip_transform_and_repeat_257();
    test_as_rvalue_and_as_const_258();
    0
}
pub unsafe fn to_address_138(mut p: *mut i32) -> *mut i32 {
    return p;
}
pub unsafe fn __normal_iterator_operator_Spaceship_107(
    a: LvalueRef<Const<RandomAccessIterator<i32>>>,
    b: LvalueRef<Const<RandomAccessIterator<i32>>>,
) -> libcc2rs::StrongOrdering {
    let a = (a.as_ptr() as *const RandomAccessIterator<i32>);
    let b = (b.as_ptr() as *const RandomAccessIterator<i32>);
    return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
        &({
            let mut __r: isize = 0;
            Subtraction::subtraction(
                &raw mut __r,
                (a).bind_lvalue_const(),
                (b).bind_lvalue_const(),
            );
            __r
        }),
        &(0_isize),
    ));
}
pub unsafe fn __normal_iterator_operator_Spaceship_109(
    a: LvalueRef<Const<RandomAccessIterator<libc::c_char>>>,
    b: LvalueRef<Const<RandomAccessIterator<libc::c_char>>>,
) -> libcc2rs::StrongOrdering {
    let a = (a.as_ptr() as *const RandomAccessIterator<libc::c_char>);
    let b = (b.as_ptr() as *const RandomAccessIterator<libc::c_char>);
    return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
        &({
            let mut __r: isize = 0;
            Subtraction::subtraction(
                &raw mut __r,
                (a).bind_lvalue_const(),
                (b).bind_lvalue_const(),
            );
            __r
        }),
        &(0_isize),
    ));
}
pub unsafe fn __normal_iterator_std___to_address_170(
    it: LvalueRef<Const<RandomAccessIterator<i32>>>,
) -> *mut i32 {
    let it = (it.as_ptr() as *const RandomAccessIterator<i32>);
    return ((Indirection::indirection((it).bind_lvalue_const())).as_ptr() as *mut i32);
}
pub unsafe fn array_begin_195(
    self_: LvalueRef<[RandomAccessIterator<i32>; 2]>,
) -> *mut RandomAccessIterator<i32> {
    let self_ = (self_.as_ptr() as *mut [RandomAccessIterator<i32>; 2]);
    return (*self_).as_mut_ptr();
}
pub unsafe fn array_end_196(
    self_: LvalueRef<[RandomAccessIterator<i32>; 2]>,
) -> *mut RandomAccessIterator<i32> {
    let self_ = (self_.as_ptr() as *mut [RandomAccessIterator<i32>; 2]);
    return (*self_).as_mut_ptr().offset((2_u64) as isize);
}
pub unsafe fn array_back_193(
    self_: LvalueRef<Const<[RandomAccessIterator<i32>; 2]>>,
) -> LvalueRef<Const<RandomAccessIterator<i32>>> {
    let self_ = (self_.as_ptr() as *const [RandomAccessIterator<i32>; 2]);
    return LvalueRef::bind(&(&(*self_))[((2_u64 as u64).wrapping_sub(1_u64)) as usize]);
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_tuple_int__char_;
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_ranges_views__Elements_1_;
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_ranges_views__Elements_0_;
impl CopyAssignable for std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ { unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____::copy_assign is never defined") } }
impl MoveAssignable for std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____ { unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_tuple___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int_______gnu_cxx___normal_iterator_char_ptr__std_vector_char__std_allocator_char____::move_assign is never defined") } }
impl CopyAssignable for std_tuple_int_ref__char_ref_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int_ref__char_ref_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_int_ref__char_ref_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int_ref__char_ref_::move_assign is never defined")
    }
}
impl CopyAssignable for std_tuple_int_ref__int_ref_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int_ref__int_ref_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_int_ref__int_ref_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int_ref__int_ref_::move_assign is never defined")
    }
}
impl CopyAssignable for std_tuple_int_refref__char_refref_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int_refref__char_refref_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_int_refref__char_refref_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_int_refref__char_refref_::move_assign is never defined")
    }
}
impl CopyAssignable for std_tuple_long__int_ref_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_long__int_ref_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_long__int_ref_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_long__int_ref_::move_assign is never defined")
    }
}
impl CopyAssignable for std_tuple_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ { unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("std_tuple_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____::copy_assign is never defined") } }
impl MoveAssignable for std_tuple_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____ { unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_tuple_std_ranges_ref_view_std_vector_int__std_allocator_int_____std_ranges_ref_view_std_vector_char__std_allocator_char____::move_assign is never defined") } }
impl CopyAssignable for std_tuple_unsigned_long__unsigned_long_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_tuple_unsigned_long__unsigned_long_::copy_assign is never defined")
    }
}
impl MoveAssignable for std_tuple_unsigned_long__unsigned_long_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_tuple_unsigned_long__unsigned_long_::move_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const default_sentinel_0);
    std::cell::LazyCell::force(&*&raw const iter_move_1);
    std::cell::LazyCell::force(&*&raw const value_44);
    std::cell::LazyCell::force(&*&raw const disable_sized_range_114);
    std::cell::LazyCell::force(&*&raw const disable_sized_range_115);
    std::cell::LazyCell::force(&*&raw const disable_sized_range_116);
    std::cell::LazyCell::force(&*&raw const disable_sized_range_117);
    std::cell::LazyCell::force(&*&raw const disable_sized_range_118);
    std::cell::LazyCell::force(&*&raw const disable_sized_range_119);
    std::cell::LazyCell::force(&*&raw const begin_121);
    std::cell::LazyCell::force(&*&raw const end_122);
    std::cell::LazyCell::force(&*&raw const size_123);
    std::cell::LazyCell::force(&*&raw const empty_124);
    std::cell::LazyCell::force(&*&raw const data_125);
    std::cell::LazyCell::force(&*&raw const enable_view_126);
    std::cell::LazyCell::force(&*&raw const enable_view_127);
    std::cell::LazyCell::force(&*&raw const enable_view_128);
    std::cell::LazyCell::force(&*&raw const enable_view_129);
    std::cell::LazyCell::force(&*&raw const enable_view_130);
    std::cell::LazyCell::force(&*&raw const cbegin_131);
    std::cell::LazyCell::force(&*&raw const cend_132);
    std::cell::LazyCell::force(&*&raw const advance_133);
    std::cell::LazyCell::force(&*&raw const distance_134);
    std::cell::LazyCell::force(&*&raw const next_135);
    std::cell::LazyCell::force(&*&raw const prev_136);
    std::cell::LazyCell::force(&*&raw const dynamic_extent_137);
    std::cell::LazyCell::force(&*&raw const __is_span_140);
    std::cell::LazyCell::force(&*&raw const __is_span_141);
    std::cell::LazyCell::force(&*&raw const _S_store_size_142);
    std::cell::LazyCell::force(&*&raw const _S_store_size_143);
    std::cell::LazyCell::force(&*&raw const __is_subrange_144);
    std::cell::LazyCell::force(&*&raw const min_145);
    std::cell::LazyCell::force(&*&raw const adjacent_find_146);
    std::cell::LazyCell::force(&*&raw const empty_147);
    std::cell::LazyCell::force(&*&raw const single_148);
    std::cell::LazyCell::force(&*&raw const _S_has_simple_call_op_162);
    std::cell::LazyCell::force(&*&raw const all_163);
    std::cell::LazyCell::force(&*&raw const __is_empty_view_164);
    std::cell::LazyCell::force(&*&raw const __is_empty_view_165);
    std::cell::LazyCell::force(&*&raw const __is_basic_string_view_166);
    std::cell::LazyCell::force(&*&raw const __is_iota_view_167);
    std::cell::LazyCell::force(&*&raw const _S_arity_168);
    std::cell::LazyCell::force(&*&raw const take_169);
    std::cell::LazyCell::force(&*&raw const counted_171);
    std::cell::LazyCell::force(&*&raw const elements_172);
    std::cell::LazyCell::force(&*&raw const elements_173);
    std::cell::LazyCell::force(&*&raw const zip_189);
    std::cell::LazyCell::force(&*&raw const zip_transform_191);
    std::cell::LazyCell::force(&*&raw const adjacent_198);
    std::cell::LazyCell::force(&*&raw const _S_arity_202);
    std::cell::LazyCell::force(&*&raw const _S_has_simple_extra_args_203);
    std::cell::LazyCell::force(&*&raw const adjacent_transform_204);
    std::cell::LazyCell::force(&*&raw const _S_arity_208);
    std::cell::LazyCell::force(&*&raw const _S_has_simple_extra_args_209);
    std::cell::LazyCell::force(&*&raw const chunk_210);
    std::cell::LazyCell::force(&*&raw const _S_last_elt_present_211);
    std::cell::LazyCell::force(&*&raw const _S_last_elt_present_215);
    std::cell::LazyCell::force(&*&raw const _S_arity_217);
    std::cell::LazyCell::force(&*&raw const _S_has_simple_extra_args_218);
    std::cell::LazyCell::force(&*&raw const slide_219);
    std::cell::LazyCell::force(&*&raw const _S_arity_221);
    std::cell::LazyCell::force(&*&raw const _S_has_simple_extra_args_222);
    std::cell::LazyCell::force(&*&raw const chunk_by_223);
    std::cell::LazyCell::force(&*&raw const repeat_226);
    std::cell::LazyCell::force(&*&raw const _S_arity_230);
    std::cell::LazyCell::force(&*&raw const _S_has_simple_extra_args_231);
    std::cell::LazyCell::force(&*&raw const stride_232);
    std::cell::LazyCell::force(&*&raw const cartesian_product_237);
    std::cell::LazyCell::force(&*&raw const as_rvalue_238);
    std::cell::LazyCell::force(&*&raw const enumerate_240);
    std::cell::LazyCell::force(&*&raw const __is_ref_view_241);
    std::cell::LazyCell::force(&*&raw const as_const_242);
    std::cell::LazyCell::force(&*&raw const a_243);
    std::cell::LazyCell::force(&*&raw const b_244);
}
