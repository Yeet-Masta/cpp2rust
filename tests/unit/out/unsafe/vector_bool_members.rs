#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
impl std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ { pub unsafe fn constructor_3_1(this: *mut Self, other: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>, ) { let other =  other.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ; { temporary!(__tmp_0: RandomAccessIterator<i32> = ZeroInitialization::zero_init());Constructor::construct( &raw mut (*this).base_ , ((temporary!(__tmp_0, std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::base ( LvalueRef::bind(&raw const ( * other ) ) , &raw mut __tmp_0 , ) )).bind_lvalue_const(),)) } ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____
{
    base_: RandomAccessIterator<i32>,
}
impl std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ { pub unsafe fn base ( this: LvalueRef<Const<Self>> , __return: *mut RandomAccessIterator<i32> , ) { let this =  this.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____  ; Constructor::construct( __return , ((& ( * this ) . base_ ).bind_lvalue_const(),)) ;
return ;
;
} }
impl IteratorTraits for std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ { type DifferenceType = isize ; type ValueType = i32 ; type Pointer = *const i32 ; type Reference = LvalueRef<Const<i32 >>; type IteratorCategory = RandomAccessIteratorTag ; }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____
{
    base_: RandomAccessIterator<i32>,
}
impl
    std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____
{
    pub unsafe fn constructor_2(this: *mut Self, base: ParameterObject<RandomAccessIterator<i32>>) {
        let base = base.as_ptr() as *mut RandomAccessIterator<i32>;
        Constructor::construct(&raw mut (*this).base_, ((base).bind_lvalue_const(),));
    }
    pub unsafe fn base(this: LvalueRef<Const<Self>>, __return: *mut RandomAccessIterator<i32>) {
        let this =  this.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ;
        Constructor::construct(__return, ((&(*this).base_).bind_lvalue_const(),));
        return;
    }
}
impl IteratorTraits for std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ { type DifferenceType = isize ; type ValueType = i32 ; type Pointer = *mut i32 ; type Reference = LvalueRef<i32 >; type IteratorCategory = RandomAccessIteratorTag ; }
pub unsafe fn operator_lt_0(
    a: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
    b: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ >>,
) -> bool {
    let a =  a.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ;
    let b =  b.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____  ;
    return {
        temporary!(__tmp_1: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_2: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_1, std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____::base ( LvalueRef::bind(&raw const ( * b ) ) , &raw mut __tmp_1 , ) );
            temporary!(__tmp_2, std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::base ( LvalueRef::bind(&raw const ( * a ) ) , &raw mut __tmp_2 , ) );
            __normal_iterator_operator_Less_1(
                LvalueRef::bind(&mut __tmp_1),
                LvalueRef::bind(&mut __tmp_2),
            )
        }
    };
}
pub unsafe fn operator_sub_2(
    a: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ >>,
    b: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
) -> isize {
    let a =  a.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____  ;
    let b =  b.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ;
    return {
        temporary!(__tmp_3: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_4: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_3, std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::base ( LvalueRef::bind(&raw const ( * b ) ) , &raw mut __tmp_3 , ) );
            temporary!(__tmp_4, std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____::base ( LvalueRef::bind(&raw const ( * a ) ) , &raw mut __tmp_4 , ) );
            __normal_iterator_operator_Minus_3(
                LvalueRef::bind(&mut __tmp_3),
                LvalueRef::bind(&mut __tmp_4),
            )
        }) as i64
    } as isize;
}
pub unsafe fn operator_sub_4(
    a: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ >>,
    b: LvalueRef<Const<std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____ >>,
) -> isize {
    let a =  a.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  ;
    let b =  b.as_ptr() as *const std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____  ;
    return {
        temporary!(__tmp_5: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_6: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_5, std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____::base ( LvalueRef::bind(&raw const ( * b ) ) , &raw mut __tmp_5 , ) );
            temporary!(__tmp_6, std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::base ( LvalueRef::bind(&raw const ( * a ) ) , &raw mut __tmp_6 , ) );
            __normal_iterator_operator_Minus_5(
                LvalueRef::bind(&mut __tmp_5),
                LvalueRef::bind(&mut __tmp_6),
            )
        }) as i64
    } as isize;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(x, CxxVector<bool>, |x| Constructor::construct(
        x,
        (
            (&mut (CxxInitializerList::new(&mut ([true, true,]) as *const bool, 2)))
                .bind_parameter_object(),
        )
    ));
    let mut r: *mut bool = {
        temporary!(__tmp_7: bool = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_7 = false);
            vector_emplace_back_6(LvalueRef::bind(&mut x), RvalueRef::bind(&mut __tmp_7))
        }
    };
    libc::printf(c"%d ".as_ptr() as *const libc::c_char, (*(r)) as i32);
    {
        *(r) = true;
        r
    };
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (*((x).element(2_usize))) as i32,
    );
    let mut i: RandomAccessIterator<bool> = {
        temporary!(__tmp_8: RandomAccessIterator<bool> = ZeroInitialization::zero_init());
        CxxVector::emplace(
            (&mut x).bind_lvalue(),
            (temporary!(
                __tmp_8,
                Constructor::construct(
                    &raw mut __tmp_8,
                    ((&mut ((x).begin())).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            false,
        )
    };
    libc::printf(
        c"%d %zu\n".as_ptr() as *const libc::c_char,
        (*(Indirection::indirection((&mut i).bind_lvalue_const()).as_ptr())) as i32,
        (x).size(),
    );
    object!(v, CxxVector<i32>, |v| Constructor::construct(
        v,
        (
            (&mut (CxxInitializerList::new(&mut ([1, 2, 3,]) as *const i32, 3)))
                .bind_parameter_object(),
        )
    ));
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (((v).data().cast_const()) == (&*(v).front())) as i32,
    );
    object!(w, CxxVector<i32>, |w| Constructor::construct(
        w,
        (
            (&mut (CxxInitializerList::new(&mut ([1, 2, 3,]) as *const i32, 3)))
                .bind_parameter_object(),
        )
    ));
    let mut a : std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ = vector_rbegin_7 ( LvalueRef ::bind ( & mut w ) , ) ;
    object!(b,  std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____  , |b| { temporary!(__tmp_9: std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____ = ZeroInitialization::zero_init());std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____::constructor_3_1(b, LvalueRef::bind(temporary!(__tmp_9 = vector_rend_8 ( LvalueRef ::bind ( & mut w ) , ) ) ))  });
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        ({
            let _a: *const std_reverse_iterator___gnu_cxx___normal_iterator_const_int_ptr__std_vector_int__std_allocator_int____  = & b ;
            operator_sub_2(LvalueRef::bind(_a), LvalueRef::bind(&a))
        }) as i32,
        ({
            let _a: *const std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  = & a ;
            operator_sub_4(LvalueRef::bind(_a), LvalueRef::bind(&b))
        }) as i32,
        ({
            let _a: *const std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  = & a ;
            operator_lt_0(LvalueRef::bind(_a), LvalueRef::bind(&b))
        }) as i32,
    );
    let mut c: RandomAccessIterator<i32> = (w).begin();
    object!(d, RandomAccessIterator<i32>, |d| Constructor::construct(
        d,
        ((&mut ((w).end())).bind_lvalue_const(),)
    ));
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (__normal_iterator_operator_Minus_5(LvalueRef::bind(&d), LvalueRef::bind(&c)) as i64)
            as i32,
        (__normal_iterator_operator_Minus_3(LvalueRef::bind(&c), LvalueRef::bind(&d)) as i64)
            as i32,
    );
    0
}
pub unsafe fn allocator_allocate_9(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut i32 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<i32>;
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_10(
    self_: LvalueRef<CxxAllocator<bool>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut bool {
    let self_ = self_.as_ptr() as *mut CxxAllocator<bool>;
    return <CxxAllocator<bool> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_11(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub unsafe fn allocator_max_size_12(_a0: LvalueRef<Const<CxxAllocator<bool>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<bool>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<bool>() as u64) as usize;
}
pub unsafe fn allocator_construct_13(
    _a0: LvalueRef<CxxAllocator<bool>>,
    mut object: *mut bool,
    args: LvalueRef<Const<bool>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<bool>;
    let args = args.as_ptr() as *const bool;
    {
        let __p: *mut bool = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_14(
    _a0: LvalueRef<CxxAllocator<bool>>,
    mut object: *mut bool,
    args: RvalueRef<bool>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<bool>;
    let args = args.as_ptr() as *mut bool;
    {
        let __p: *mut bool = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_15(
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
pub unsafe fn allocator_construct_16(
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
pub unsafe fn allocator_destroy_17(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
}
pub unsafe fn allocator_destroy_18(_a0: LvalueRef<CxxAllocator<bool>>, mut object: *mut bool) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<bool>;
}
pub unsafe fn __normal_iterator_operator_Less_1(
    a: LvalueRef<Const<RandomAccessIterator<i32>>>,
    b: LvalueRef<Const<RandomAccessIterator<i32>>>,
) -> bool {
    let a = a.as_ptr() as *const RandomAccessIterator<i32>;
    let b = b.as_ptr() as *const RandomAccessIterator<i32>;
    return (__normal_iterator_operator_Minus_5(LvalueRef::bind(a), LvalueRef::bind(b)) as i64)
        < (0_i64);
}
pub unsafe fn __normal_iterator_operator_Minus_3(
    a: LvalueRef<Const<RandomAccessIterator<i32>>>,
    b: LvalueRef<Const<RandomAccessIterator<i32>>>,
) -> isize {
    let a = a.as_ptr() as *const RandomAccessIterator<i32>;
    let b = b.as_ptr() as *const RandomAccessIterator<i32>;
    return {
        temporary!(__tmp_11: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_12: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_12,
                Constructor::construct(&raw mut __tmp_12, ((b).bind_lvalue_const(),))
            );
            match (temporary!(
                __tmp_11,
                Constructor::construct(&raw mut __tmp_11, ((a).bind_lvalue_const(),))
            ) as *const RandomAccessIterator<i32>,)
            {
                (__tmp_10,) => {
                    let mut __r: isize = 0;
                    Subtraction::subtraction(
                        &raw mut __r,
                        (__tmp_10).bind_lvalue_const(),
                        (&mut __tmp_12).bind_lvalue_const(),
                    );
                    __r
                }
            }
        }
    };
}
pub unsafe fn __normal_iterator_operator_Minus_5(
    a: LvalueRef<Const<RandomAccessIterator<i32>>>,
    b: LvalueRef<Const<RandomAccessIterator<i32>>>,
) -> isize {
    let a = a.as_ptr() as *const RandomAccessIterator<i32>;
    let b = b.as_ptr() as *const RandomAccessIterator<i32>;
    return {
        temporary!(__tmp_14: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_15: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_15,
                Constructor::construct(&raw mut __tmp_15, ((a).bind_lvalue_const(),))
            );
            match (temporary!(
                __tmp_14,
                Constructor::construct(&raw mut __tmp_14, ((b).bind_lvalue_const(),))
            ) as *const RandomAccessIterator<i32>,)
            {
                (__tmp_13,) => {
                    let mut __r: isize = 0;
                    Subtraction::subtraction(
                        &raw mut __r,
                        (&mut __tmp_15).bind_lvalue_const(),
                        (__tmp_13).bind_lvalue_const(),
                    );
                    __r
                }
            }
        }
    };
}
pub unsafe fn vector_rbegin_7(
    self_: LvalueRef<CxxVector<i32>>,
) -> std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____
{
    let self_ = self_.as_ptr() as *mut CxxVector<i32>;
    {
        temporary!(__tmp_16: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        return {
            let mut __v: std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  = ZeroInitialization::zero_init();
            std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_16 = (  * self_   ).end() )) ) ;
            __v
        };
    };
}
pub unsafe fn vector_rend_8(
    self_: LvalueRef<CxxVector<i32>>,
) -> std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____
{
    let self_ = self_.as_ptr() as *mut CxxVector<i32>;
    {
        temporary!(__tmp_17: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        return {
            let mut __v: std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____  = ZeroInitialization::zero_init();
            std_reverse_iterator___gnu_cxx___normal_iterator_int_ptr__std_vector_int__std_allocator_int____::constructor_2(&raw mut __v, ParameterObject::bind(temporary!(__tmp_17 = (  * self_   ).begin() )) ) ;
            __v
        };
    };
}
pub unsafe fn vector_emplace_back_6(
    self_: LvalueRef<CxxVector<bool>>,
    args: RvalueRef<bool>,
) -> *mut bool {
    let self_ = self_.as_ptr() as *mut CxxVector<bool>;
    let args = args.as_ptr() as *mut bool;
    CxxVector::push_back((self_).bind_lvalue(), *args);
    return (*self_).back();
}
pub unsafe fn __cpp2rust_init_globals() {}
