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
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____
{
    base_: RandomAccessIterator<Rec>,
}
impl
    std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____
{
    pub unsafe fn constructor_2(this: *mut Self, base: ParameterObject<RandomAccessIterator<Rec>>) {
        let base = base.as_ptr() as *mut RandomAccessIterator<Rec>;
        Constructor::construct(&raw mut (*this).base_, ((base).bind_lvalue_const(),));
    }
    pub unsafe fn base(this: LvalueRef<Const<Self>>, __return: *mut RandomAccessIterator<Rec>) {
        let this =  this.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____  ;
        Constructor::construct(__return, ((&(*this).base_).bind_lvalue_const(),));
        return;
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Rec> {
        let this =  this.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____  ;
        object!(position, RandomAccessIterator<Rec>, |position| {
            Constructor::construct(position, ((&(*this).base_).bind_lvalue_const(),))
        });
        PrefixDecrement::prefix_decrement((&mut position).bind_lvalue()).as_ptr();
        return LvalueRef::bind(
            &mut (*((Indirection::indirection((&mut position).bind_lvalue_const())).as_ptr()
                as *mut Rec)),
        );
    }    pub unsafe fn operator_inc_8 ( this: LvalueRef<Self> , ) -> LvalueRef<std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____ >{
        let this =  this.as_ptr() as *mut std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____  ;
        PrefixDecrement::prefix_decrement((&mut (*this).base_).bind_lvalue()).as_ptr();
        return LvalueRef::bind(&mut (*this));
    }    pub unsafe fn operator_post_inc_9 ( this: LvalueRef<Self> , mut _a0 : i32 , ) -> std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____{
        let this =  this.as_ptr() as *mut std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____  ;
        let mut old : std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____ = ( * this ) .clone() ;
        PrefixDecrement::prefix_decrement((&mut (*this).base_).bind_lvalue()).as_ptr();
        return old.clone();
    }    pub unsafe fn operator_dec_10 ( this: LvalueRef<Self> , ) -> LvalueRef<std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____ >{
        let this =  this.as_ptr() as *mut std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____  ;
        PrefixIncrement::prefix_increment((&mut (*this).base_).bind_lvalue()).as_ptr();
        return LvalueRef::bind(&mut (*this));
    }    pub unsafe fn operator_add_assign ( this: LvalueRef<Self> , mut n : isize , ) -> LvalueRef<std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____ >{
        let this =  this.as_ptr() as *mut std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____  ;
        SubtractionAssignment::subtraction_assignment(
            (&mut (*this).base_).bind_lvalue(),
            (&(n)).bind_lvalue_const(),
        )
        .as_ptr();
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____ { type DifferenceType = isize ; type ValueType = Rec ; type Pointer = *mut Rec ; type Reference = LvalueRef<Rec >; type IteratorCategory = RandomAccessIteratorTag ; }
pub unsafe fn operator_eq_0(
    a: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____ >>,
    b: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____ >>,
) -> bool {
    let a =  a.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____  ;
    let b =  b.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____  ;
    return {
        temporary!(__tmp_0: RandomAccessIterator<Rec> = ZeroInitialization::zero_init());
        temporary!(__tmp_1: RandomAccessIterator<Rec> = ZeroInitialization::zero_init());
        Cpp17EqualityComparable::is_equal((temporary!(__tmp_0, std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____::base ( LvalueRef::bind(&raw const ( * a ) ) , &raw mut __tmp_0 , ) )).bind_lvalue_const(), (temporary!(__tmp_1, std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____::base ( LvalueRef::bind(&raw const ( * b ) ) , &raw mut __tmp_1 , ) )).bind_lvalue_const())
    };
}
pub unsafe fn operator_ne_1(
    a: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____ >>,
    b: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____ >>,
) -> bool {
    let a =  a.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____  ;
    let b =  b.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____  ;
    return {
        temporary!(__tmp_2: RandomAccessIterator<Rec> = ZeroInitialization::zero_init());
        temporary!(__tmp_3: RandomAccessIterator<Rec> = ZeroInitialization::zero_init());
        NotEqualComparable::is_not_equal((temporary!(__tmp_2, std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____::base ( LvalueRef::bind(&raw const ( * a ) ) , &raw mut __tmp_2 , ) )).bind_lvalue_const(), (temporary!(__tmp_3, std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____::base ( LvalueRef::bind(&raw const ( * b ) ) , &raw mut __tmp_3 , ) )).bind_lvalue_const())
    };
}
pub unsafe fn operator_sub_2(
    a: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____ >>,
    b: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____ >>,
) -> isize {
    let a =  a.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____  ;
    let b =  b.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____  ;
    return {
        temporary!(__tmp_5: RandomAccessIterator<Rec> = ZeroInitialization::zero_init());
        temporary!(__tmp_7: RandomAccessIterator<Rec> = ZeroInitialization::zero_init());
        match ( temporary!(__tmp_5, std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____::base ( LvalueRef::bind(&raw const ( * b ) ) , &raw mut __tmp_5 , ) ) as *const RandomAccessIterator<Rec>  ,  temporary!(__tmp_7, std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____::base ( LvalueRef::bind(&raw const ( * a ) ) , &raw mut __tmp_7 , ) ) as *const RandomAccessIterator<Rec>  ,) { (__tmp_4, __tmp_6,) => { {let mut __r: isize = 0; Subtraction::subtraction(&raw mut __r, (__tmp_4 ).bind_lvalue_const(), (__tmp_6 ).bind_lvalue_const()); __r} } }
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Rec {
    pub w: i32,
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(v, CxxVector<Rec>, |v| Constructor::construct(
        v,
        (
            (&mut (CxxInitializerList::new(&mut ([Rec { w: 1 }, Rec { w: 2 },]) as *const Rec, 2)))
                .bind_parameter_object(),
        )
    ));
    object!(by, CxxVector<*mut Rec>, |by| {
        temporary!(__tmp_8: RandomAccessIterator<Rec> = ZeroInitialization::zero_init());
        temporary!(__tmp_9: RandomAccessIterator<Rec> = ZeroInitialization::zero_init());
        temporary!(__tmp_10: CxxAllocator<*mut Rec> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_8 = (v).begin());
            temporary!(__tmp_9 = (v).end());
            temporary!(__tmp_10 = CxxAllocator::zero_init());
            vector_construct_values_3(
                by,
                ParameterObject::bind(&mut __tmp_8),
                ParameterObject::bind(&mut __tmp_9),
                LvalueRef::bind(&mut __tmp_10),
            )
        }
    });
    object!(more, CxxVector<*mut Rec>, |more| {
        temporary!(__tmp_11: RandomAccessIterator<Rec> = ZeroInitialization::zero_init());
        temporary!(__tmp_12: RandomAccessIterator<Rec> = ZeroInitialization::zero_init());
        temporary!(__tmp_13: CxxAllocator<*mut Rec> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_11 = (v).begin());
            temporary!(__tmp_12 = (v).end());
            temporary!(__tmp_13 = CxxAllocator::zero_init());
            vector_construct_values_4(
                more,
                ParameterObject::bind(&mut __tmp_11),
                ParameterObject::bind(&mut __tmp_12),
                LvalueRef::bind(&mut __tmp_13),
            )
        }
    });
    (*(*(by).element(0_usize))).w = 7;
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (*(*(more).element(0_usize)).cast_const()).w,
        (*(v).element(1_usize)).w,
    );
    {
        let _first: std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____  = vector_rbegin_5 ( LvalueRef ::bind ( & mut v ) , ) ;
        let _last: std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____  = vector_rend_6 ( LvalueRef ::bind ( & mut v ) , ) ;
        vector_assign_values_7(LvalueRef::bind(&mut by), _first, _last)
    };
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (*(*(by).element(0_usize))).w,
    );
    0
}
pub unsafe fn allocator_allocate_8(
    self_: LvalueRef<CxxAllocator<Rec>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut Rec {
    let self_ = self_.as_ptr() as *mut CxxAllocator<Rec>;
    return <CxxAllocator<Rec> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_9(
    self_: LvalueRef<CxxAllocator<*mut Rec>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut *mut Rec {
    let self_ = self_.as_ptr() as *mut CxxAllocator<*mut Rec>;
    return <CxxAllocator<*mut Rec> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_10(
    self_: LvalueRef<CxxAllocator<*mut Rec>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut *mut Rec {
    let self_ = self_.as_ptr() as *mut CxxAllocator<*mut Rec>;
    return <CxxAllocator<*mut Rec> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_11(_a0: LvalueRef<Const<CxxAllocator<Rec>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<Rec>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<Rec>() as u64) as usize;
}
pub unsafe fn allocator_max_size_12(_a0: LvalueRef<Const<CxxAllocator<*mut Rec>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<*mut Rec>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<*mut Rec>() as u64) as usize;
}
pub unsafe fn allocator_max_size_13(_a0: LvalueRef<Const<CxxAllocator<*mut Rec>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<*mut Rec>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<*mut Rec>() as u64) as usize;
}
pub unsafe fn allocator_construct_14(
    _a0: LvalueRef<CxxAllocator<*mut Rec>>,
    mut object: *mut *mut Rec,
    args: LvalueRef<Rec>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<*mut Rec>;
    let args = args.as_ptr() as *mut Rec;
    {
        let __p: *mut *mut Rec = (object as *mut ::libc::c_void).cast();
        (__p).write((args).bind_lvalue().as_ptr());
        __p
    };
}
pub unsafe fn allocator_construct_15(
    _a0: LvalueRef<CxxAllocator<*mut Rec>>,
    mut object: *mut *mut Rec,
    args: LvalueRef<Const<Rec>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<*mut Rec>;
    let args = args.as_ptr() as *const Rec;
    {
        let __p: *mut *mut Rec = (object as *mut ::libc::c_void).cast();
        (__p).write((args).bind_lvalue_const().as_ptr() as *mut Rec);
        __p
    };
}
pub unsafe fn allocator_construct_16(
    _a0: LvalueRef<CxxAllocator<Rec>>,
    mut object: *mut Rec,
    args: LvalueRef<Const<Rec>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Rec>;
    let args = args.as_ptr() as *const Rec;
    {
        let __p: *mut Rec = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_17(
    _a0: LvalueRef<CxxAllocator<*mut Rec>>,
    mut object: *mut *mut Rec,
    args: RvalueRef<*mut Rec>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<*mut Rec>;
    let args = args.as_ptr() as *mut *mut Rec;
    {
        let __p: *mut *mut Rec = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_18(
    _a0: LvalueRef<CxxAllocator<*mut Rec>>,
    mut object: *mut *mut Rec,
    args: RvalueRef<*mut Rec>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<*mut Rec>;
    let args = args.as_ptr() as *mut *mut Rec;
    {
        let __p: *mut *mut Rec = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_19(
    _a0: LvalueRef<CxxAllocator<Rec>>,
    mut object: *mut Rec,
    args: RvalueRef<Rec>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Rec>;
    let args = args.as_ptr() as *mut Rec;
    {
        let __p: *mut Rec = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_destroy_20(_a0: LvalueRef<CxxAllocator<Rec>>, mut object: *mut Rec) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Rec>;
}
pub unsafe fn allocator_destroy_21(
    _a0: LvalueRef<CxxAllocator<*mut Rec>>,
    mut object: *mut *mut Rec,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<*mut Rec>;
}
pub unsafe fn allocator_destroy_22(
    _a0: LvalueRef<CxxAllocator<*mut Rec>>,
    mut object: *mut *mut Rec,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<*mut Rec>;
}
pub unsafe fn vector_rbegin_5(
    self_: LvalueRef<CxxVector<Rec>>,
) -> std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____
{
    let self_ = self_.as_ptr() as *mut CxxVector<Rec>;
    {
        temporary!(__tmp_14: RandomAccessIterator<Rec> = ZeroInitialization::zero_init());
        return {
            let mut __v: std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____  = ZeroInitialization::zero_init();
            std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_14 = (  * self_   ).end() )) ) ;
            __v
        };
    };
}
pub unsafe fn vector_rend_6(
    self_: LvalueRef<CxxVector<Rec>>,
) -> std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____
{
    let self_ = self_.as_ptr() as *mut CxxVector<Rec>;
    {
        temporary!(__tmp_15: RandomAccessIterator<Rec> = ZeroInitialization::zero_init());
        return {
            let mut __v: std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____  = ZeroInitialization::zero_init();
            std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_15 = (  * self_   ).begin() )) ) ;
            __v
        };
    };
}
pub unsafe fn vector_reserve_range_23(
    self_: LvalueRef<CxxVector<*mut Rec>>,
    first: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____ >>,
    last: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____ >>,
    mut _a3: ForwardIteratorTag,
) {
    let self_ = self_.as_ptr() as *mut CxxVector<*mut Rec>;
    let first =  first.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____  ;
    let last =  last.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____  ;
    CxxVector::reserve(
        (self_).bind_lvalue(),
        distance_24((*first).clone(), (*last).clone()) as usize,
    );
}
pub unsafe fn vector_reserve_range_25(
    self_: LvalueRef<CxxVector<*mut Rec>>,
    first: LvalueRef<Const<RandomAccessIterator<Rec>>>,
    last: LvalueRef<Const<RandomAccessIterator<Rec>>>,
    mut _a3: ForwardIteratorTag,
) {
    let self_ = self_.as_ptr() as *mut CxxVector<*mut Rec>;
    let first = first.as_ptr() as *const RandomAccessIterator<Rec>;
    let last = last.as_ptr() as *const RandomAccessIterator<Rec>;
    {
        temporary!(__tmp_16: RandomAccessIterator<Rec> = ZeroInitialization::zero_init());
        temporary!(__tmp_17: RandomAccessIterator<Rec> = ZeroInitialization::zero_init());
        CxxVector::reserve(
            (self_).bind_lvalue(),
            ({
                temporary!(
                    __tmp_16,
                    Constructor::construct(&raw mut __tmp_16, ((first).bind_lvalue_const(),))
                );
                temporary!(
                    __tmp_17,
                    Constructor::construct(&raw mut __tmp_17, ((last).bind_lvalue_const(),))
                );
                distance_26(
                    ParameterObject::bind(&mut __tmp_16),
                    ParameterObject::bind(&mut __tmp_17),
                )
            }) as usize,
        )
    };
}
pub unsafe fn vector_reserve_range_27(
    self_: LvalueRef<CxxVector<*mut Rec>>,
    first: LvalueRef<Const<RandomAccessIterator<Rec>>>,
    last: LvalueRef<Const<RandomAccessIterator<Rec>>>,
    mut _a3: ForwardIteratorTag,
) {
    let self_ = self_.as_ptr() as *mut CxxVector<*mut Rec>;
    let first = first.as_ptr() as *const RandomAccessIterator<Rec>;
    let last = last.as_ptr() as *const RandomAccessIterator<Rec>;
    {
        temporary!(__tmp_18: RandomAccessIterator<Rec> = ZeroInitialization::zero_init());
        temporary!(__tmp_19: RandomAccessIterator<Rec> = ZeroInitialization::zero_init());
        CxxVector::reserve(
            (self_).bind_lvalue(),
            ({
                temporary!(
                    __tmp_18,
                    Constructor::construct(&raw mut __tmp_18, ((first).bind_lvalue_const(),))
                );
                temporary!(
                    __tmp_19,
                    Constructor::construct(&raw mut __tmp_19, ((last).bind_lvalue_const(),))
                );
                distance_28(
                    ParameterObject::bind(&mut __tmp_18),
                    ParameterObject::bind(&mut __tmp_19),
                )
            }) as usize,
        )
    };
}
pub unsafe fn vector_construct_values_3(
    __return: *mut CxxVector<*mut Rec>,
    first: ParameterObject<RandomAccessIterator<Rec>>,
    last: ParameterObject<RandomAccessIterator<Rec>>,
    allocator: LvalueRef<Const<CxxAllocator<*mut Rec>>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<Rec>;
    let last = last.as_ptr() as *mut RandomAccessIterator<Rec>;
    let allocator = allocator.as_ptr() as *const CxxAllocator<*mut Rec>;
    object!(
        result,
        CxxVector<*mut Rec>,
        |result| Constructor::construct(result, ((allocator).bind_lvalue_const(),))
    );
    vector_reserve_range_25(
        LvalueRef::bind(&mut result),
        LvalueRef::bind(first),
        LvalueRef::bind(last),
        ForwardIteratorTag,
    );
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            &mut *CxxVector::emplace_back(
                (&mut result).bind_lvalue(),
                (<LvalueRef<Rec>>::bind(
                    &mut (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                        as *mut Rec)),
                ),),
            );
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    Constructor::construct(__return, ((&mut result).bind_rvalue(),));
    return;
}
pub unsafe fn vector_construct_values_4(
    __return: *mut CxxVector<*mut Rec>,
    first: ParameterObject<RandomAccessIterator<Rec>>,
    last: ParameterObject<RandomAccessIterator<Rec>>,
    allocator: LvalueRef<Const<CxxAllocator<*mut Rec>>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<Rec>;
    let last = last.as_ptr() as *mut RandomAccessIterator<Rec>;
    let allocator = allocator.as_ptr() as *const CxxAllocator<*mut Rec>;
    object!(
        result,
        CxxVector<*mut Rec>,
        |result| Constructor::construct(result, ((allocator).bind_lvalue_const(),))
    );
    vector_reserve_range_27(
        LvalueRef::bind(&mut result),
        LvalueRef::bind(first),
        LvalueRef::bind(last),
        ForwardIteratorTag,
    );
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            &mut *CxxVector::emplace_back(
                (&mut result).bind_lvalue(),
                (<LvalueRef<Const<Rec>>>::bind(
                    &(*((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                        as *const Rec)),
                ),),
            );
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    Constructor::construct(__return, ((&mut result).bind_rvalue(),));
    return;
}
pub unsafe fn vector_assign_values_7(
    self_: LvalueRef<CxxVector<*mut Rec>>,
    mut first : std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____,
    mut last : std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____,
) {
    let self_ = self_.as_ptr() as *mut CxxVector<*mut Rec>;
    CxxVector::clear((self_).bind_lvalue());
    vector_reserve_range_23(
        LvalueRef::bind(self_),
        LvalueRef::bind(&first),
        LvalueRef::bind(&last),
        ForwardIteratorTag,
    );
    'loop_: while {
        let _a: *const std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____  = & first ;
        operator_ne_1(LvalueRef::bind(_a), LvalueRef::bind(&last))
    } {
        'for_body: {
            &mut *CxxVector::emplace_back((self_ ).bind_lvalue(), (<LvalueRef<Rec >>::bind(& mut ( * ((std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____ :: operator_deref ( LvalueRef::bind(&raw const first ) , ) ).as_ptr() as *mut Rec ) ) ),)) ;
        }
        std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____ :: operator_inc_8 ( LvalueRef::bind(&raw mut first ) , ) ;
    }
}
pub unsafe fn distance_between_29(
    mut first : std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____,
    mut last : std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____,
    mut _a2: RandomAccessIteratorTag,
) -> isize {
    return {
        let _a: *const std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____  = & last ;
        operator_sub_2(LvalueRef::bind(_a), LvalueRef::bind(&first))
    };
}
pub unsafe fn distance_between_30(
    first: ParameterObject<RandomAccessIterator<Rec>>,
    last: ParameterObject<RandomAccessIterator<Rec>>,
    mut _a2: RandomAccessIteratorTag,
) -> isize {
    let first = first.as_ptr() as *mut RandomAccessIterator<Rec>;
    let last = last.as_ptr() as *mut RandomAccessIterator<Rec>;
    return {
        let mut __r: isize = 0;
        Subtraction::subtraction(
            &raw mut __r,
            (last).bind_lvalue_const(),
            (first).bind_lvalue_const(),
        );
        __r
    };
}
pub unsafe fn distance_between_31(
    first: ParameterObject<RandomAccessIterator<Rec>>,
    last: ParameterObject<RandomAccessIterator<Rec>>,
    mut _a2: RandomAccessIteratorTag,
) -> isize {
    let first = first.as_ptr() as *mut RandomAccessIterator<Rec>;
    let last = last.as_ptr() as *mut RandomAccessIterator<Rec>;
    return {
        let mut __r: isize = 0;
        Subtraction::subtraction(
            &raw mut __r,
            (last).bind_lvalue_const(),
            (first).bind_lvalue_const(),
        );
        __r
    };
}
pub unsafe fn distance_24(
    mut first : std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____,
    mut last : std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____,
) -> isize {
    return distance_between_29(first.clone(), last.clone(), RandomAccessIteratorTag);
}
pub unsafe fn distance_26(
    first: ParameterObject<RandomAccessIterator<Rec>>,
    last: ParameterObject<RandomAccessIterator<Rec>>,
) -> isize {
    let first = first.as_ptr() as *mut RandomAccessIterator<Rec>;
    let last = last.as_ptr() as *mut RandomAccessIterator<Rec>;
    {
        temporary!(__tmp_20: RandomAccessIterator<Rec> = ZeroInitialization::zero_init());
        temporary!(__tmp_21: RandomAccessIterator<Rec> = ZeroInitialization::zero_init());
        return {
            temporary!(
                __tmp_20,
                Constructor::construct(&raw mut __tmp_20, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_21,
                Constructor::construct(&raw mut __tmp_21, ((last).bind_lvalue_const(),))
            );
            distance_between_30(
                ParameterObject::bind(&mut __tmp_20),
                ParameterObject::bind(&mut __tmp_21),
                RandomAccessIteratorTag,
            )
        };
    };
}
pub unsafe fn distance_28(
    first: ParameterObject<RandomAccessIterator<Rec>>,
    last: ParameterObject<RandomAccessIterator<Rec>>,
) -> isize {
    let first = first.as_ptr() as *mut RandomAccessIterator<Rec>;
    let last = last.as_ptr() as *mut RandomAccessIterator<Rec>;
    {
        temporary!(__tmp_22: RandomAccessIterator<Rec> = ZeroInitialization::zero_init());
        temporary!(__tmp_23: RandomAccessIterator<Rec> = ZeroInitialization::zero_init());
        return {
            temporary!(
                __tmp_22,
                Constructor::construct(&raw mut __tmp_22, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_23,
                Constructor::construct(&raw mut __tmp_23, ((last).bind_lvalue_const(),))
            );
            distance_between_31(
                ParameterObject::bind(&mut __tmp_22),
                ParameterObject::bind(&mut __tmp_23),
                RandomAccessIteratorTag,
            )
        };
    };
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Rec {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl ConversionFunction<*mut Self> for Rec {
    unsafe fn convert(__return: *mut *mut Self, from: RvalueRef<Self>) {
        let from = from.as_ptr() as *mut Self;
        __return.write((from).bind_lvalue().as_ptr());
    }
}
impl Swappable for std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____ { unsafe fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t =  t.as_ptr() as *mut Self  ; let u =  u.as_ptr() as *mut Self  ; swap((t ).bind_lvalue(), (u ).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____ { type IndirectionResult = LvalueRef<Rec >; unsafe fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<Rec > { let a =  a.as_ptr() as *const Self  ; LvalueRef ::bind ( & mut ( * ((Self :: operator_deref ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *mut Rec ) ) ) } }
impl PrefixIncrement<LvalueRef<Self >> for std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____ { type PrefixIncrementResult = LvalueRef<Self >; unsafe fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a =  a.as_ptr() as *mut Self  ; LvalueRef ::bind ( & mut ( * ((Self :: operator_inc_8 ( LvalueRef::bind(&raw mut ( * a ) ) , ) ).as_ptr() as *mut Self ) ) ) } }
impl PostfixIncrement<LvalueRef<Self >> for std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____ { type PostfixIncrementResult = Self ; unsafe fn postfix_increment ( __return: *mut Self , a: LvalueRef<Self >, ) { let a =  a.as_ptr() as *mut Self  ; __return .write ( Self :: operator_post_inc_9 ( LvalueRef::bind(&raw mut ( * a ) ) , 0 , ) ) ;
} }
impl Constructor<(RvalueRef<Self>,)> for Rec {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____ { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args =  args.as_ptr() as *const Self  ; __return .write ( ( * args ) .clone() ) ;
} }
impl Cpp17EqualityComparable<Self , LvalueRef<Const<Self >>, LvalueRef<Const<Self >>> for std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____ { type EqualResult = bool ; unsafe fn equal ( __return: *mut bool , a: LvalueRef<Const<Self >>, b: LvalueRef<Const<Self >>, ) { let a =  a.as_ptr() as *const Self  ; let b =  b.as_ptr() as *const Self  ; __return .write (   { let _a: *const Self  = a ; operator_eq_0 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( b ) , ) }   ) ;
} }
impl NotEqualComparable<Self , LvalueRef<Const<Self >>, LvalueRef<Const<Self >>> for std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____ { type NotEqualResult = bool ; unsafe fn not_equal ( __return: *mut bool , a: LvalueRef<Const<Self >>, b: LvalueRef<Const<Self >>, ) { let a =  a.as_ptr() as *const Self  ; let b =  b.as_ptr() as *const Self  ; __return .write (   { let _a: *const Self  = a ; operator_ne_1 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( b ) , ) }   ) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std_reverse_iterator___gnu_cxx___normal_iterator_Rec_ptr__std_vector_Rec__std_allocator_Rec____ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args =  args.as_ptr() as *mut Self  ; __return .write ( ( * args ) .clone() ) ;
} }
pub struct OrphanRuleMarker;
impl Cpp17EmplaceConstructible<CxxAllocator<*mut Rec>, (LvalueRef<Rec>,), OrphanRuleMarker>
    for *mut Rec
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<*mut Rec>>,
        p: *mut *mut Rec,
        __args: (LvalueRef<Rec>,),
    ) {
        let (args,) = __args;
        let a = a.as_ptr() as *mut CxxAllocator<*mut Rec>;
        let args = args.as_ptr() as *mut Rec;
        &({
            let __p: *mut *mut Rec = (p as *mut ::libc::c_void).cast();
            (__p).write((args).bind_lvalue().as_ptr());
            __p
        });
    }
}
impl Cpp17EmplaceConstructible<CxxAllocator<*mut Rec>, (LvalueRef<Const<Rec>>,), OrphanRuleMarker>
    for *mut Rec
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<*mut Rec>>,
        p: *mut *mut Rec,
        __args: (LvalueRef<Const<Rec>>,),
    ) {
        let (args,) = __args;
        let a = a.as_ptr() as *mut CxxAllocator<*mut Rec>;
        let args = args.as_ptr() as *const Rec;
        &({
            let __p: *mut *mut Rec = (p as *mut ::libc::c_void).cast();
            (__p).write((args).bind_lvalue_const().as_ptr() as *mut Rec);
            __p
        });
    }
}
impl Constructor<(LvalueRef<Self>,)> for Rec {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
