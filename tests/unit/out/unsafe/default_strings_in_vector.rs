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
pub struct std_reverse_iterator_const_wchar_t_ptr_ {
    base_: *const i32,
}
impl std_reverse_iterator_const_wchar_t_ptr_ {}
impl IteratorTraits for std_reverse_iterator_const_wchar_t_ptr_ {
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
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_wchar_t_ptr_ {
    base_: *mut i32,
}
impl std_reverse_iterator_wchar_t_ptr_ {}
impl IteratorTraits for std_reverse_iterator_wchar_t_ptr_ {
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
pub struct std_basic_string_view_wchar_t__std_char_traits_wchar_t__ {
    data_: *const i32,
    size_: usize,
}
impl std_basic_string_view_wchar_t__std_char_traits_wchar_t__ {
    pub unsafe fn constructor_3(this: *mut Self, mut chars: *const i32, mut n: usize) {
        (&raw mut (*this).data_).write(chars);
        (&raw mut (*this).size_).write(n);
    }
}
impl std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    pub unsafe fn constructor_12_1(
        this: *mut Self,
        mut first: *const libc::c_char,
        mut last: *const libc::c_char,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(
            this,
            LvalueRef::bind(allocator),
        );
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_61_const_char_ptr_void ( LvalueRef::bind(this ) , first , last , ) ;
    }
}
pub static mut npos_1: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 as usize });
pub type anon_2 = usize;
pub const anon_2___local: anon_2 = 3;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    data_: *mut i32,
    size_: usize,
    capacity_: usize,
    empty_: i32,
    allocator_: CxxAllocator<i32>,
}
impl std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).data_).write(std::ptr::null_mut());
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).empty_).write(0_i32);
        (&raw mut (*this).allocator_).write(CxxAllocator::zero_init());
    }
    pub unsafe fn constructor_2(this: *mut Self, allocator: LvalueRef<Const<CxxAllocator<i32>>>) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
        (&raw mut (*this).data_).write(std::ptr::null_mut());
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).empty_).write(0_i32);
        (&raw mut (*this).allocator_).write(Default::default());
    }
    pub unsafe fn constructor_9(
        this: *mut Self,
        mut chars: *const i32,
        mut n: usize,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(
            this,
            LvalueRef::bind(allocator),
        );
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56(
            LvalueRef::bind(this),
            chars,
            n,
        );
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return (*this).size_;
    }
    pub unsafe fn max_size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return (((18446744073709551615 as usize).wrapping_div(2_usize) as u64)
            .wrapping_div(::std::mem::size_of::<i32>() as u64) as u64)
            .wrapping_sub(1_u64) as usize;
    }
    pub unsafe fn capacity(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return if ((*this).capacity_) > (anon_2___local as usize) {
            (*this).capacity_
        } else {
            anon_2___local as usize
        };
    }
    pub unsafe fn append_56(
        this: LvalueRef<Self>,
        mut chars: *const i32,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        if (n) > (((*this).capacity_).wrapping_sub((*this).size_)) {
            let mut old_capacity: usize = (*this).capacity_;
            let mut old: *mut i32 = {
                let _n: usize = ((*this).size_).wrapping_add(n);
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__grow(
                    LvalueRef::bind(this),
                    _n,
                )
            };
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                (*this).data_.offset(((*this).size_) as isize),
                chars,
                n,
            );
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__deallocate ( LvalueRef::bind(this ) , old , old_capacity , ) ;
        } else {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                (*this).data_.offset(((*this).size_) as isize),
                chars,
                n,
            );
        }
        if (n) != (0_usize) {
            {
                let _n: usize = ((*this).size_).wrapping_add(n);
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size ( LvalueRef::bind(this ) , _n , )
            };
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn append_58(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        let other = other.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return LvalueRef ::bind (  (  { let __object = this ; let _chars: *const i32  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind(&raw const ( * other ) ) , ) ; let _n: usize  = ( * other ) . size_ ; std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56 ( LvalueRef::bind(__object) , _chars , _n , ) }   ).as_ptr() as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__   ) ;
    }
    pub unsafe fn append_60(
        this: LvalueRef<Self>,
        mut n: usize,
        mut c: i32,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        if (n) > (((*this).capacity_).wrapping_sub((*this).size_)) {
            {
                let __object = this;
                let _n: usize = {
                    let _n: usize = ((*this).size_).wrapping_add(n);
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__next_capacity ( LvalueRef::bind(( this ) .cast_const() ) , _n , )
                };
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__reallocate ( LvalueRef::bind(__object) , _n , )
            };
        }
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (n) {
                'for_body: {
                    (*(*this)
                        .data_
                        .offset((((*this).size_).wrapping_add(i)) as isize)) = c;
                }
                i.prefix_inc();
            }
        }
        if (n) != (0_usize) {
            {
                let _n: usize = ((*this).size_).wrapping_add(n);
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size ( LvalueRef::bind(this ) , _n , )
            };
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_add_assign_67(
        this: LvalueRef<Self>,
        mut c: i32,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return LvalueRef::bind(
            (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_60(
                LvalueRef::bind(this),
                1_usize,
                c,
            ))
            .as_ptr()
                as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        );
    }
    pub unsafe fn push_back(this: LvalueRef<Self>, mut c: i32) {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_60(
            LvalueRef::bind(this),
            1_usize,
            c,
        );
    }
    pub unsafe fn c_str(this: LvalueRef<Const<Self>>) -> *const i32 {
        let this = this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind(this ) , ) ;
    }
    pub unsafe fn data_113(this: LvalueRef<Const<Self>>) -> *const i32 {
        let this = this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return if !((*this).data_).is_null() {
            ((*this).data_).cast_const()
        } else {
            &(*this).empty_ as *const i32
        };
    }
    unsafe fn __copy(mut to: *mut i32, mut from: *const i32, mut n: usize) {
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (n) {
                'for_body: {
                    (*to.offset((i) as isize)) = *from.offset((i) as isize);
                }
                i.prefix_inc();
            }
        }
    }
    unsafe fn __set_size(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        (*this).size_ = n;
        if !((*this).data_).is_null() {
            (*(*this).data_.offset((n) as isize)) = 0_i32;
        }
    }
    unsafe fn __allocate(this: LvalueRef<Self>, mut n: usize) -> *mut i32 {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        {
            return Box::leak(
                (0..(n).wrapping_add(1_usize))
                    .map(|_| 0_i32)
                    .collect::<Box<[i32]>>(),
            )
            .as_mut_ptr();
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __deallocate(this: LvalueRef<Self>, mut allocated: *mut i32, mut n: usize) {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        {
            {
                let __p = allocated;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                            / ::std::mem::size_of::<i32>(),
                    )))
                }
            };
        }
    }
    unsafe fn __next_capacity(this: LvalueRef<Const<Self>>, mut n: usize) -> usize {
        let this = this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        if   ( n ) > ( std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::max_size ( LvalueRef::bind(this ) , ) )   { std::process::abort() ;
}
        return if ((n) < ((2_usize).wrapping_mul(
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::capacity(
                LvalueRef::bind(this),
            ),
        ))) && ((n) > (anon_2___local as usize))
        {
            ( 2_usize ) . wrapping_mul ( std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::capacity ( LvalueRef::bind(this ) , ) )
        } else {
            n
        };
    }
    unsafe fn __grow(this: LvalueRef<Self>, mut n: usize) -> *mut i32 {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        let mut capacity : usize = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__next_capacity ( LvalueRef::bind(( this ) .cast_const() ) , n , ) ;
        let mut grown: *mut i32 =
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__allocate(
                LvalueRef::bind(this),
                capacity,
            );
        {
            let _from: *const i32 = ((*this).data_).cast_const();
            let _n: usize = (*this).size_;
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                grown, _from, _n,
            )
        };
        (*this).capacity_ = capacity;
        let mut old: *mut i32 = (*this).data_;
        (*this).data_ = grown;
        return old;
    }
    unsafe fn __reallocate(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        let mut moved: *mut i32 =
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__allocate(
                LvalueRef::bind(this),
                n,
            );
        {
            let _from: *const i32 = ((*this).data_).cast_const();
            let _n: usize = (*this).size_;
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                moved, _from, _n,
            )
        };
        {
            let _allocated: *mut i32 = (*this).data_;
            let _n: usize = (*this).capacity_;
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__deallocate ( LvalueRef::bind(this ) , _allocated , _n , )
        };
        (*this).data_ = moved;
        (*this).capacity_ = n;
    }
    pub unsafe fn append_61_const_char_ptr_void(
        this: LvalueRef<Self>,
        mut first: *const libc::c_char,
        mut last: *const libc::c_char,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        object!(chars, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1());
        'loop_: while (first) != (last) {
            'for_body: {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back ( LvalueRef::bind(&raw mut chars ) ,   ( * first ) as i32   , ) ;
            }
            first.prefix_inc();
        }
        return LvalueRef::bind(
            (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_58(
                LvalueRef::bind(this),
                LvalueRef::bind(&chars),
            ))
            .as_ptr()
                as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        );
    }
}
impl Destructible for std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        {
            let _allocated: *mut i32 = (*this).data_;
            let _n: usize = (*this).capacity_;
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__deallocate ( LvalueRef::bind(this ) , _allocated , _n , )
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(v, CxxVector<Vec<libc::c_char>>, |v| Constructor::construct(
        v,
        (3_usize,)
    ));
    match (&mut *(v).element(1_usize) as *mut Vec<libc::c_char>,) {
        (__tmp_0,) => {
            let mut __s =
                ::std::slice::from_raw_parts(c"k".as_ptr(), libc::strlen(c"k".as_ptr())).to_vec();
            __s.push(0);
            (*__tmp_0) = __s;
        }
    };
    CxxVector::resize((&mut v).bind_lvalue(), 5_usize);
    {
        match (match ({
            (*libcc2rs::cout_unsafe()).put(((v).size()) as u64);
            &raw mut (*libcc2rs::cout_unsafe())
        } as *mut Stream,)
        {
            (__tmp_2,) => {
                (*__tmp_2).put_str(&string_bytes(&(*(v).element(1_usize))));
                &raw mut (*__tmp_2)
            }
        } as *mut Stream,)
        {
            (__tmp_1,) => {
                (*__tmp_1).put((*(v).element(4_usize)).len() <= 1);
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    object!(g, CxxVector<CxxVector<Vec<libc::c_char>>>, |g| {
        temporary!(__tmp_3: CxxVector<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        Constructor::construct(
            g,
            (
                2_usize,
                (temporary!(
                    __tmp_3,
                    Constructor::construct(&raw mut __tmp_3, (2_usize,))
                ))
                .bind_lvalue_const(),
            ),
        )
    });
    match (&mut *(*(g).element(1_usize)).element(1_usize) as *mut Vec<libc::c_char>,) {
        (__tmp_4,) => {
            (*__tmp_4).append_chars(&['c' as libc::c_char]);
        }
    };
    {
        match ({
            (*libcc2rs::cout_unsafe())
                .put_str(&string_bytes(&(*(*(g).element(1_usize)).element(1_usize))));
            &raw mut (*libcc2rs::cout_unsafe())
        } as *mut Stream,)
        {
            (__tmp_5,) => {
                (*__tmp_5).put(((*(*(g).element(0_usize)).element(1_usize)).len() - 1) as u64);
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    0
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct S0 {
    pub a: Vec<libc::c_char>,
    pub b: i32,
}
impl S0 {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<S0>) {
        let _a0 = _a0.as_ptr() as *mut S0;
        (&raw mut (*this).a).write(std::mem::replace(&mut (*_a0).a, vec![0]));
        (&raw mut (*this).b).write((*_a0).b);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).a).write(vec![0]);
        (&raw mut (*this).b).write(0_i32);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct S1 {
    pub v: CxxVector<i32>,
}
impl S1 {
    pub unsafe fn constructor_1(this: *mut Self) {
        Constructor::construct(&raw mut (*this).v, ());
        CxxVector::push_back((&mut (*this).v).bind_lvalue(), 7);
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<S1>) {
        let _a0 = _a0.as_ptr() as *mut S1;
        Constructor::construct(&raw mut (*this).v, ((&mut (*_a0).v).bind_rvalue(),));
    }
}
pub unsafe fn f0_4() -> i32 {
    object!(x, CxxVector<CxxVector<i32>>, |x| Constructor::construct(
        x,
        (3_usize,)
    ));
    CxxVector::push_back((&mut *(x).element(2_usize)).bind_lvalue(), 4);
    CxxVector::resize((&mut x).bind_lvalue(), 4_usize);
    object!(s, CxxVector<S0>, |s| Constructor::construct(s, (2_usize,)));
    CxxVector::resize((&mut s).bind_lvalue(), 3_usize);
    match (&mut (*(s).element(2_usize)).a as *mut Vec<libc::c_char>,) {
        (__tmp_6,) => {
            let mut __s =
                ::std::slice::from_raw_parts(c"q".as_ptr(), libc::strlen(c"q".as_ptr())).to_vec();
            __s.push(0);
            (*__tmp_6) = __s;
        }
    };
    object!(t, CxxVector<S1>, |t| Constructor::construct(t, (2_usize,)));
    CxxVector::resize((&mut t).bind_lvalue(), 3_usize);
    object!(p, CxxVector<(Vec<libc::c_char>, i32)>, |p| {
        Constructor::construct(p, (2_usize,))
    });
    CxxVector::resize((&mut p).bind_lvalue(), 3_usize);
    match (&mut (*(p).element(2_usize)).0 as *mut Vec<libc::c_char>,) {
        (__tmp_7,) => {
            let __s =
                ::std::slice::from_raw_parts(c"w".as_ptr(), libc::strlen(c"w".as_ptr())).to_vec();
            (*__tmp_7).append_chars(&__s);
        }
    };
    object!(
        w,
        CxxVector<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        |w| Constructor::construct(w, (2_usize,))
    );
    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ :: operator_add_assign_67 ( LvalueRef::bind(&raw mut (*(w ).element( 1_usize  )) ) ,   120 as i32   , ) ;
    {
        match (match (match (match (match (match (match ({
            let mut __tmp_15 = { *(*(x).element(2_usize)).element(0_usize) };
            {
                (*libcc2rs::cout_unsafe()).put(__tmp_15);
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream,)
        {
            (__tmp_14,) => {
                (*__tmp_14).put(((x).size()) as u64);
                &raw mut (*__tmp_14)
            }
        } as *mut Stream,)
        {
            (__tmp_13,) => {
                (*__tmp_13).put_str(&string_bytes(&(*(s).element(2_usize)).a));
                &raw mut (*__tmp_13)
            }
        } as *mut Stream,)
        {
            (__tmp_12,) => {
                (*__tmp_12).put((((*(s).element(1_usize)).a).len() - 1) as u64);
                &raw mut (*__tmp_12)
            }
        } as *mut Stream,)
        {
            (__tmp_11,) => {
                (*__tmp_11).put((*(s).element(1_usize)).b);
                &raw mut (*__tmp_11)
            }
        } as *mut Stream,)
        {
            (__tmp_10,) => {
                (*__tmp_10).put(*((*(t).element(2_usize)).v).element(0_usize));
                &raw mut (*__tmp_10)
            }
        } as *mut Stream,)
        {
            (__tmp_9,) => {
                (*__tmp_9).put_str(&string_bytes(&(*(p).element(2_usize)).0));
                &raw mut (*__tmp_9)
            }
        } as *mut Stream,)
        {
            (__tmp_8,) => {
                (  * __tmp_8   ).put(   std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::size ( LvalueRef::bind(&raw const (*(w ).element( 1_usize  )) ) , ) as u64    );
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    return 0;
}
pub static mut g0_5: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { f0_4() });
pub unsafe fn allocator_allocate_7(
    self_: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut Vec<libc::c_char> {
    let self_ = self_.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    return <CxxAllocator<Vec<libc::c_char>> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_8(
    self_: LvalueRef<CxxAllocator<CxxVector<Vec<libc::c_char>>>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut CxxVector<Vec<libc::c_char>> {
    let self_ = self_.as_ptr() as *mut CxxAllocator<CxxVector<Vec<libc::c_char>>>;
    return <CxxAllocator<CxxVector<Vec<libc::c_char>>> as Cpp17Allocator>::allocate(
        (self_).bind_lvalue(),
        n,
    );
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
    self_: LvalueRef<CxxAllocator<CxxVector<i32>>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut CxxVector<i32> {
    let self_ = self_.as_ptr() as *mut CxxAllocator<CxxVector<i32>>;
    return <CxxAllocator<CxxVector<i32>> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_11(
    self_: LvalueRef<CxxAllocator<S0>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut S0 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<S0>;
    return <CxxAllocator<S0> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_12(
    self_: LvalueRef<CxxAllocator<S1>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut S1 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<S1>;
    return <CxxAllocator<S1> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_13(
    self_: LvalueRef<CxxAllocator<(Vec<libc::c_char>, i32)>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut (Vec<libc::c_char>, i32) {
    let self_ = self_.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, i32)>;
    return <CxxAllocator<(Vec<libc::c_char>, i32)> as Cpp17Allocator>::allocate(
        (self_).bind_lvalue(),
        n,
    );
}
pub unsafe fn allocator_allocate_14(
    self_: LvalueRef<
        CxxAllocator<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    let self_ = self_.as_ptr()
        as *mut CxxAllocator<
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        >;
    return <CxxAllocator<
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
    > as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_15(
    _a0: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<Vec<libc::c_char>>() as u64) as usize;
}
pub unsafe fn allocator_max_size_16(
    _a0: LvalueRef<Const<CxxAllocator<CxxVector<Vec<libc::c_char>>>>>,
) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<CxxVector<Vec<libc::c_char>>>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<CxxVector<Vec<libc::c_char>>>() as u64)
        as usize;
}
pub unsafe fn allocator_max_size_17(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub unsafe fn allocator_max_size_18(_a0: LvalueRef<Const<CxxAllocator<CxxVector<i32>>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<CxxVector<i32>>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<CxxVector<i32>>() as u64) as usize;
}
pub unsafe fn allocator_max_size_19(_a0: LvalueRef<Const<CxxAllocator<S0>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<S0>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<S0>() as u64) as usize;
}
pub unsafe fn allocator_max_size_20(_a0: LvalueRef<Const<CxxAllocator<S1>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<S1>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<S1>() as u64) as usize;
}
pub unsafe fn allocator_max_size_21(
    _a0: LvalueRef<Const<CxxAllocator<(Vec<libc::c_char>, i32)>>>,
) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<(Vec<libc::c_char>, i32)>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<(Vec<libc::c_char>, i32)>() as u64)
        as usize;
}
pub unsafe fn allocator_max_size_22(
    _a0: LvalueRef<
        Const<
            CxxAllocator<
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
            >,
        >,
    >,
) -> usize {
    let _a0 = _a0.as_ptr()
        as *const CxxAllocator<
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        >;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(
        ::std::mem::size_of::<
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        >() as u64,
    ) as usize;
}
pub unsafe fn allocator_construct_23(
    _a0: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut object: *mut Vec<libc::c_char>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    {
        let __p: *mut Vec<libc::c_char> = (object as *mut ::libc::c_void).cast();
        (__p).write(vec![0]);
        __p
    };
}
pub unsafe fn allocator_construct_24(
    _a0: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut object: *mut Vec<libc::c_char>,
    args: RvalueRef<Vec<libc::c_char>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    let args = args.as_ptr() as *mut Vec<libc::c_char>;
    {
        let __p: *mut Vec<libc::c_char> = (object as *mut ::libc::c_void).cast();
        (__p).write(std::mem::replace(&mut (*args), vec![0]));
        __p
    };
}
pub unsafe fn allocator_construct_25(
    _a0: LvalueRef<CxxAllocator<CxxVector<Vec<libc::c_char>>>>,
    mut object: *mut CxxVector<Vec<libc::c_char>>,
    args: LvalueRef<Const<CxxVector<Vec<libc::c_char>>>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<CxxVector<Vec<libc::c_char>>>;
    let args = args.as_ptr() as *const CxxVector<Vec<libc::c_char>>;
    {
        let __p: *mut CxxVector<Vec<libc::c_char>> = (object as *mut ::libc::c_void).cast();
        Constructor::construct(__p, ((args).bind_lvalue_const(),));
        __p
    };
}
pub unsafe fn allocator_construct_26(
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
pub unsafe fn allocator_construct_27(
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
pub unsafe fn allocator_construct_28(
    _a0: LvalueRef<CxxAllocator<CxxVector<i32>>>,
    mut object: *mut CxxVector<i32>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<CxxVector<i32>>;
    {
        let __p: *mut CxxVector<i32> = (object as *mut ::libc::c_void).cast();
        Constructor::construct(__p, ());
        __p
    };
}
pub unsafe fn allocator_construct_29(
    _a0: LvalueRef<CxxAllocator<CxxVector<i32>>>,
    mut object: *mut CxxVector<i32>,
    args: RvalueRef<CxxVector<i32>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<CxxVector<i32>>;
    let args = args.as_ptr() as *mut CxxVector<i32>;
    {
        let __p: *mut CxxVector<i32> = (object as *mut ::libc::c_void).cast();
        Constructor::construct(__p, ((args).bind_rvalue(),));
        __p
    };
}
pub unsafe fn allocator_construct_30(_a0: LvalueRef<CxxAllocator<S0>>, mut object: *mut S0) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<S0>;
    {
        let __p: *mut S0 = (object as *mut ::libc::c_void).cast();
        S0::constructor_1(__p);
        __p
    };
}
pub unsafe fn allocator_construct_31(
    _a0: LvalueRef<CxxAllocator<S0>>,
    mut object: *mut S0,
    args: RvalueRef<S0>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<S0>;
    let args = args.as_ptr() as *mut S0;
    {
        let __p: *mut S0 = (object as *mut ::libc::c_void).cast();
        S0::constructor_3(__p, RvalueRef::bind(args));
        __p
    };
}
pub unsafe fn allocator_construct_32(_a0: LvalueRef<CxxAllocator<S1>>, mut object: *mut S1) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<S1>;
    {
        let __p: *mut S1 = (object as *mut ::libc::c_void).cast();
        S1::constructor_1(__p);
        __p
    };
}
pub unsafe fn allocator_construct_33(
    _a0: LvalueRef<CxxAllocator<S1>>,
    mut object: *mut S1,
    args: RvalueRef<S1>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<S1>;
    let args = args.as_ptr() as *mut S1;
    {
        let __p: *mut S1 = (object as *mut ::libc::c_void).cast();
        S1::constructor_4(__p, RvalueRef::bind(args));
        __p
    };
}
pub unsafe fn allocator_construct_34(
    _a0: LvalueRef<CxxAllocator<(Vec<libc::c_char>, i32)>>,
    mut object: *mut (Vec<libc::c_char>, i32),
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, i32)>;
    {
        let __p: *mut (Vec<libc::c_char>, i32) = (object as *mut ::libc::c_void).cast();
        (__p).write((vec![0], 0_i32));
        __p
    };
}
pub unsafe fn allocator_construct_35(
    _a0: LvalueRef<CxxAllocator<(Vec<libc::c_char>, i32)>>,
    mut object: *mut (Vec<libc::c_char>, i32),
    args: RvalueRef<(Vec<libc::c_char>, i32)>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, i32)>;
    let args = args.as_ptr() as *mut (Vec<libc::c_char>, i32);
    {
        let __p: *mut (Vec<libc::c_char>, i32) = (object as *mut ::libc::c_void).cast();
        Constructor::construct(__p, ((args).bind_rvalue(),));
        __p
    };
}
pub unsafe fn allocator_construct_36(
    _a0: LvalueRef<
        CxxAllocator<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
    mut object: *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
) {
    let _a0 = _a0.as_ptr()
        as *mut CxxAllocator<
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        >;
    {
        let __p: *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ =
            (object as *mut ::libc::c_void).cast();
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1(
            __p,
        );
        __p
    };
}
pub unsafe fn allocator_construct_37(
    _a0: LvalueRef<CxxAllocator<CxxVector<Vec<libc::c_char>>>>,
    mut object: *mut CxxVector<Vec<libc::c_char>>,
    args: RvalueRef<CxxVector<Vec<libc::c_char>>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<CxxVector<Vec<libc::c_char>>>;
    let args = args.as_ptr() as *mut CxxVector<Vec<libc::c_char>>;
    {
        let __p: *mut CxxVector<Vec<libc::c_char>> = (object as *mut ::libc::c_void).cast();
        Constructor::construct(__p, ((args).bind_rvalue(),));
        __p
    };
}
pub unsafe fn allocator_construct_38(
    _a0: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut object: *mut Vec<libc::c_char>,
    args: LvalueRef<Const<Vec<libc::c_char>>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    let args = args.as_ptr() as *const Vec<libc::c_char>;
    {
        let __p: *mut Vec<libc::c_char> = (object as *mut ::libc::c_void).cast();
        (__p).write((*args).clone());
        __p
    };
}
pub unsafe fn allocator_destroy_39(
    _a0: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut object: *mut Vec<libc::c_char>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    Destructible::destroy(ReferenceBinding::bind_lvalue(object));
}
pub unsafe fn allocator_destroy_40(
    _a0: LvalueRef<CxxAllocator<CxxVector<Vec<libc::c_char>>>>,
    mut object: *mut CxxVector<Vec<libc::c_char>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<CxxVector<Vec<libc::c_char>>>;
    Destructible::destroy(ReferenceBinding::bind_lvalue(object));
}
pub unsafe fn allocator_destroy_41(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
}
pub unsafe fn allocator_destroy_42(
    _a0: LvalueRef<CxxAllocator<CxxVector<i32>>>,
    mut object: *mut CxxVector<i32>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<CxxVector<i32>>;
    Destructible::destroy(ReferenceBinding::bind_lvalue(object));
}
pub unsafe fn allocator_destroy_43(_a0: LvalueRef<CxxAllocator<S0>>, mut object: *mut S0) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<S0>;
    Destructible::destroy(ReferenceBinding::bind_lvalue(object));
}
pub unsafe fn allocator_destroy_44(_a0: LvalueRef<CxxAllocator<S1>>, mut object: *mut S1) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<S1>;
    Destructible::destroy(ReferenceBinding::bind_lvalue(object));
}
pub unsafe fn allocator_destroy_45(
    _a0: LvalueRef<CxxAllocator<(Vec<libc::c_char>, i32)>>,
    mut object: *mut (Vec<libc::c_char>, i32),
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<(Vec<libc::c_char>, i32)>;
    Destructible::destroy(ReferenceBinding::bind_lvalue(object));
}
pub unsafe fn allocator_destroy_46(
    _a0: LvalueRef<
        CxxAllocator<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
    mut object: *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
) {
    let _a0 = _a0.as_ptr()
        as *mut CxxAllocator<
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        >;
    <std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ as Destructible>::destroy ( LvalueRef::bind(&raw mut ( * object ) ) , ) ;
}
pub unsafe fn allocator_operator_EqualEqual_47(
    _a0: LvalueRef<Const<CxxAllocator<i32>>>,
    _a1: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<i32>;
    return true;
}
impl Constructor<()> for S0 {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        S0::constructor_1(__return);
    }
}
impl Constructor<(RvalueRef<Self>,)> for S0 {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        S0::constructor_3(__return, RvalueRef::bind(args));
    }
}
impl Constructor<()> for S1 {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        S1::constructor_1(__return);
    }
}
impl Constructor<(RvalueRef<Self>,)> for S1 {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        S1::constructor_4(__return, RvalueRef::bind(args));
    }
}
impl Constructor<()>
    for std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__
{
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1(
            __return,
        );
    }
}
impl CopyAssignable
    for std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__
{
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::copy_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__
{
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::move_assign is never defined"
        )
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const npos_1);
    std::cell::LazyCell::force(&*&raw const g0_5);
}
