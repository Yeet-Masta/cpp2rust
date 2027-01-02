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
pub struct std_reverse_iterator_const_char_ptr_ {
    base_: *const libc::c_char,
}
impl std_reverse_iterator_const_char_ptr_ {}
impl IteratorTraits for std_reverse_iterator_const_char_ptr_ {
    type DifferenceType = isize;
    type ValueType = libc::c_char;
    type Pointer = *const libc::c_char;
    type Reference = LvalueRef<Const<libc::c_char>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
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
pub struct std_reverse_iterator_char_ptr_ {
    base_: *mut libc::c_char,
}
impl std_reverse_iterator_char_ptr_ {}
impl IteratorTraits for std_reverse_iterator_char_ptr_ {
    type DifferenceType = isize;
    type ValueType = libc::c_char;
    type Pointer = *mut libc::c_char;
    type Reference = LvalueRef<libc::c_char>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_short_ptr_ {
    base_: *mut i16,
}
impl std_reverse_iterator_short_ptr_ {}
impl IteratorTraits for std_reverse_iterator_short_ptr_ {
    type DifferenceType = isize;
    type ValueType = i16;
    type Pointer = *mut i16;
    type Reference = LvalueRef<i16>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_const_short_ptr_ {
    base_: *const i16,
}
impl std_reverse_iterator_const_short_ptr_ {}
impl IteratorTraits for std_reverse_iterator_const_short_ptr_ {
    type DifferenceType = isize;
    type ValueType = i16;
    type Pointer = *const i16;
    type Reference = LvalueRef<Const<i16>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
pub static mut in_place_index_0: std::cell::LazyCell<std_in_place_index_t_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_0_>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_hash_std_basic_string_char__ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ {
    __empty: EmptyObject,
}
impl std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ {
    pub unsafe fn operator_call_1_class_std_basic_string_char_(
        this: LvalueRef<Const<Self>>,
        chars: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
    ) -> usize {
        let this =  this.as_ptr() as *const std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___  ;
        let chars = chars.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        let self_ : *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ = chars ;
        return {
            temporary!(__tmp_0: Vec<libc::c_char> = ZeroInitialization::zero_init());
            StringHash::hash( &(*temporary!(__tmp_0 = std::slice::from_raw_parts(   std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind(&raw const ( * self_ ) ) , ) as *const libc::c_char    ,    (   std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::size ( LvalueRef::bind(&raw const ( * self_ ) ) , ) as u64   ) . wrapping_mul (   ::std::mem::size_of::<i32>() as u64   ) as usize    ).to_vec().iter().copied().chain(std::iter::once(0)).collect::<Vec<_>>() ) )  )
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_string_view_char__std_char_traits_char__ {
    data_: *const libc::c_char,
    size_: usize,
}
impl std_basic_string_view_char__std_char_traits_char__ {
    pub unsafe fn constructor_3(this: *mut Self, mut chars: *const libc::c_char, mut n: usize) {
        (&raw mut (*this).data_).write(chars);
        (&raw mut (*this).size_).write(n);
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        return (*this).size_;
    }
    pub unsafe fn data(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        return (*this).data_;
    }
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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_string_view_char__Tr_ {
    data_: *const libc::c_char,
    size_: usize,
}
impl std_basic_string_view_char__Tr_ {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_string_view_short__std_char_traits_short__ {
    data_: *const i16,
    size_: usize,
}
impl std_basic_string_view_short__std_char_traits_short__ {}
pub unsafe fn operator_shl_5(
    out: LvalueRef<Stream>,
    mut chars: std_basic_string_view_char__std_char_traits_char__,
) -> LvalueRef<Stream> {
    let out = out.as_ptr() as *mut Stream;
    {
        return LvalueRef::bind({
            temporary!(__tmp_1: Vec<libc::c_char> = ZeroInitialization::zero_init());
            &mut (*{
                (*out).put_str(&string_bytes(
                    &(*temporary!(
                        __tmp_1 = std::slice::from_raw_parts(
                            std_basic_string_view_char__std_char_traits_char__::data(
                                LvalueRef::bind(&raw const chars),
                            ),
                            std_basic_string_view_char__std_char_traits_char__::size(
                                LvalueRef::bind(&raw const chars),
                            )
                        )
                        .to_vec()
                        .iter()
                        .copied()
                        .chain(std::iter::once(0))
                        .collect::<Vec<_>>()
                    )),
                ));
                &mut (*out)
            })
        });
    }
    panic!("ub: non-void function does not return a value")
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
pub static mut npos_6: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 as usize });
pub unsafe fn operator_eq_7(
    a: LvalueRef<
        Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
    mut b: *const i32,
) -> bool {
    let a = a.as_ptr()
        as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
    return   ( std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::compare_148 ( LvalueRef::bind(&raw const ( * a ) ) , b , ) ) == ( 0 )   ;
}
pub type anon_8 = usize;
pub const anon_8___local: anon_8 = 3;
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
    pub unsafe fn constructor_10(
        this: *mut Self,
        mut chars: *const i32,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(
            this,
            LvalueRef::bind(allocator),
        );
        {
            let __object = this;
            let _chars: *const i32 = chars;
            let _n: usize  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__length ( chars , ) ;
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56(
                LvalueRef::bind(__object),
                _chars,
                _n,
            )
        };
    }
    pub unsafe fn constructor_11(
        this: *mut Self,
        mut n: usize,
        mut c: i32,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(
            this,
            LvalueRef::bind(allocator),
        );
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_60(
            LvalueRef::bind(this),
            n,
            c,
        );
    }
    pub unsafe fn begin_24(this: LvalueRef<Self>) -> *mut i32 {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__data(
            LvalueRef::bind(this),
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
        return if ((*this).capacity_) > (anon_8___local as usize) {
            (*this).capacity_
        } else {
            anon_8___local as usize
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
    pub unsafe fn push_back(this: LvalueRef<Self>, mut c: i32) {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_60(
            LvalueRef::bind(this),
            1_usize,
            c,
        );
    }
    pub unsafe fn insert_82(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut chars: *const i32,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__check(
            LvalueRef::bind((this).cast_const()),
            pos,
            c"basic_string::insert".as_ptr(),
        );
        return LvalueRef ::bind (  (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::replace_96 ( LvalueRef::bind(this ) , pos , 0_usize , chars , n , ) ).as_ptr() as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__   ) ;
    }
    pub unsafe fn insert_84(
        this: LvalueRef<Self>,
        mut pos: usize,
        other: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        let other = other.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return LvalueRef ::bind (  (  { let __object = this ; let _chars: *const i32  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind(&raw const ( * other ) ) , ) ; let _n: usize  = ( * other ) . size_ ; std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::insert_82 ( LvalueRef::bind(__object) , pos , _chars , _n , ) }   ).as_ptr() as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__   ) ;
    }
    pub unsafe fn insert_86(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
        mut c: i32,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return LvalueRef::bind({
            temporary!(__tmp_3: CxxAllocator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_2: std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ = ZeroInitialization::zero_init());
            (  { let __object = this ; temporary!(__tmp_2, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_11(&raw mut __tmp_2, n , c , LvalueRef::bind(temporary!(__tmp_3 = CxxAllocator::zero_init() ) )) ); std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::insert_84 ( LvalueRef::bind(__object) , pos , LvalueRef ::bind ( & mut __tmp_2 ) , ) }   ).as_ptr() as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__
        });
    }
    pub unsafe fn erase(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__check(
            LvalueRef::bind((this).cast_const()),
            pos,
            c"basic_string::erase".as_ptr(),
        );
        n = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__limit(
            LvalueRef::bind((this).cast_const()),
            pos,
            n,
        );
        if (n) != (0_usize) {
            {
                let _to: *mut i32 = (*this).data_.offset((pos) as isize);
                let _from: *const i32 =
                    ((*this).data_.offset((pos) as isize).offset((n) as isize)).cast_const();
                let _n: usize = (((*this).size_).wrapping_sub(pos)).wrapping_sub(n);
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                    _to, _from, _n,
                )
            };
            {
                let _n: usize = ((*this).size_).wrapping_sub(n);
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size ( LvalueRef::bind(this ) , _n , )
            };
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn replace_96(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
        mut chars: *const i32,
        mut chars_n: usize,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__check(
            LvalueRef::bind((this).cast_const()),
            pos,
            c"basic_string::replace".as_ptr(),
        );
        n = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__limit(
            LvalueRef::bind((this).cast_const()),
            pos,
            n,
        );
        if (chars_n) == (0_usize) {
            return LvalueRef ::bind (  (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::erase ( LvalueRef::bind(this ) , pos , n , ) ).as_ptr() as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__   ) ;
        }
        let mut size: usize = (((*this).size_).wrapping_sub(n)).wrapping_add(chars_n);
        let mut capacity: usize = if (size) > ((*this).capacity_) {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__next_capacity ( LvalueRef::bind(( this ) .cast_const() ) , size , )
        } else {
            (*this).capacity_
        };
        let mut replaced: *mut i32 =
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__allocate(
                LvalueRef::bind(this),
                capacity,
            );
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
            replaced,
            (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_114(
                LvalueRef::bind(this),
            ))
            .cast_const(),
            pos,
        );
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
            replaced.offset((pos) as isize),
            chars,
            chars_n,
        );
        {
            let _to: *mut i32 = replaced.offset((pos) as isize).offset((chars_n) as isize);
            let _from: *const i32  = ( std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_114 ( LvalueRef::bind(this ) , ) . offset ( ( pos ) as isize ) . offset ( ( n ) as isize ) ) .cast_const() ;
            let _n: usize = (((*this).size_).wrapping_sub(pos)).wrapping_sub(n);
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                _to, _from, _n,
            )
        };
        {
            let _allocated: *mut i32 = (*this).data_;
            let _n: usize = (*this).capacity_;
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__deallocate ( LvalueRef::bind(this ) , _allocated , _n , )
        };
        (*this).capacity_ = capacity;
        (*this).data_ = replaced;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size(
            LvalueRef::bind(this),
            size,
        );
        return LvalueRef::bind(&mut (*this));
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
    pub unsafe fn data_114(this: LvalueRef<Self>) -> *mut i32 {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__data(
            LvalueRef::bind(this),
        );
    }
    pub unsafe fn substr(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        mut pos: usize,
        mut n: usize,
    ) {
        let this = this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__check(
            LvalueRef::bind(this),
            pos,
            c"basic_string::substr".as_ptr(),
        );
        {
            temporary!(__tmp_4: CxxAllocator<i32> = ZeroInitialization::zero_init());
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_9(__return, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind(this ) , ) . offset ( ( pos ) as isize ) , std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__limit ( LvalueRef::bind(this ) , pos , n , ) , LvalueRef::bind(temporary!(__tmp_4 = CxxAllocator::zero_init() ) ))
        };
        return;
    }
    pub unsafe fn compare_148(this: LvalueRef<Const<Self>>, mut chars: *const i32) -> i32 {
        let this = this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return {
            let _a: *const i32  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind(this ) , ) ;
            let _a_n: usize = (*this).size_;
            let _b: *const i32 = chars;
            let _b_n: usize  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__length ( chars , ) ;
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__compare(
                _a, _a_n, _b, _b_n,
            )
        };
    }
    unsafe fn __length(mut chars: *const i32) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_5: i32 = ZeroInitialization::zero_init());
            !({
                temporary!(__tmp_5 = 0_i32);
                char_traits_eq_9(
                    LvalueRef::bind(&(*chars.offset((n) as isize))),
                    LvalueRef::bind(&mut __tmp_5),
                )
            })
        } {
            n.prefix_inc();
        }
        return n;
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
    unsafe fn __compare(
        mut a: *const i32,
        mut a_n: usize,
        mut b: *const i32,
        mut b_n: usize,
    ) -> i32 {
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (a_n)) && ((i) < (b_n)) {
                'for_body: {
                    if {
                        let _a: *const i32 = &(*a.offset((i) as isize));
                        let _b: *const i32 = &(*b.offset((i) as isize));
                        char_traits_lt_10(LvalueRef::bind(_a), LvalueRef::bind(_b))
                    } {
                        return -1_i32;
                    }
                    if {
                        let _a: *const i32 = &(*b.offset((i) as isize));
                        let _b: *const i32 = &(*a.offset((i) as isize));
                        char_traits_lt_10(LvalueRef::bind(_a), LvalueRef::bind(_b))
                    } {
                        return 1;
                    }
                }
                i.prefix_inc();
            }
        }
        return if (a_n) < (b_n) {
            -1_i32
        } else {
            if (a_n) > (b_n) { 1 } else { 0 }
        };
    }
    unsafe fn __data(this: LvalueRef<Self>) -> *mut i32 {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return if !((*this).data_).is_null() {
            (*this).data_
        } else {
            &mut (*this).empty_ as *mut i32
        };
    }
    unsafe fn __check(this: LvalueRef<Const<Self>>, mut pos: usize, mut what: *const libc::c_char) {
        let this = this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        if (pos) > ((*this).size_) {
            std::process::abort();
        }
    }
    unsafe fn __limit(this: LvalueRef<Const<Self>>, mut pos: usize, mut n: usize) -> usize {
        let this = this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return if (n) < (((*this).size_).wrapping_sub(pos)) {
            n
        } else {
            ((*this).size_).wrapping_sub(pos)
        };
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
        ))) && ((n) > (anon_8___local as usize))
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
    pub unsafe fn insert_87_wchar_t_ptr_0(
        this: LvalueRef<Self>,
        mut position: *mut i32,
        mut c: i32,
    ) -> *mut i32 {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        let mut pos : usize =   ( ( ( position as usize ) . wrapping_sub ( std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_24 ( LvalueRef::bind(this ) , ) as usize ) .cast_signed() / ::std::mem::size_of::<i32>() .cast_signed() ) as i64 ) as usize   ;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::insert_86(
            LvalueRef::bind(this),
            pos,
            1_usize,
            c,
        );
        return std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_24 ( LvalueRef::bind(this ) , ) . offset ( ( pos ) as isize ) ;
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
pub static mut npos_11: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 as usize });
pub unsafe fn operator_add_12(
    __return: *mut std_basic_string_char__Tr__std_allocator_char__,
    mut a: libc::c_char,
    b: LvalueRef<Const<std_basic_string_char__Tr__std_allocator_char__>>,
) {
    let b = b.as_ptr() as *const std_basic_string_char__Tr__std_allocator_char__;
    {
        let _b: *const libc::c_char = std_basic_string_char__Tr__std_allocator_char__::data_113(
            LvalueRef::bind(&raw const (*b)),
        );
        let _b_n: usize = (*b).size_;
        std_basic_string_char__Tr__std_allocator_char__::__concat(
            __return,
            (&raw mut a as *mut libc::c_char).cast_const(),
            1_usize,
            _b,
            _b_n,
        )
    };
    return;
}
pub unsafe fn operator_add_13(
    __return: *mut std_basic_string_char__Tr__std_allocator_char__,
    a: RvalueRef<std_basic_string_char__Tr__std_allocator_char__>,
    b: LvalueRef<Const<std_basic_string_char__Tr__std_allocator_char__>>,
) {
    let a = a.as_ptr() as *mut std_basic_string_char__Tr__std_allocator_char__;
    let b = b.as_ptr() as *const std_basic_string_char__Tr__std_allocator_char__;
    std_basic_string_char__Tr__std_allocator_char__::constructor_4(
        __return,
        RvalueRef::bind(
            (std_basic_string_char__Tr__std_allocator_char__::append_58(
                LvalueRef::bind(&raw mut (*a)),
                LvalueRef::bind(b),
            ))
            .as_ptr() as *mut std_basic_string_char__Tr__std_allocator_char__,
        ),
    );
    return;
}
pub unsafe fn operator_add_14(
    __return: *mut std_basic_string_char__Tr__std_allocator_char__,
    a: RvalueRef<std_basic_string_char__Tr__std_allocator_char__>,
    mut b: *const libc::c_char,
) {
    let a = a.as_ptr() as *mut std_basic_string_char__Tr__std_allocator_char__;
    std_basic_string_char__Tr__std_allocator_char__::constructor_4(
        __return,
        RvalueRef::bind(
            (std_basic_string_char__Tr__std_allocator_char__::append_57(
                LvalueRef::bind(&raw mut (*a)),
                b,
            ))
            .as_ptr() as *mut std_basic_string_char__Tr__std_allocator_char__,
        ),
    );
    return;
}
pub unsafe fn operator_eq_15(
    a: LvalueRef<Const<std_basic_string_char__Tr__std_allocator_char__>>,
    b: LvalueRef<Const<std_basic_string_char__Tr__std_allocator_char__>>,
) -> bool {
    let a = a.as_ptr() as *const std_basic_string_char__Tr__std_allocator_char__;
    let b = b.as_ptr() as *const std_basic_string_char__Tr__std_allocator_char__;
    return (((*a).size_) == ((*b).size_))
        && ((std_basic_string_char__Tr__std_allocator_char__::compare_147(
            LvalueRef::bind(&raw const (*a)),
            LvalueRef::bind(b),
        )) == (0));
}
pub unsafe fn operator_lt_16(
    a: LvalueRef<Const<std_basic_string_char__Tr__std_allocator_char__>>,
    mut b: *const libc::c_char,
) -> bool {
    let a = a.as_ptr() as *const std_basic_string_char__Tr__std_allocator_char__;
    return (std_basic_string_char__Tr__std_allocator_char__::compare_148(
        LvalueRef::bind(&raw const (*a)),
        b,
    )) < (0);
}
pub type anon_17 = usize;
pub const anon_17___local: anon_17 = 15;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_basic_string_char__Tr__std_allocator_char__ {
    data_: *mut libc::c_char,
    size_: usize,
    capacity_: usize,
    empty_: libc::c_char,
    allocator_: CxxAllocator<libc::c_char>,
}
impl std_basic_string_char__Tr__std_allocator_char__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).data_).write(std::ptr::null_mut());
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).empty_).write(0 as libc::c_char);
        (&raw mut (*this).allocator_).write(CxxAllocator::zero_init());
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        allocator: LvalueRef<Const<CxxAllocator<libc::c_char>>>,
    ) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<libc::c_char>;
        (&raw mut (*this).data_).write(std::ptr::null_mut());
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).empty_).write(0 as libc::c_char);
        (&raw mut (*this).allocator_).write(Default::default());
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        other: RvalueRef<std_basic_string_char__Tr__std_allocator_char__>,
    ) {
        let other = other.as_ptr() as *mut std_basic_string_char__Tr__std_allocator_char__;
        (&raw mut (*this).data_).write((*other).data_);
        (&raw mut (*this).size_).write((*other).size_);
        (&raw mut (*this).capacity_).write((*other).capacity_);
        (&raw mut (*this).empty_).write(0 as libc::c_char);
        (&raw mut (*this).allocator_).write(Default::default());
        std_basic_string_char__Tr__std_allocator_char__::__release(LvalueRef::bind(
            &raw mut (*other),
        ));
    }
    pub unsafe fn constructor_10(
        this: *mut Self,
        mut chars: *const libc::c_char,
        allocator: LvalueRef<Const<CxxAllocator<libc::c_char>>>,
    ) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<libc::c_char>;
        std_basic_string_char__Tr__std_allocator_char__::constructor_2(
            this,
            LvalueRef::bind(allocator),
        );
        {
            let __object = this;
            let _chars: *const libc::c_char = chars;
            let _n: usize = std_basic_string_char__Tr__std_allocator_char__::__length(chars);
            std_basic_string_char__Tr__std_allocator_char__::append_56(
                LvalueRef::bind(__object),
                _chars,
                _n,
            )
        };
    }
    pub unsafe fn constructor_11(
        this: *mut Self,
        mut n: usize,
        mut c: libc::c_char,
        allocator: LvalueRef<Const<CxxAllocator<libc::c_char>>>,
    ) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<libc::c_char>;
        std_basic_string_char__Tr__std_allocator_char__::constructor_2(
            this,
            LvalueRef::bind(allocator),
        );
        std_basic_string_char__Tr__std_allocator_char__::append_60(LvalueRef::bind(this), n, c);
    }
    pub unsafe fn begin_24(this: LvalueRef<Self>) -> *mut libc::c_char {
        let this = this.as_ptr() as *mut std_basic_string_char__Tr__std_allocator_char__;
        return std_basic_string_char__Tr__std_allocator_char__::__data(LvalueRef::bind(this));
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_basic_string_char__Tr__std_allocator_char__;
        return (*this).size_;
    }
    pub unsafe fn max_size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_basic_string_char__Tr__std_allocator_char__;
        return (((18446744073709551615 as usize).wrapping_div(2_usize) as u64)
            .wrapping_div(::std::mem::size_of::<libc::c_char>() as u64) as u64)
            .wrapping_sub(1_u64) as usize;
    }
    pub unsafe fn capacity(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_basic_string_char__Tr__std_allocator_char__;
        return if ((*this).capacity_) > (anon_17___local as usize) {
            (*this).capacity_
        } else {
            anon_17___local as usize
        };
    }
    pub unsafe fn reserve_44(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_ptr() as *mut std_basic_string_char__Tr__std_allocator_char__;
        if (n) > ((*this).capacity_) {
            std_basic_string_char__Tr__std_allocator_char__::__reallocate(LvalueRef::bind(this), n);
        }
    }
    pub unsafe fn append_56(
        this: LvalueRef<Self>,
        mut chars: *const libc::c_char,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_char__Tr__std_allocator_char__> {
        let this = this.as_ptr() as *mut std_basic_string_char__Tr__std_allocator_char__;
        if (n) > (((*this).capacity_).wrapping_sub((*this).size_)) {
            let mut old_capacity: usize = (*this).capacity_;
            let mut old: *mut libc::c_char = {
                let _n: usize = ((*this).size_).wrapping_add(n);
                std_basic_string_char__Tr__std_allocator_char__::__grow(LvalueRef::bind(this), _n)
            };
            std_basic_string_char__Tr__std_allocator_char__::__copy(
                (*this).data_.offset(((*this).size_) as isize),
                chars,
                n,
            );
            std_basic_string_char__Tr__std_allocator_char__::__deallocate(
                LvalueRef::bind(this),
                old,
                old_capacity,
            );
        } else {
            std_basic_string_char__Tr__std_allocator_char__::__copy(
                (*this).data_.offset(((*this).size_) as isize),
                chars,
                n,
            );
        }
        if (n) != (0_usize) {
            {
                let _n: usize = ((*this).size_).wrapping_add(n);
                std_basic_string_char__Tr__std_allocator_char__::__set_size(
                    LvalueRef::bind(this),
                    _n,
                )
            };
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn append_57(
        this: LvalueRef<Self>,
        mut chars: *const libc::c_char,
    ) -> LvalueRef<std_basic_string_char__Tr__std_allocator_char__> {
        let this = this.as_ptr() as *mut std_basic_string_char__Tr__std_allocator_char__;
        return LvalueRef::bind(
            ({
                let __object = this;
                let _chars: *const libc::c_char = chars;
                let _n: usize = std_basic_string_char__Tr__std_allocator_char__::__length(chars);
                std_basic_string_char__Tr__std_allocator_char__::append_56(
                    LvalueRef::bind(__object),
                    _chars,
                    _n,
                )
            })
            .as_ptr() as *mut std_basic_string_char__Tr__std_allocator_char__,
        );
    }
    pub unsafe fn append_58(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_basic_string_char__Tr__std_allocator_char__>>,
    ) -> LvalueRef<std_basic_string_char__Tr__std_allocator_char__> {
        let this = this.as_ptr() as *mut std_basic_string_char__Tr__std_allocator_char__;
        let other = other.as_ptr() as *const std_basic_string_char__Tr__std_allocator_char__;
        return LvalueRef::bind(
            ({
                let __object = this;
                let _chars: *const libc::c_char =
                    std_basic_string_char__Tr__std_allocator_char__::data_113(LvalueRef::bind(
                        &raw const (*other),
                    ));
                let _n: usize = (*other).size_;
                std_basic_string_char__Tr__std_allocator_char__::append_56(
                    LvalueRef::bind(__object),
                    _chars,
                    _n,
                )
            })
            .as_ptr() as *mut std_basic_string_char__Tr__std_allocator_char__,
        );
    }
    pub unsafe fn append_60(
        this: LvalueRef<Self>,
        mut n: usize,
        mut c: libc::c_char,
    ) -> LvalueRef<std_basic_string_char__Tr__std_allocator_char__> {
        let this = this.as_ptr() as *mut std_basic_string_char__Tr__std_allocator_char__;
        if (n) > (((*this).capacity_).wrapping_sub((*this).size_)) {
            {
                let __object = this;
                let _n: usize = {
                    let _n: usize = ((*this).size_).wrapping_add(n);
                    std_basic_string_char__Tr__std_allocator_char__::__next_capacity(
                        LvalueRef::bind((this).cast_const()),
                        _n,
                    )
                };
                std_basic_string_char__Tr__std_allocator_char__::__reallocate(
                    LvalueRef::bind(__object),
                    _n,
                )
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
                std_basic_string_char__Tr__std_allocator_char__::__set_size(
                    LvalueRef::bind(this),
                    _n,
                )
            };
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn insert_82(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut chars: *const libc::c_char,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_char__Tr__std_allocator_char__> {
        let this = this.as_ptr() as *mut std_basic_string_char__Tr__std_allocator_char__;
        std_basic_string_char__Tr__std_allocator_char__::__check(
            LvalueRef::bind((this).cast_const()),
            pos,
            c"basic_string::insert".as_ptr(),
        );
        return LvalueRef::bind(
            (std_basic_string_char__Tr__std_allocator_char__::replace_96(
                LvalueRef::bind(this),
                pos,
                0_usize,
                chars,
                n,
            ))
            .as_ptr() as *mut std_basic_string_char__Tr__std_allocator_char__,
        );
    }
    pub unsafe fn insert_83(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut chars: *const libc::c_char,
    ) -> LvalueRef<std_basic_string_char__Tr__std_allocator_char__> {
        let this = this.as_ptr() as *mut std_basic_string_char__Tr__std_allocator_char__;
        return LvalueRef::bind(
            ({
                let __object = this;
                let _chars: *const libc::c_char = chars;
                let _n: usize = std_basic_string_char__Tr__std_allocator_char__::__length(chars);
                std_basic_string_char__Tr__std_allocator_char__::insert_82(
                    LvalueRef::bind(__object),
                    pos,
                    _chars,
                    _n,
                )
            })
            .as_ptr() as *mut std_basic_string_char__Tr__std_allocator_char__,
        );
    }
    pub unsafe fn insert_84(
        this: LvalueRef<Self>,
        mut pos: usize,
        other: LvalueRef<Const<std_basic_string_char__Tr__std_allocator_char__>>,
    ) -> LvalueRef<std_basic_string_char__Tr__std_allocator_char__> {
        let this = this.as_ptr() as *mut std_basic_string_char__Tr__std_allocator_char__;
        let other = other.as_ptr() as *const std_basic_string_char__Tr__std_allocator_char__;
        return LvalueRef::bind(
            ({
                let __object = this;
                let _chars: *const libc::c_char =
                    std_basic_string_char__Tr__std_allocator_char__::data_113(LvalueRef::bind(
                        &raw const (*other),
                    ));
                let _n: usize = (*other).size_;
                std_basic_string_char__Tr__std_allocator_char__::insert_82(
                    LvalueRef::bind(__object),
                    pos,
                    _chars,
                    _n,
                )
            })
            .as_ptr() as *mut std_basic_string_char__Tr__std_allocator_char__,
        );
    }
    pub unsafe fn insert_86(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
        mut c: libc::c_char,
    ) -> LvalueRef<std_basic_string_char__Tr__std_allocator_char__> {
        let this = this.as_ptr() as *mut std_basic_string_char__Tr__std_allocator_char__;
        return LvalueRef::bind({
            temporary!(__tmp_7: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_6: std_basic_string_char__Tr__std_allocator_char__ = ZeroInitialization::zero_init());
            ({
                let __object = this;
                temporary!(
                    __tmp_6,
                    std_basic_string_char__Tr__std_allocator_char__::constructor_11(
                        &raw mut __tmp_6,
                        n,
                        c,
                        LvalueRef::bind(temporary!(__tmp_7 = CxxAllocator::zero_init()))
                    )
                );
                std_basic_string_char__Tr__std_allocator_char__::insert_84(
                    LvalueRef::bind(__object),
                    pos,
                    LvalueRef::bind(&mut __tmp_6),
                )
            })
            .as_ptr() as *mut std_basic_string_char__Tr__std_allocator_char__
        });
    }
    pub unsafe fn erase(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_char__Tr__std_allocator_char__> {
        let this = this.as_ptr() as *mut std_basic_string_char__Tr__std_allocator_char__;
        std_basic_string_char__Tr__std_allocator_char__::__check(
            LvalueRef::bind((this).cast_const()),
            pos,
            c"basic_string::erase".as_ptr(),
        );
        n = std_basic_string_char__Tr__std_allocator_char__::__limit(
            LvalueRef::bind((this).cast_const()),
            pos,
            n,
        );
        if (n) != (0_usize) {
            {
                let _to: *mut libc::c_char = (*this).data_.offset((pos) as isize);
                let _from: *const libc::c_char =
                    ((*this).data_.offset((pos) as isize).offset((n) as isize)).cast_const();
                let _n: usize = (((*this).size_).wrapping_sub(pos)).wrapping_sub(n);
                std_basic_string_char__Tr__std_allocator_char__::__copy(_to, _from, _n)
            };
            {
                let _n: usize = ((*this).size_).wrapping_sub(n);
                std_basic_string_char__Tr__std_allocator_char__::__set_size(
                    LvalueRef::bind(this),
                    _n,
                )
            };
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn replace_96(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
        mut chars: *const libc::c_char,
        mut chars_n: usize,
    ) -> LvalueRef<std_basic_string_char__Tr__std_allocator_char__> {
        let this = this.as_ptr() as *mut std_basic_string_char__Tr__std_allocator_char__;
        std_basic_string_char__Tr__std_allocator_char__::__check(
            LvalueRef::bind((this).cast_const()),
            pos,
            c"basic_string::replace".as_ptr(),
        );
        n = std_basic_string_char__Tr__std_allocator_char__::__limit(
            LvalueRef::bind((this).cast_const()),
            pos,
            n,
        );
        if (chars_n) == (0_usize) {
            return LvalueRef::bind(
                (std_basic_string_char__Tr__std_allocator_char__::erase(
                    LvalueRef::bind(this),
                    pos,
                    n,
                ))
                .as_ptr() as *mut std_basic_string_char__Tr__std_allocator_char__,
            );
        }
        let mut size: usize = (((*this).size_).wrapping_sub(n)).wrapping_add(chars_n);
        let mut capacity: usize = if (size) > ((*this).capacity_) {
            std_basic_string_char__Tr__std_allocator_char__::__next_capacity(
                LvalueRef::bind((this).cast_const()),
                size,
            )
        } else {
            (*this).capacity_
        };
        let mut replaced: *mut libc::c_char =
            std_basic_string_char__Tr__std_allocator_char__::__allocate(
                LvalueRef::bind(this),
                capacity,
            );
        std_basic_string_char__Tr__std_allocator_char__::__copy(
            replaced,
            (std_basic_string_char__Tr__std_allocator_char__::data_114(LvalueRef::bind(this)))
                .cast_const(),
            pos,
        );
        std_basic_string_char__Tr__std_allocator_char__::__copy(
            replaced.offset((pos) as isize),
            chars,
            chars_n,
        );
        {
            let _to: *mut libc::c_char = replaced.offset((pos) as isize).offset((chars_n) as isize);
            let _from: *const libc::c_char =
                (std_basic_string_char__Tr__std_allocator_char__::data_114(LvalueRef::bind(this))
                    .offset((pos) as isize)
                    .offset((n) as isize))
                .cast_const();
            let _n: usize = (((*this).size_).wrapping_sub(pos)).wrapping_sub(n);
            std_basic_string_char__Tr__std_allocator_char__::__copy(_to, _from, _n)
        };
        {
            let _allocated: *mut libc::c_char = (*this).data_;
            let _n: usize = (*this).capacity_;
            std_basic_string_char__Tr__std_allocator_char__::__deallocate(
                LvalueRef::bind(this),
                _allocated,
                _n,
            )
        };
        (*this).capacity_ = capacity;
        (*this).data_ = replaced;
        std_basic_string_char__Tr__std_allocator_char__::__set_size(LvalueRef::bind(this), size);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn replace_97(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
        mut chars: *const libc::c_char,
    ) -> LvalueRef<std_basic_string_char__Tr__std_allocator_char__> {
        let this = this.as_ptr() as *mut std_basic_string_char__Tr__std_allocator_char__;
        return LvalueRef::bind(
            ({
                let __object = this;
                let _chars: *const libc::c_char = chars;
                let _chars_n: usize =
                    std_basic_string_char__Tr__std_allocator_char__::__length(chars);
                std_basic_string_char__Tr__std_allocator_char__::replace_96(
                    LvalueRef::bind(__object),
                    pos,
                    n,
                    _chars,
                    _chars_n,
                )
            })
            .as_ptr() as *mut std_basic_string_char__Tr__std_allocator_char__,
        );
    }
    pub unsafe fn replace_98(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
        other: LvalueRef<Const<std_basic_string_char__Tr__std_allocator_char__>>,
    ) -> LvalueRef<std_basic_string_char__Tr__std_allocator_char__> {
        let this = this.as_ptr() as *mut std_basic_string_char__Tr__std_allocator_char__;
        let other = other.as_ptr() as *const std_basic_string_char__Tr__std_allocator_char__;
        return LvalueRef::bind(
            ({
                let __object = this;
                let _chars: *const libc::c_char =
                    std_basic_string_char__Tr__std_allocator_char__::data_113(LvalueRef::bind(
                        &raw const (*other),
                    ));
                let _chars_n: usize = (*other).size_;
                std_basic_string_char__Tr__std_allocator_char__::replace_96(
                    LvalueRef::bind(__object),
                    pos,
                    n,
                    _chars,
                    _chars_n,
                )
            })
            .as_ptr() as *mut std_basic_string_char__Tr__std_allocator_char__,
        );
    }
    pub unsafe fn replace_100(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
        mut c_n: usize,
        mut c: libc::c_char,
    ) -> LvalueRef<std_basic_string_char__Tr__std_allocator_char__> {
        let this = this.as_ptr() as *mut std_basic_string_char__Tr__std_allocator_char__;
        return LvalueRef::bind({
            temporary!(__tmp_9: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_8: std_basic_string_char__Tr__std_allocator_char__ = ZeroInitialization::zero_init());
            ({
                let __object = this;
                temporary!(
                    __tmp_8,
                    std_basic_string_char__Tr__std_allocator_char__::constructor_11(
                        &raw mut __tmp_8,
                        c_n,
                        c,
                        LvalueRef::bind(temporary!(__tmp_9 = CxxAllocator::zero_init()))
                    )
                );
                std_basic_string_char__Tr__std_allocator_char__::replace_98(
                    LvalueRef::bind(__object),
                    pos,
                    n,
                    LvalueRef::bind(&mut __tmp_8),
                )
            })
            .as_ptr() as *mut std_basic_string_char__Tr__std_allocator_char__
        });
    }
    pub unsafe fn c_str(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_basic_string_char__Tr__std_allocator_char__;
        return std_basic_string_char__Tr__std_allocator_char__::data_113(LvalueRef::bind(this));
    }
    pub unsafe fn data_113(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_basic_string_char__Tr__std_allocator_char__;
        return if !((*this).data_).is_null() {
            ((*this).data_).cast_const()
        } else {
            &(*this).empty_ as *const libc::c_char
        };
    }
    pub unsafe fn data_114(this: LvalueRef<Self>) -> *mut libc::c_char {
        let this = this.as_ptr() as *mut std_basic_string_char__Tr__std_allocator_char__;
        return std_basic_string_char__Tr__std_allocator_char__::__data(LvalueRef::bind(this));
    }
    pub unsafe fn find_116(
        this: LvalueRef<Const<Self>>,
        mut chars: *const libc::c_char,
        mut pos: usize,
        mut n: usize,
    ) -> usize {
        let this = this.as_ptr() as *const std_basic_string_char__Tr__std_allocator_char__;
        'loop_: while ((pos) <= ((*this).size_)) && ((n) <= (((*this).size_).wrapping_sub(pos))) {
            'for_body: {
                if std_basic_string_char__Tr__std_allocator_char__::__has_at(
                    LvalueRef::bind(this),
                    pos,
                    chars,
                    n,
                ) {
                    return pos;
                }
            }
            pos.prefix_inc();
        }
        return 18446744073709551615 as usize;
    }
    pub unsafe fn find_123(
        this: LvalueRef<Const<Self>>,
        mut chars: *const libc::c_char,
        mut pos: usize,
    ) -> usize {
        let this = this.as_ptr() as *const std_basic_string_char__Tr__std_allocator_char__;
        return {
            let __object = this;
            let _chars: *const libc::c_char = chars;
            let _n: usize = std_basic_string_char__Tr__std_allocator_char__::__length(chars);
            std_basic_string_char__Tr__std_allocator_char__::find_116(
                LvalueRef::bind(__object),
                _chars,
                pos,
                _n,
            )
        };
    }
    pub unsafe fn find_124(
        this: LvalueRef<Const<Self>>,
        mut c: libc::c_char,
        mut pos: usize,
    ) -> usize {
        let this = this.as_ptr() as *const std_basic_string_char__Tr__std_allocator_char__;
        return std_basic_string_char__Tr__std_allocator_char__::find_116(
            LvalueRef::bind(this),
            (&raw mut c as *mut libc::c_char).cast_const(),
            pos,
            1_usize,
        );
    }
    pub unsafe fn compare_147(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_basic_string_char__Tr__std_allocator_char__>>,
    ) -> i32 {
        let this = this.as_ptr() as *const std_basic_string_char__Tr__std_allocator_char__;
        let other = other.as_ptr() as *const std_basic_string_char__Tr__std_allocator_char__;
        return {
            let _a: *const libc::c_char =
                std_basic_string_char__Tr__std_allocator_char__::data_113(LvalueRef::bind(this));
            let _a_n: usize = (*this).size_;
            let _b: *const libc::c_char = std_basic_string_char__Tr__std_allocator_char__::data_113(
                LvalueRef::bind(&raw const (*other)),
            );
            let _b_n: usize = (*other).size_;
            std_basic_string_char__Tr__std_allocator_char__::__compare(_a, _a_n, _b, _b_n)
        };
    }
    pub unsafe fn compare_148(this: LvalueRef<Const<Self>>, mut chars: *const libc::c_char) -> i32 {
        let this = this.as_ptr() as *const std_basic_string_char__Tr__std_allocator_char__;
        return {
            let _a: *const libc::c_char =
                std_basic_string_char__Tr__std_allocator_char__::data_113(LvalueRef::bind(this));
            let _a_n: usize = (*this).size_;
            let _b: *const libc::c_char = chars;
            let _b_n: usize = std_basic_string_char__Tr__std_allocator_char__::__length(chars);
            std_basic_string_char__Tr__std_allocator_char__::__compare(_a, _a_n, _b, _b_n)
        };
    }
    unsafe fn __length(mut chars: *const libc::c_char) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while !(Tr::eq(*chars.offset((n) as isize), 0 as libc::c_char)) {
            n.prefix_inc();
        }
        return n;
    }
    unsafe fn __copy(mut to: *mut libc::c_char, mut from: *const libc::c_char, mut n: usize) {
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
    unsafe fn __compare(
        mut a: *const libc::c_char,
        mut a_n: usize,
        mut b: *const libc::c_char,
        mut b_n: usize,
    ) -> i32 {
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (a_n)) && ((i) < (b_n)) {
                'for_body: {
                    if {
                        let _a: libc::c_char = *a.offset((i) as isize);
                        let _b: libc::c_char = *b.offset((i) as isize);
                        Tr::lt(_a, _b)
                    } {
                        return -1_i32;
                    }
                    if {
                        let _a: libc::c_char = *b.offset((i) as isize);
                        let _b: libc::c_char = *a.offset((i) as isize);
                        Tr::lt(_a, _b)
                    } {
                        return 1;
                    }
                }
                i.prefix_inc();
            }
        }
        return if (a_n) < (b_n) {
            -1_i32
        } else {
            if (a_n) > (b_n) { 1 } else { 0 }
        };
    }
    unsafe fn __concat(
        __return: *mut std_basic_string_char__Tr__std_allocator_char__,
        mut a: *const libc::c_char,
        mut a_n: usize,
        mut b: *const libc::c_char,
        mut b_n: usize,
    ) {
        let string: *mut std_basic_string_char__Tr__std_allocator_char__ =
            __return as *mut std_basic_string_char__Tr__std_allocator_char__;
        std_basic_string_char__Tr__std_allocator_char__::constructor_1(__return);
        let _returned_string = ::libcc2rs::ReturnGuard::new({
            let __object = __return;
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.add(0)));
            }
        });
        std_basic_string_char__Tr__std_allocator_char__::reserve_44(
            LvalueRef::bind(&raw mut (*string)),
            (a_n).wrapping_add(b_n),
        );
        std_basic_string_char__Tr__std_allocator_char__::append_56(
            LvalueRef::bind(&raw mut (*string)),
            a,
            a_n,
        );
        std_basic_string_char__Tr__std_allocator_char__::append_56(
            LvalueRef::bind(&raw mut (*string)),
            b,
            b_n,
        );
        _returned_string.release();
        return;
    }
    unsafe fn __data(this: LvalueRef<Self>) -> *mut libc::c_char {
        let this = this.as_ptr() as *mut std_basic_string_char__Tr__std_allocator_char__;
        return if !((*this).data_).is_null() {
            (*this).data_
        } else {
            &mut (*this).empty_ as *mut libc::c_char
        };
    }
    unsafe fn __check(this: LvalueRef<Const<Self>>, mut pos: usize, mut what: *const libc::c_char) {
        let this = this.as_ptr() as *const std_basic_string_char__Tr__std_allocator_char__;
        if (pos) > ((*this).size_) {
            std::process::abort();
        }
    }
    unsafe fn __limit(this: LvalueRef<Const<Self>>, mut pos: usize, mut n: usize) -> usize {
        let this = this.as_ptr() as *const std_basic_string_char__Tr__std_allocator_char__;
        return if (n) < (((*this).size_).wrapping_sub(pos)) {
            n
        } else {
            ((*this).size_).wrapping_sub(pos)
        };
    }
    unsafe fn __set_size(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_ptr() as *mut std_basic_string_char__Tr__std_allocator_char__;
        (*this).size_ = n;
        if !((*this).data_).is_null() {
            (*(*this).data_.offset((n) as isize)) = 0 as libc::c_char;
        }
    }
    unsafe fn __release(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_basic_string_char__Tr__std_allocator_char__;
        (*this).data_ = std::ptr::null_mut();
        (*this).size_ = 0_usize;
        (*this).capacity_ = 0_usize;
    }
    unsafe fn __allocate(this: LvalueRef<Self>, mut n: usize) -> *mut libc::c_char {
        let this = this.as_ptr() as *mut std_basic_string_char__Tr__std_allocator_char__;
        {
            return Box::leak(
                (0..(n).wrapping_add(1_usize))
                    .map(|_| (0 as libc::c_char))
                    .collect::<Box<[libc::c_char]>>(),
            )
            .as_mut_ptr();
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __deallocate(this: LvalueRef<Self>, mut allocated: *mut libc::c_char, mut n: usize) {
        let this = this.as_ptr() as *mut std_basic_string_char__Tr__std_allocator_char__;
        {
            {
                let __p = allocated;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                            / ::std::mem::size_of::<libc::c_char>(),
                    )))
                }
            };
        }
    }
    unsafe fn __next_capacity(this: LvalueRef<Const<Self>>, mut n: usize) -> usize {
        let this = this.as_ptr() as *const std_basic_string_char__Tr__std_allocator_char__;
        if (n) > (std_basic_string_char__Tr__std_allocator_char__::max_size(LvalueRef::bind(this)))
        {
            std::process::abort();
        }
        return if ((n)
            < ((2_usize).wrapping_mul(std_basic_string_char__Tr__std_allocator_char__::capacity(
                LvalueRef::bind(this),
            ))))
            && ((n) > (anon_17___local as usize))
        {
            (2_usize).wrapping_mul(std_basic_string_char__Tr__std_allocator_char__::capacity(
                LvalueRef::bind(this),
            ))
        } else {
            n
        };
    }
    unsafe fn __grow(this: LvalueRef<Self>, mut n: usize) -> *mut libc::c_char {
        let this = this.as_ptr() as *mut std_basic_string_char__Tr__std_allocator_char__;
        let mut capacity: usize = std_basic_string_char__Tr__std_allocator_char__::__next_capacity(
            LvalueRef::bind((this).cast_const()),
            n,
        );
        let mut grown: *mut libc::c_char =
            std_basic_string_char__Tr__std_allocator_char__::__allocate(
                LvalueRef::bind(this),
                capacity,
            );
        {
            let _from: *const libc::c_char = ((*this).data_).cast_const();
            let _n: usize = (*this).size_;
            std_basic_string_char__Tr__std_allocator_char__::__copy(grown, _from, _n)
        };
        (*this).capacity_ = capacity;
        let mut old: *mut libc::c_char = (*this).data_;
        (*this).data_ = grown;
        return old;
    }
    unsafe fn __reallocate(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_ptr() as *mut std_basic_string_char__Tr__std_allocator_char__;
        let mut moved: *mut libc::c_char =
            std_basic_string_char__Tr__std_allocator_char__::__allocate(LvalueRef::bind(this), n);
        {
            let _from: *const libc::c_char = ((*this).data_).cast_const();
            let _n: usize = (*this).size_;
            std_basic_string_char__Tr__std_allocator_char__::__copy(moved, _from, _n)
        };
        {
            let _allocated: *mut libc::c_char = (*this).data_;
            let _n: usize = (*this).capacity_;
            std_basic_string_char__Tr__std_allocator_char__::__deallocate(
                LvalueRef::bind(this),
                _allocated,
                _n,
            )
        };
        (*this).data_ = moved;
        (*this).capacity_ = n;
    }
    unsafe fn __has_at(
        this: LvalueRef<Const<Self>>,
        mut pos: usize,
        mut chars: *const libc::c_char,
        mut n: usize,
    ) -> bool {
        let this = this.as_ptr() as *const std_basic_string_char__Tr__std_allocator_char__;
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (n) {
                'for_body: {
                    if !({
                        let _a: libc::c_char =
                            *(*this).data_.offset(((pos).wrapping_add(i)) as isize);
                        let _b: libc::c_char = *chars.offset((i) as isize);
                        Tr::eq(_a, _b)
                    }) {
                        return false;
                    }
                }
                i.prefix_inc();
            }
        }
        return true;
    }
    pub unsafe fn insert_87_char_ptr_0(
        this: LvalueRef<Self>,
        mut position: *mut libc::c_char,
        mut c: libc::c_char,
    ) -> *mut libc::c_char {
        let this = this.as_ptr() as *mut std_basic_string_char__Tr__std_allocator_char__;
        let mut pos: usize = (((position as usize)
            .wrapping_sub(std_basic_string_char__Tr__std_allocator_char__::begin_24(
                LvalueRef::bind(this),
            ) as usize)
            .cast_signed()
            / ::std::mem::size_of::<libc::c_char>().cast_signed())
            as i64) as usize;
        std_basic_string_char__Tr__std_allocator_char__::insert_86(
            LvalueRef::bind(this),
            pos,
            1_usize,
            c,
        );
        return std_basic_string_char__Tr__std_allocator_char__::begin_24(LvalueRef::bind(this))
            .offset((pos) as isize);
    }
    pub unsafe fn erase_94_char_ptr_0(
        this: LvalueRef<Self>,
        mut position: *mut libc::c_char,
    ) -> *mut libc::c_char {
        let this = this.as_ptr() as *mut std_basic_string_char__Tr__std_allocator_char__;
        let mut pos: usize = (((position as usize)
            .wrapping_sub(std_basic_string_char__Tr__std_allocator_char__::begin_24(
                LvalueRef::bind(this),
            ) as usize)
            .cast_signed()
            / ::std::mem::size_of::<libc::c_char>().cast_signed())
            as i64) as usize;
        std_basic_string_char__Tr__std_allocator_char__::erase(LvalueRef::bind(this), pos, 1_usize);
        return std_basic_string_char__Tr__std_allocator_char__::begin_24(LvalueRef::bind(this))
            .offset((pos) as isize);
    }
    pub unsafe fn replace_104_char_ptr_char_ptr_0_0(
        this: LvalueRef<Self>,
        mut first: *mut libc::c_char,
        mut last: *mut libc::c_char,
        mut n: usize,
        mut c: libc::c_char,
    ) -> LvalueRef<std_basic_string_char__Tr__std_allocator_char__> {
        let this = this.as_ptr() as *mut std_basic_string_char__Tr__std_allocator_char__;
        return LvalueRef::bind(
            ({
                let __object = this;
                let _pos: usize = (((first as usize)
                    .wrapping_sub(std_basic_string_char__Tr__std_allocator_char__::begin_24(
                        LvalueRef::bind(this),
                    ) as usize)
                    .cast_signed()
                    / ::std::mem::size_of::<libc::c_char>().cast_signed())
                    as i64) as usize;
                let _n: usize = (((last as usize).wrapping_sub(first as usize).cast_signed()
                    / ::std::mem::size_of::<libc::c_char>().cast_signed())
                    as i64) as usize;
                std_basic_string_char__Tr__std_allocator_char__::replace_100(
                    LvalueRef::bind(__object),
                    _pos,
                    _n,
                    n,
                    c,
                )
            })
            .as_ptr() as *mut std_basic_string_char__Tr__std_allocator_char__,
        );
    }
}
impl Destructible for std_basic_string_char__Tr__std_allocator_char__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_basic_string_char__Tr__std_allocator_char__;
        {
            let _allocated: *mut libc::c_char = (*this).data_;
            let _n: usize = (*this).capacity_;
            std_basic_string_char__Tr__std_allocator_char__::__deallocate(
                LvalueRef::bind(this),
                _allocated,
                _n,
            )
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
    }
}
pub static mut npos_18: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 as usize });
pub unsafe fn operator_add_19(
    __return: *mut std_basic_string_char__std_char_traits_char___Al_char__,
    a: LvalueRef<Const<std_basic_string_char__std_char_traits_char___Al_char__>>,
    mut b: *const libc::c_char,
) {
    let a = a.as_ptr() as *const std_basic_string_char__std_char_traits_char___Al_char__;
    {
        let _a: *const libc::c_char =
            std_basic_string_char__std_char_traits_char___Al_char__::data_113(LvalueRef::bind(
                &raw const (*a),
            ));
        let _a_n: usize = (*a).size_;
        let _b: *const libc::c_char = b;
        let _b_n: usize = std_basic_string_char__std_char_traits_char___Al_char__::__length(b);
        std_basic_string_char__std_char_traits_char___Al_char__::__concat(
            __return, _a, _a_n, _b, _b_n,
        )
    };
    return;
}
pub unsafe fn operator_shl_20(
    os: LvalueRef<Stream>,
    s: LvalueRef<Const<std_basic_string_char__std_char_traits_char___Al_char__>>,
) -> LvalueRef<Stream> {
    let os = os.as_ptr() as *mut Stream;
    let s = s.as_ptr() as *const std_basic_string_char__std_char_traits_char___Al_char__;
    return LvalueRef ::bind ( & mut ( * ((  { let _out: *mut Stream  = os ; operator_shl_5 ( LvalueRef ::bind ( _out ) , std_basic_string_char__std_char_traits_char___Al_char__::to_std_basic_string_view_char__std_char_traits_char__ ( LvalueRef::bind(&raw const ( * s ) ) , ) , ) }   ).as_ptr() as *mut Stream ) ) ) ;
}
pub unsafe fn operator_shr_21(
    is: LvalueRef<Stream>,
    s: LvalueRef<std_basic_string_char__std_char_traits_char___Al_char__>,
) -> LvalueRef<Stream> {
    let is = is.as_ptr() as *mut Stream;
    let s = s.as_ptr() as *mut std_basic_string_char__std_char_traits_char___Al_char__;
    {
        let mut read: Vec<libc::c_char> = vec![0];
        let _dtor_read = DestroyGuard::new(&raw mut read);
        {
            (*is).extract_string(&mut read);
        };
        {
            let __object = &raw mut (*s);
            let _chars: *const libc::c_char = ((read).as_mut_ptr()).cast_const();
            let _n: usize = (read).len() - 1;
            std_basic_string_char__std_char_traits_char___Al_char__::assign_74(
                LvalueRef::bind(__object),
                _chars,
                _n,
            )
        };
    }
    return LvalueRef::bind(is);
}
pub unsafe fn getline_22(
    is: LvalueRef<Stream>,
    s: LvalueRef<std_basic_string_char__std_char_traits_char___Al_char__>,
    mut delimiter: libc::c_char,
) -> LvalueRef<Stream> {
    let is = is.as_ptr() as *mut Stream;
    let s = s.as_ptr() as *mut std_basic_string_char__std_char_traits_char___Al_char__;
    {
        let mut read: Vec<libc::c_char> = vec![0];
        let _dtor_read = DestroyGuard::new(&raw mut read);
        {
            (*is).get_line(&mut read, (delimiter) as u8);
        };
        {
            let __object = &raw mut (*s);
            let _chars: *const libc::c_char = ((read).as_mut_ptr()).cast_const();
            let _n: usize = (read).len() - 1;
            std_basic_string_char__std_char_traits_char___Al_char__::assign_74(
                LvalueRef::bind(__object),
                _chars,
                _n,
            )
        };
    }
    return LvalueRef::bind(is);
}
pub type anon_23 = usize;
pub const anon_23___local: anon_23 = 15;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_basic_string_char__std_char_traits_char___Al_char__ {
    data_: *mut libc::c_char,
    size_: usize,
    capacity_: usize,
    empty_: libc::c_char,
    allocator_: Al_char_,
}
impl std_basic_string_char__std_char_traits_char___Al_char__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, allocator: LvalueRef<Const<Al_char_>>) {
        let allocator = allocator.as_ptr() as *const Al_char_;
        (&raw mut (*this).data_).write(std::ptr::null_mut());
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).empty_).write(0 as libc::c_char);
        (&raw mut (*this).allocator_).write(*allocator);
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        other: RvalueRef<std_basic_string_char__std_char_traits_char___Al_char__>,
    ) {
        let other = other.as_ptr() as *mut std_basic_string_char__std_char_traits_char___Al_char__;
        (&raw mut (*this).data_).write((*other).data_);
        (&raw mut (*this).size_).write((*other).size_);
        (&raw mut (*this).capacity_).write((*other).capacity_);
        (&raw mut (*this).empty_).write(0 as libc::c_char);
        (&raw mut (*this).allocator_).write((*other).allocator_);
        std_basic_string_char__std_char_traits_char___Al_char__::__release(LvalueRef::bind(
            &raw mut (*other),
        ));
    }
    pub unsafe fn constructor_10(
        this: *mut Self,
        mut chars: *const libc::c_char,
        allocator: LvalueRef<Const<Al_char_>>,
    ) {
        let allocator = allocator.as_ptr() as *const Al_char_;
        std_basic_string_char__std_char_traits_char___Al_char__::constructor_2(
            this,
            LvalueRef::bind(allocator),
        );
        {
            let __object = this;
            let _chars: *const libc::c_char = chars;
            let _n: usize =
                std_basic_string_char__std_char_traits_char___Al_char__::__length(chars);
            std_basic_string_char__std_char_traits_char___Al_char__::append_56(
                LvalueRef::bind(__object),
                _chars,
                _n,
            )
        };
    }
    pub unsafe fn to_std_basic_string_view_char__std_char_traits_char__(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.as_ptr() as *const std_basic_string_char__std_char_traits_char___Al_char__;
        return {
            let mut __v: std_basic_string_view_char__std_char_traits_char__ =
                ZeroInitialization::zero_init();
            std_basic_string_view_char__std_char_traits_char__::constructor_3(
                &raw mut __v,
                std_basic_string_char__std_char_traits_char___Al_char__::data_113(LvalueRef::bind(
                    this,
                )),
                (*this).size_,
            );
            __v
        };
    }
    pub unsafe fn max_size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_basic_string_char__std_char_traits_char___Al_char__;
        return (((18446744073709551615 as usize).wrapping_div(2_usize) as u64)
            .wrapping_div(::std::mem::size_of::<libc::c_char>() as u64) as u64)
            .wrapping_sub(1_u64) as usize;
    }
    pub unsafe fn capacity(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_basic_string_char__std_char_traits_char___Al_char__;
        return if ((*this).capacity_) > (anon_23___local as usize) {
            (*this).capacity_
        } else {
            anon_23___local as usize
        };
    }
    pub unsafe fn reserve_44(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_ptr() as *mut std_basic_string_char__std_char_traits_char___Al_char__;
        if (n) > ((*this).capacity_) {
            std_basic_string_char__std_char_traits_char___Al_char__::__reallocate(
                LvalueRef::bind(this),
                n,
            );
        }
    }
    pub unsafe fn append_56(
        this: LvalueRef<Self>,
        mut chars: *const libc::c_char,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_char__std_char_traits_char___Al_char__> {
        let this = this.as_ptr() as *mut std_basic_string_char__std_char_traits_char___Al_char__;
        if (n) > (((*this).capacity_).wrapping_sub((*this).size_)) {
            let mut old_capacity: usize = (*this).capacity_;
            let mut old: *mut libc::c_char = {
                let _n: usize = ((*this).size_).wrapping_add(n);
                std_basic_string_char__std_char_traits_char___Al_char__::__grow(
                    LvalueRef::bind(this),
                    _n,
                )
            };
            std_basic_string_char__std_char_traits_char___Al_char__::__copy(
                (*this).data_.offset(((*this).size_) as isize),
                chars,
                n,
            );
            std_basic_string_char__std_char_traits_char___Al_char__::__deallocate(
                LvalueRef::bind(this),
                old,
                old_capacity,
            );
        } else {
            std_basic_string_char__std_char_traits_char___Al_char__::__copy(
                (*this).data_.offset(((*this).size_) as isize),
                chars,
                n,
            );
        }
        if (n) != (0_usize) {
            {
                let _n: usize = ((*this).size_).wrapping_add(n);
                std_basic_string_char__std_char_traits_char___Al_char__::__set_size(
                    LvalueRef::bind(this),
                    _n,
                )
            };
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn assign_74(
        this: LvalueRef<Self>,
        mut chars: *const libc::c_char,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_char__std_char_traits_char___Al_char__> {
        let this = this.as_ptr() as *mut std_basic_string_char__std_char_traits_char___Al_char__;
        return LvalueRef::bind(
            ({
                let _n: usize = (*this).size_;
                std_basic_string_char__std_char_traits_char___Al_char__::replace_96(
                    LvalueRef::bind(this),
                    0_usize,
                    _n,
                    chars,
                    n,
                )
            })
            .as_ptr() as *mut std_basic_string_char__std_char_traits_char___Al_char__,
        );
    }
    pub unsafe fn erase(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_char__std_char_traits_char___Al_char__> {
        let this = this.as_ptr() as *mut std_basic_string_char__std_char_traits_char___Al_char__;
        std_basic_string_char__std_char_traits_char___Al_char__::__check(
            LvalueRef::bind((this).cast_const()),
            pos,
            c"basic_string::erase".as_ptr(),
        );
        n = std_basic_string_char__std_char_traits_char___Al_char__::__limit(
            LvalueRef::bind((this).cast_const()),
            pos,
            n,
        );
        if (n) != (0_usize) {
            {
                let _to: *mut libc::c_char = (*this).data_.offset((pos) as isize);
                let _from: *const libc::c_char =
                    ((*this).data_.offset((pos) as isize).offset((n) as isize)).cast_const();
                let _n: usize = (((*this).size_).wrapping_sub(pos)).wrapping_sub(n);
                std_basic_string_char__std_char_traits_char___Al_char__::__copy(_to, _from, _n)
            };
            {
                let _n: usize = ((*this).size_).wrapping_sub(n);
                std_basic_string_char__std_char_traits_char___Al_char__::__set_size(
                    LvalueRef::bind(this),
                    _n,
                )
            };
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn replace_96(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
        mut chars: *const libc::c_char,
        mut chars_n: usize,
    ) -> LvalueRef<std_basic_string_char__std_char_traits_char___Al_char__> {
        let this = this.as_ptr() as *mut std_basic_string_char__std_char_traits_char___Al_char__;
        std_basic_string_char__std_char_traits_char___Al_char__::__check(
            LvalueRef::bind((this).cast_const()),
            pos,
            c"basic_string::replace".as_ptr(),
        );
        n = std_basic_string_char__std_char_traits_char___Al_char__::__limit(
            LvalueRef::bind((this).cast_const()),
            pos,
            n,
        );
        if (chars_n) == (0_usize) {
            return LvalueRef::bind(
                (std_basic_string_char__std_char_traits_char___Al_char__::erase(
                    LvalueRef::bind(this),
                    pos,
                    n,
                ))
                .as_ptr()
                    as *mut std_basic_string_char__std_char_traits_char___Al_char__,
            );
        }
        let mut size: usize = (((*this).size_).wrapping_sub(n)).wrapping_add(chars_n);
        let mut capacity: usize = if (size) > ((*this).capacity_) {
            std_basic_string_char__std_char_traits_char___Al_char__::__next_capacity(
                LvalueRef::bind((this).cast_const()),
                size,
            )
        } else {
            (*this).capacity_
        };
        let mut replaced: *mut libc::c_char =
            std_basic_string_char__std_char_traits_char___Al_char__::__allocate(
                LvalueRef::bind(this),
                capacity,
            );
        std_basic_string_char__std_char_traits_char___Al_char__::__copy(
            replaced,
            (std_basic_string_char__std_char_traits_char___Al_char__::data_114(LvalueRef::bind(
                this,
            )))
            .cast_const(),
            pos,
        );
        std_basic_string_char__std_char_traits_char___Al_char__::__copy(
            replaced.offset((pos) as isize),
            chars,
            chars_n,
        );
        {
            let _to: *mut libc::c_char = replaced.offset((pos) as isize).offset((chars_n) as isize);
            let _from: *const libc::c_char =
                (std_basic_string_char__std_char_traits_char___Al_char__::data_114(
                    LvalueRef::bind(this),
                )
                .offset((pos) as isize)
                .offset((n) as isize))
                .cast_const();
            let _n: usize = (((*this).size_).wrapping_sub(pos)).wrapping_sub(n);
            std_basic_string_char__std_char_traits_char___Al_char__::__copy(_to, _from, _n)
        };
        {
            let _allocated: *mut libc::c_char = (*this).data_;
            let _n: usize = (*this).capacity_;
            std_basic_string_char__std_char_traits_char___Al_char__::__deallocate(
                LvalueRef::bind(this),
                _allocated,
                _n,
            )
        };
        (*this).capacity_ = capacity;
        (*this).data_ = replaced;
        std_basic_string_char__std_char_traits_char___Al_char__::__set_size(
            LvalueRef::bind(this),
            size,
        );
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn data_113(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_basic_string_char__std_char_traits_char___Al_char__;
        return if !((*this).data_).is_null() {
            ((*this).data_).cast_const()
        } else {
            &(*this).empty_ as *const libc::c_char
        };
    }
    pub unsafe fn data_114(this: LvalueRef<Self>) -> *mut libc::c_char {
        let this = this.as_ptr() as *mut std_basic_string_char__std_char_traits_char___Al_char__;
        return std_basic_string_char__std_char_traits_char___Al_char__::__data(LvalueRef::bind(
            this,
        ));
    }
    unsafe fn __length(mut chars: *const libc::c_char) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_10: libc::c_char = ZeroInitialization::zero_init());
            !({
                temporary!(__tmp_10 = 0 as libc::c_char);
                char_traits_eq_24(
                    LvalueRef::bind(&(*chars.offset((n) as isize))),
                    LvalueRef::bind(&mut __tmp_10),
                )
            })
        } {
            n.prefix_inc();
        }
        return n;
    }
    unsafe fn __copy(mut to: *mut libc::c_char, mut from: *const libc::c_char, mut n: usize) {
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
    unsafe fn __concat(
        __return: *mut std_basic_string_char__std_char_traits_char___Al_char__,
        mut a: *const libc::c_char,
        mut a_n: usize,
        mut b: *const libc::c_char,
        mut b_n: usize,
    ) {
        let string: *mut std_basic_string_char__std_char_traits_char___Al_char__ =
            __return as *mut std_basic_string_char__std_char_traits_char___Al_char__;
        __return.write(<std_basic_string_char__std_char_traits_char___Al_char__>::default());
        let _returned_string = ::libcc2rs::ReturnGuard::new({
            let __object = __return;
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.add(0)));
            }
        });
        std_basic_string_char__std_char_traits_char___Al_char__::reserve_44(
            LvalueRef::bind(&raw mut (*string)),
            (a_n).wrapping_add(b_n),
        );
        std_basic_string_char__std_char_traits_char___Al_char__::append_56(
            LvalueRef::bind(&raw mut (*string)),
            a,
            a_n,
        );
        std_basic_string_char__std_char_traits_char___Al_char__::append_56(
            LvalueRef::bind(&raw mut (*string)),
            b,
            b_n,
        );
        _returned_string.release();
        return;
    }
    unsafe fn __data(this: LvalueRef<Self>) -> *mut libc::c_char {
        let this = this.as_ptr() as *mut std_basic_string_char__std_char_traits_char___Al_char__;
        return if !((*this).data_).is_null() {
            (*this).data_
        } else {
            &mut (*this).empty_ as *mut libc::c_char
        };
    }
    unsafe fn __check(this: LvalueRef<Const<Self>>, mut pos: usize, mut what: *const libc::c_char) {
        let this = this.as_ptr() as *const std_basic_string_char__std_char_traits_char___Al_char__;
        if (pos) > ((*this).size_) {
            std::process::abort();
        }
    }
    unsafe fn __limit(this: LvalueRef<Const<Self>>, mut pos: usize, mut n: usize) -> usize {
        let this = this.as_ptr() as *const std_basic_string_char__std_char_traits_char___Al_char__;
        return if (n) < (((*this).size_).wrapping_sub(pos)) {
            n
        } else {
            ((*this).size_).wrapping_sub(pos)
        };
    }
    unsafe fn __set_size(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_ptr() as *mut std_basic_string_char__std_char_traits_char___Al_char__;
        (*this).size_ = n;
        if !((*this).data_).is_null() {
            (*(*this).data_.offset((n) as isize)) = 0 as libc::c_char;
        }
    }
    unsafe fn __release(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_basic_string_char__std_char_traits_char___Al_char__;
        (*this).data_ = std::ptr::null_mut();
        (*this).size_ = 0_usize;
        (*this).capacity_ = 0_usize;
    }
    unsafe fn __allocate(this: LvalueRef<Self>, mut n: usize) -> *mut libc::c_char {
        let this = this.as_ptr() as *mut std_basic_string_char__std_char_traits_char___Al_char__;
        {
            let mut allocated: *mut libc::c_char = allocator_traits_allocate_25(
                LvalueRef::bind(&mut (*this).allocator_),
                (n).wrapping_add(1_usize),
            );
            {
                let mut i: usize = 0_usize;
                'loop_: while (i) <= (n) {
                    'for_body: {
                        allocator_traits_construct_26(
                            LvalueRef::bind(&mut (*this).allocator_),
                            allocated.offset((i) as isize),
                        );
                    }
                    i.prefix_inc();
                }
            }
            return allocated;
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __deallocate(this: LvalueRef<Self>, mut allocated: *mut libc::c_char, mut n: usize) {
        let this = this.as_ptr() as *mut std_basic_string_char__std_char_traits_char___Al_char__;
        {
            if !((allocated).is_null()) {
                allocator_traits_deallocate_27(
                    LvalueRef::bind(&mut (*this).allocator_),
                    allocated,
                    (n).wrapping_add(1_usize),
                );
            }
        }
    }
    unsafe fn __next_capacity(this: LvalueRef<Const<Self>>, mut n: usize) -> usize {
        let this = this.as_ptr() as *const std_basic_string_char__std_char_traits_char___Al_char__;
        if (n)
            > (std_basic_string_char__std_char_traits_char___Al_char__::max_size(LvalueRef::bind(
                this,
            )))
        {
            std::process::abort();
        }
        return if ((n)
            < ((2_usize).wrapping_mul(
                std_basic_string_char__std_char_traits_char___Al_char__::capacity(LvalueRef::bind(
                    this,
                )),
            )))
            && ((n) > (anon_23___local as usize))
        {
            (2_usize).wrapping_mul(
                std_basic_string_char__std_char_traits_char___Al_char__::capacity(LvalueRef::bind(
                    this,
                )),
            )
        } else {
            n
        };
    }
    unsafe fn __grow(this: LvalueRef<Self>, mut n: usize) -> *mut libc::c_char {
        let this = this.as_ptr() as *mut std_basic_string_char__std_char_traits_char___Al_char__;
        let mut capacity: usize =
            std_basic_string_char__std_char_traits_char___Al_char__::__next_capacity(
                LvalueRef::bind((this).cast_const()),
                n,
            );
        let mut grown: *mut libc::c_char =
            std_basic_string_char__std_char_traits_char___Al_char__::__allocate(
                LvalueRef::bind(this),
                capacity,
            );
        {
            let _from: *const libc::c_char = ((*this).data_).cast_const();
            let _n: usize = (*this).size_;
            std_basic_string_char__std_char_traits_char___Al_char__::__copy(grown, _from, _n)
        };
        (*this).capacity_ = capacity;
        let mut old: *mut libc::c_char = (*this).data_;
        (*this).data_ = grown;
        return old;
    }
    unsafe fn __reallocate(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_ptr() as *mut std_basic_string_char__std_char_traits_char___Al_char__;
        let mut moved: *mut libc::c_char =
            std_basic_string_char__std_char_traits_char___Al_char__::__allocate(
                LvalueRef::bind(this),
                n,
            );
        {
            let _from: *const libc::c_char = ((*this).data_).cast_const();
            let _n: usize = (*this).size_;
            std_basic_string_char__std_char_traits_char___Al_char__::__copy(moved, _from, _n)
        };
        {
            let _allocated: *mut libc::c_char = (*this).data_;
            let _n: usize = (*this).capacity_;
            std_basic_string_char__std_char_traits_char___Al_char__::__deallocate(
                LvalueRef::bind(this),
                _allocated,
                _n,
            )
        };
        (*this).data_ = moved;
        (*this).capacity_ = n;
    }
}
impl Destructible for std_basic_string_char__std_char_traits_char___Al_char__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_basic_string_char__std_char_traits_char___Al_char__;
        {
            let _allocated: *mut libc::c_char = (*this).data_;
            let _n: usize = (*this).capacity_;
            std_basic_string_char__std_char_traits_char___Al_char__::__deallocate(
                LvalueRef::bind(this),
                _allocated,
                _n,
            )
        };
    }
}
impl Default for std_basic_string_char__std_char_traits_char___Al_char__ {
    fn default() -> Self {
        unsafe {
            std_basic_string_char__std_char_traits_char___Al_char__ {
                data_: std::ptr::null_mut(),
                size_: 0_usize,
                capacity_: 0_usize,
                empty_: (0 as libc::c_char),
                allocator_: <Al_char_>::default(),
            }
        }
    }
}
pub static mut npos_28: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 as usize });
pub type anon_29 = usize;
pub const anon_29___local: anon_29 = 7;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_basic_string_short__std_char_traits_short___std_allocator_short__ {
    data_: *mut i16,
    size_: usize,
    capacity_: usize,
    empty_: i16,
    allocator_: CxxAllocator<i16>,
}
impl std_basic_string_short__std_char_traits_short___std_allocator_short__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).data_).write(std::ptr::null_mut());
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).empty_).write(0_i16);
        (&raw mut (*this).allocator_).write(CxxAllocator::zero_init());
    }
    pub unsafe fn begin_24(this: LvalueRef<Self>) -> *mut i16 {
        let this = this.as_ptr()
            as *mut std_basic_string_short__std_char_traits_short___std_allocator_short__;
        return std_basic_string_short__std_char_traits_short___std_allocator_short__::__data(
            LvalueRef::bind(this),
        );
    }
    pub unsafe fn end_26(this: LvalueRef<Self>) -> *mut i16 {
        let this = this.as_ptr()
            as *mut std_basic_string_short__std_char_traits_short___std_allocator_short__;
        return std_basic_string_short__std_char_traits_short___std_allocator_short__::__data(
            LvalueRef::bind(this),
        )
        .offset(((*this).size_) as isize);
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr()
            as *const std_basic_string_short__std_char_traits_short___std_allocator_short__;
        return (*this).size_;
    }
    pub unsafe fn max_size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr()
            as *const std_basic_string_short__std_char_traits_short___std_allocator_short__;
        return (((18446744073709551615 as usize).wrapping_div(2_usize) as u64)
            .wrapping_div(::std::mem::size_of::<i16>() as u64) as u64)
            .wrapping_sub(1_u64) as usize;
    }
    pub unsafe fn capacity(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr()
            as *const std_basic_string_short__std_char_traits_short___std_allocator_short__;
        return if ((*this).capacity_) > (anon_29___local as usize) {
            (*this).capacity_
        } else {
            anon_29___local as usize
        };
    }
    pub unsafe fn append_56(
        this: LvalueRef<Self>,
        mut chars: *const i16,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_short__std_char_traits_short___std_allocator_short__> {
        let this = this.as_ptr()
            as *mut std_basic_string_short__std_char_traits_short___std_allocator_short__;
        if (n) > (((*this).capacity_).wrapping_sub((*this).size_)) {
            let mut old_capacity: usize = (*this).capacity_;
            let mut old: *mut i16 = {
                let _n: usize = ((*this).size_).wrapping_add(n);
                std_basic_string_short__std_char_traits_short___std_allocator_short__::__grow(
                    LvalueRef::bind(this),
                    _n,
                )
            };
            std_basic_string_short__std_char_traits_short___std_allocator_short__::__copy(
                (*this).data_.offset(((*this).size_) as isize),
                chars,
                n,
            );
            std_basic_string_short__std_char_traits_short___std_allocator_short__::__deallocate(
                LvalueRef::bind(this),
                old,
                old_capacity,
            );
        } else {
            std_basic_string_short__std_char_traits_short___std_allocator_short__::__copy(
                (*this).data_.offset(((*this).size_) as isize),
                chars,
                n,
            );
        }
        if (n) != (0_usize) {
            {
                let _n: usize = ((*this).size_).wrapping_add(n);
                std_basic_string_short__std_char_traits_short___std_allocator_short__::__set_size(
                    LvalueRef::bind(this),
                    _n,
                )
            };
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn append_58(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<std_basic_string_short__std_char_traits_short___std_allocator_short__>,
        >,
    ) -> LvalueRef<std_basic_string_short__std_char_traits_short___std_allocator_short__> {
        let this = this.as_ptr()
            as *mut std_basic_string_short__std_char_traits_short___std_allocator_short__;
        let other = other.as_ptr()
            as *const std_basic_string_short__std_char_traits_short___std_allocator_short__;
        return LvalueRef::bind(
            ({
                let __object = this;
                let _chars: *const i16 =
                    std_basic_string_short__std_char_traits_short___std_allocator_short__::data_113(
                        LvalueRef::bind(&raw const (*other)),
                    );
                let _n: usize = (*other).size_;
                std_basic_string_short__std_char_traits_short___std_allocator_short__::append_56(
                    LvalueRef::bind(__object),
                    _chars,
                    _n,
                )
            })
            .as_ptr()
                as *mut std_basic_string_short__std_char_traits_short___std_allocator_short__,
        );
    }
    pub unsafe fn append_60(
        this: LvalueRef<Self>,
        mut n: usize,
        mut c: i16,
    ) -> LvalueRef<std_basic_string_short__std_char_traits_short___std_allocator_short__> {
        let this = this.as_ptr()
            as *mut std_basic_string_short__std_char_traits_short___std_allocator_short__;
        if (n) > (((*this).capacity_).wrapping_sub((*this).size_)) {
            {
                let __object = this;
                let _n: usize = {
                    let _n: usize = ((*this).size_).wrapping_add(n);
                    std_basic_string_short__std_char_traits_short___std_allocator_short__::__next_capacity ( LvalueRef::bind(( this ) .cast_const() ) , _n , )
                };
                std_basic_string_short__std_char_traits_short___std_allocator_short__::__reallocate(
                    LvalueRef::bind(__object),
                    _n,
                )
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
                std_basic_string_short__std_char_traits_short___std_allocator_short__::__set_size(
                    LvalueRef::bind(this),
                    _n,
                )
            };
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_add_assign_65(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<std_basic_string_short__std_char_traits_short___std_allocator_short__>,
        >,
    ) -> LvalueRef<std_basic_string_short__std_char_traits_short___std_allocator_short__> {
        let this = this.as_ptr()
            as *mut std_basic_string_short__std_char_traits_short___std_allocator_short__;
        let other = other.as_ptr()
            as *const std_basic_string_short__std_char_traits_short___std_allocator_short__;
        return LvalueRef::bind(
            (std_basic_string_short__std_char_traits_short___std_allocator_short__::append_58(
                LvalueRef::bind(this),
                LvalueRef::bind(other),
            ))
            .as_ptr()
                as *mut std_basic_string_short__std_char_traits_short___std_allocator_short__,
        );
    }
    pub unsafe fn push_back(this: LvalueRef<Self>, mut c: i16) {
        let this = this.as_ptr()
            as *mut std_basic_string_short__std_char_traits_short___std_allocator_short__;
        std_basic_string_short__std_char_traits_short___std_allocator_short__::append_60(
            LvalueRef::bind(this),
            1_usize,
            c,
        );
    }
    pub unsafe fn data_113(this: LvalueRef<Const<Self>>) -> *const i16 {
        let this = this.as_ptr()
            as *const std_basic_string_short__std_char_traits_short___std_allocator_short__;
        return if !((*this).data_).is_null() {
            ((*this).data_).cast_const()
        } else {
            &(*this).empty_ as *const i16
        };
    }
    unsafe fn __copy(mut to: *mut i16, mut from: *const i16, mut n: usize) {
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
    unsafe fn __data(this: LvalueRef<Self>) -> *mut i16 {
        let this = this.as_ptr()
            as *mut std_basic_string_short__std_char_traits_short___std_allocator_short__;
        return if !((*this).data_).is_null() {
            (*this).data_
        } else {
            &mut (*this).empty_ as *mut i16
        };
    }
    unsafe fn __set_size(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_ptr()
            as *mut std_basic_string_short__std_char_traits_short___std_allocator_short__;
        (*this).size_ = n;
        if !((*this).data_).is_null() {
            (*(*this).data_.offset((n) as isize)) = 0_i16;
        }
    }
    unsafe fn __allocate(this: LvalueRef<Self>, mut n: usize) -> *mut i16 {
        let this = this.as_ptr()
            as *mut std_basic_string_short__std_char_traits_short___std_allocator_short__;
        {
            return Box::leak(
                (0..(n).wrapping_add(1_usize))
                    .map(|_| 0_i16)
                    .collect::<Box<[i16]>>(),
            )
            .as_mut_ptr();
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __deallocate(this: LvalueRef<Self>, mut allocated: *mut i16, mut n: usize) {
        let this = this.as_ptr()
            as *mut std_basic_string_short__std_char_traits_short___std_allocator_short__;
        {
            {
                let __p = allocated;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                            / ::std::mem::size_of::<i16>(),
                    )))
                }
            };
        }
    }
    unsafe fn __next_capacity(this: LvalueRef<Const<Self>>, mut n: usize) -> usize {
        let this = this.as_ptr()
            as *const std_basic_string_short__std_char_traits_short___std_allocator_short__;
        if (n)
            > (std_basic_string_short__std_char_traits_short___std_allocator_short__::max_size(
                LvalueRef::bind(this),
            ))
        {
            std::process::abort();
        }
        return if ((n)
            < ((2_usize).wrapping_mul(
                std_basic_string_short__std_char_traits_short___std_allocator_short__::capacity(
                    LvalueRef::bind(this),
                ),
            )))
            && ((n) > (anon_29___local as usize))
        {
            (2_usize).wrapping_mul(
                std_basic_string_short__std_char_traits_short___std_allocator_short__::capacity(
                    LvalueRef::bind(this),
                ),
            )
        } else {
            n
        };
    }
    unsafe fn __grow(this: LvalueRef<Self>, mut n: usize) -> *mut i16 {
        let this = this.as_ptr()
            as *mut std_basic_string_short__std_char_traits_short___std_allocator_short__;
        let mut capacity: usize =
            std_basic_string_short__std_char_traits_short___std_allocator_short__::__next_capacity(
                LvalueRef::bind((this).cast_const()),
                n,
            );
        let mut grown: *mut i16 =
            std_basic_string_short__std_char_traits_short___std_allocator_short__::__allocate(
                LvalueRef::bind(this),
                capacity,
            );
        {
            let _from: *const i16 = ((*this).data_).cast_const();
            let _n: usize = (*this).size_;
            std_basic_string_short__std_char_traits_short___std_allocator_short__::__copy(
                grown, _from, _n,
            )
        };
        (*this).capacity_ = capacity;
        let mut old: *mut i16 = (*this).data_;
        (*this).data_ = grown;
        return old;
    }
    unsafe fn __reallocate(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_ptr()
            as *mut std_basic_string_short__std_char_traits_short___std_allocator_short__;
        let mut moved: *mut i16 =
            std_basic_string_short__std_char_traits_short___std_allocator_short__::__allocate(
                LvalueRef::bind(this),
                n,
            );
        {
            let _from: *const i16 = ((*this).data_).cast_const();
            let _n: usize = (*this).size_;
            std_basic_string_short__std_char_traits_short___std_allocator_short__::__copy(
                moved, _from, _n,
            )
        };
        {
            let _allocated: *mut i16 = (*this).data_;
            let _n: usize = (*this).capacity_;
            std_basic_string_short__std_char_traits_short___std_allocator_short__::__deallocate(
                LvalueRef::bind(this),
                _allocated,
                _n,
            )
        };
        (*this).data_ = moved;
        (*this).capacity_ = n;
    }
}
impl Destructible for std_basic_string_short__std_char_traits_short___std_allocator_short__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std_basic_string_short__std_char_traits_short___std_allocator_short__;
        {
            let _allocated: *mut i16 = (*this).data_;
            let _n: usize = (*this).capacity_;
            std_basic_string_short__std_char_traits_short___std_allocator_short__::__deallocate(
                LvalueRef::bind(this),
                _allocated,
                _n,
            )
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Tr {
    __empty: EmptyObject,
}
impl Tr {
    pub unsafe fn up(mut c: libc::c_char) -> libc::c_char {
        return if ((c as i32) >= (('a' as libc::c_char) as i32))
            && ((c as i32) <= (('z' as libc::c_char) as i32))
        {
            (c as i32) - (32)
        } else {
            c as i32
        } as libc::c_char;
    }
    pub unsafe fn eq(mut a: libc::c_char, mut b: libc::c_char) -> bool {
        return (Tr::up(a) as i32) == (Tr::up(b) as i32);
    }
    pub unsafe fn lt(mut a: libc::c_char, mut b: libc::c_char) -> bool {
        return (Tr::up(a) as i32) < (Tr::up(b) as i32);
    }
    pub unsafe fn compare(
        mut a: *const libc::c_char,
        mut b: *const libc::c_char,
        mut n: usize,
    ) -> i32 {
        'loop_: while n != 0 {
            'for_body: {
                if Tr::lt(*a, *b) {
                    return -1_i32;
                }
                if Tr::lt(*b, *a) {
                    return 1;
                }
            }
            {
                {
                    n.prefix_dec();
                    a.prefix_inc()
                };
                b.prefix_inc()
            };
        }
        return 0;
    }
    pub unsafe fn find(
        mut s: *const libc::c_char,
        mut n: usize,
        c: LvalueRef<Const<libc::c_char>>,
    ) -> *const libc::c_char {
        let c = c.as_ptr() as *const libc::c_char;
        'loop_: while n != 0 {
            'for_body: {
                if Tr::eq(*s, *c) {
                    return s;
                }
            }
            {
                n.prefix_dec();
                s.prefix_inc()
            };
        }
        return std::ptr::null();
    }
}
pub static mut count_30: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 0 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Al_char_ {
    __empty: EmptyObject,
}
impl Al_char_ {
    pub unsafe fn allocate(this: LvalueRef<Self>, mut n: usize) -> *mut libc::c_char {
        let this = this.as_ptr() as *mut Al_char_;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut count_30)).prefix_inc();
        return {
            temporary!(__tmp_11: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
            <CxxAllocator<libc::c_char> as Cpp17Allocator>::allocate(
                (temporary!(__tmp_11 = CxxAllocator::zero_init())).bind_lvalue(),
                n,
            )
        };
    }
    pub unsafe fn deallocate(this: LvalueRef<Self>, mut p: *mut libc::c_char, mut n: usize) {
        let this = this.as_ptr() as *mut Al_char_;
        (*std::cell::LazyCell::force_mut(&mut *&raw mut count_30)).prefix_dec();
        {
            temporary!(__tmp_12: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
            <CxxAllocator<libc::c_char> as Cpp17Allocator>::deallocate(
                (temporary!(__tmp_12 = CxxAllocator::zero_init())).bind_lvalue(),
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
    object!(a, std_basic_string_char__Tr__std_allocator_char__, |a| {
        temporary!(__tmp_13: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
        std_basic_string_char__Tr__std_allocator_char__::constructor_10(
            a,
            c"Hello".as_ptr(),
            LvalueRef::bind(temporary!(__tmp_13 = CxxAllocator::zero_init())),
        )
    });
    object!(b, std_basic_string_char__Tr__std_allocator_char__, |b| {
        temporary!(__tmp_14: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
        std_basic_string_char__Tr__std_allocator_char__::constructor_10(
            b,
            c"hELLO".as_ptr(),
            LvalueRef::bind(temporary!(__tmp_14 = CxxAllocator::zero_init())),
        )
    });
    {
        match (match (match ({
            let mut __tmp_18 = {
                {
                    let _a: *const std_basic_string_char__Tr__std_allocator_char__ = &a;
                    operator_eq_15(LvalueRef::bind(_a), LvalueRef::bind(&b))
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(__tmp_18);
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream,)
        {
            (__tmp_17,) => {
                (*__tmp_17).put({
                    let _a: *const std_basic_string_char__Tr__std_allocator_char__ = &a;
                    operator_lt_16(LvalueRef::bind(_a), c"help".as_ptr())
                });
                &raw mut (*__tmp_17)
            }
        } as *mut Stream,)
        {
            (__tmp_16,) => {
                (*__tmp_16).put(std_basic_string_char__Tr__std_allocator_char__::find_123(
                    LvalueRef::bind(&raw const a),
                    c"LL".as_ptr(),
                    0_usize,
                ) as u64);
                &raw mut (*__tmp_16)
            }
        } as *mut Stream,)
        {
            (__tmp_15,) => {
                (*__tmp_15).put(std_basic_string_char__Tr__std_allocator_char__::find_124(
                    LvalueRef::bind(&raw const a),
                    'O' as libc::c_char,
                    0_usize,
                ) as u64);
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    std_basic_string_char__Tr__std_allocator_char__::insert_83(
        LvalueRef::bind(&raw mut a),
        0_usize,
        c"zz".as_ptr(),
    );
    {
        let __object = &raw mut a;
        let _position: *mut libc::c_char =
            std_basic_string_char__Tr__std_allocator_char__::begin_24(LvalueRef::bind(&raw mut a));
        std_basic_string_char__Tr__std_allocator_char__::insert_87_char_ptr_0(
            LvalueRef::bind(__object),
            _position,
            'c' as libc::c_char,
        )
    };
    std_basic_string_char__Tr__std_allocator_char__::insert_86(
        LvalueRef::bind(&raw mut a),
        0_usize,
        1_usize,
        'd' as libc::c_char,
    );
    std_basic_string_char__Tr__std_allocator_char__::erase(
        LvalueRef::bind(&raw mut a),
        0_usize,
        1_usize,
    );
    {
        let __object = &raw mut a;
        let _position: *mut libc::c_char =
            std_basic_string_char__Tr__std_allocator_char__::begin_24(LvalueRef::bind(&raw mut a));
        std_basic_string_char__Tr__std_allocator_char__::erase_94_char_ptr_0(
            LvalueRef::bind(__object),
            _position,
        )
    };
    std_basic_string_char__Tr__std_allocator_char__::replace_97(
        LvalueRef::bind(&raw mut a),
        0_usize,
        1_usize,
        c"b".as_ptr(),
    );
    {
        let __object = &raw mut a;
        let _first: *mut libc::c_char =
            std_basic_string_char__Tr__std_allocator_char__::begin_24(LvalueRef::bind(&raw mut a));
        let _last: *mut libc::c_char =
            std_basic_string_char__Tr__std_allocator_char__::begin_24(LvalueRef::bind(&raw mut a))
                .offset((1) as isize);
        std_basic_string_char__Tr__std_allocator_char__::replace_104_char_ptr_char_ptr_0_0(
            LvalueRef::bind(__object),
            _first,
            _last,
            2_usize,
            'c' as libc::c_char,
        )
    };
    object!(c, std_basic_string_char__Tr__std_allocator_char__, |c| {
        temporary!(__tmp_20: std_basic_string_char__Tr__std_allocator_char__ = ZeroInitialization::zero_init());
        temporary!(__tmp_19: std_basic_string_char__Tr__std_allocator_char__ = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_19, {
                temporary!(
                    __tmp_20,
                    operator_add_12(&raw mut __tmp_20, 'c' as libc::c_char, LvalueRef::bind(&a),)
                );
                operator_add_13(
                    &raw mut __tmp_19,
                    RvalueRef::bind(&mut __tmp_20),
                    LvalueRef::bind(&b),
                )
            });
            operator_add_14(c, RvalueRef::bind(&mut __tmp_19), c"d".as_ptr())
        }
    });
    {
        match ({
            {
                let mut __tmp_22 = {
                    std_basic_string_char__Tr__std_allocator_char__::c_str(LvalueRef::bind(
                        &raw const c,
                    ))
                };
                (*libcc2rs::cout_unsafe()).put_c_str((__tmp_22) as *const libc::c_char);
            };
            {
                (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream,)
        {
            (__tmp_21,) => {
                (*__tmp_21).put(std_basic_string_char__Tr__std_allocator_char__::size(
                    LvalueRef::bind(&raw const c),
                ) as u64);
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    {
        object!(
            x,
            std_basic_string_char__std_char_traits_char___Al_char__,
            |x| {
                temporary!(__tmp_23: Al_char_ = ZeroInitialization::zero_init());
                std_basic_string_char__std_char_traits_char___Al_char__::constructor_10(
                    x,
                    c"some long string, longer than any buffer".as_ptr(),
                    LvalueRef::bind(temporary!(__tmp_23 = <Al_char_>::default())),
                )
            }
        );
        object!(
            y,
            std_basic_string_char__std_char_traits_char___Al_char__,
            |y| ({
                let _a: *const std_basic_string_char__std_char_traits_char___Al_char__ = &x;
                operator_add_19(y, LvalueRef::bind(_a), c"!".as_ptr())
            })
        );
        match ((({
            let _os: *mut Stream = &mut (*(({
                let _os: *mut Stream = &mut (*libcc2rs::cout_unsafe());
                operator_shl_20(LvalueRef::bind(_os), LvalueRef::bind(&x))
            })
            .as_ptr() as *mut Stream));
            operator_shl_20(LvalueRef::bind(_os), LvalueRef::bind(&y))
        })
        .as_ptr() as *mut Stream) as *mut Stream,)
        {
            (__tmp_24,) => {
                (*__tmp_24).put('\n' as libc::c_char);
            }
        };
        let mut in_: Stream = {
            temporary!(__tmp_25: Vec<libc::c_char> = ZeroInitialization::zero_init());
            Stream::from_bytes(
                string_bytes(
                    &(*temporary!(
                        __tmp_25 = std::slice::from_raw_parts(
                            c"first second,third".as_ptr(),
                            (0..)
                                .take_while(|&i| *(c"first second,third".as_ptr()).add(i) != 0)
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
        {
            let _is: *mut Stream = &mut in_;
            operator_shr_21(LvalueRef::bind(_is), LvalueRef::bind(&mut x))
        };
        getline_22(
            LvalueRef::bind(&mut in_),
            LvalueRef::bind(&mut y),
            ',' as libc::c_char,
        );
        match ((({
            let _os: *mut Stream = &mut (*match ((({
                let _os: *mut Stream = &mut (*libcc2rs::cout_unsafe());
                operator_shl_20(LvalueRef::bind(_os), LvalueRef::bind(&x))
            })
            .as_ptr() as *mut Stream)
                as *mut Stream,)
            {
                (__tmp_27,) => {
                    (*__tmp_27).put('|' as libc::c_char);
                    &mut (*__tmp_27)
                }
            });
            operator_shl_20(LvalueRef::bind(_os), LvalueRef::bind(&y))
        })
        .as_ptr() as *mut Stream) as *mut Stream,)
        {
            (__tmp_26,) => {
                (*__tmp_26).put('\n' as libc::c_char);
            }
        };
    }
    {
        {
            (*libcc2rs::cout_unsafe())
                .put(*std::cell::LazyCell::force_mut(&mut *&raw mut count_30));
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    object!(
        sh,
        std_basic_string_short__std_char_traits_short___std_allocator_short__::constructor_1()
    );
    std_basic_string_short__std_char_traits_short___std_allocator_short__::push_back(
        LvalueRef::bind(&raw mut sh),
        3_i16,
    );
    std_basic_string_short__std_char_traits_short___std_allocator_short__::append_60(
        LvalueRef::bind(&raw mut sh),
        3_usize,
        4_i16,
    );
    {
        let _other: *const std_basic_string_short__std_char_traits_short___std_allocator_short__ =
            &sh;
        std_basic_string_short__std_char_traits_short___std_allocator_short__ :: operator_add_assign_65 ( LvalueRef::bind(&raw mut sh ) , LvalueRef ::bind ( _other ) , )
    };
    {
        let mut __begin1: *mut i16 =
            std_basic_string_short__std_char_traits_short___std_allocator_short__::begin_24(
                LvalueRef::bind(&raw mut sh),
            );
        let mut __end1: *mut i16 =
            std_basic_string_short__std_char_traits_short___std_allocator_short__::end_26(
                LvalueRef::bind(&raw mut sh),
            );
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut v: i16 = *__begin1;
            {
                {
                    (*libcc2rs::cout_unsafe()).put(v);
                };
                {
                    (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                }
            };
        }
    }
    {
        {
            let mut __tmp_28 = {
                std_basic_string_short__std_char_traits_short___std_allocator_short__::size(
                    LvalueRef::bind(&raw const sh),
                ) as u64
            };
            (*libcc2rs::cout_unsafe()).put(__tmp_28);
        };
        {
            (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
        }
    };
    object!(
        w,
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        |w| {
            temporary!(__tmp_29: CxxAllocator<i32> = ZeroInitialization::zero_init());
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_10(w, [97 as i32 , 98 as i32 , 99 as i32 , 0 as i32 , ] .as_ptr() , LvalueRef::bind(temporary!(__tmp_29 = CxxAllocator::zero_init() ) ))
        }
    );
    {
        let __object = &raw mut w;
        let _position: *mut i32 =
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_24(
                LvalueRef::bind(&raw mut w),
            );
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::insert_87_wchar_t_ptr_0 ( LvalueRef::bind(__object) , _position ,   99 as i32   , )
    };
    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::insert_86(
        LvalueRef::bind(&raw mut w),
        0_usize,
        2_usize,
        100 as i32,
    );
    object!(
        w2,
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        |w2| std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::substr(
            LvalueRef::bind(&raw const w),
            w2,
            1_usize,
            18446744073709551615 as usize,
        )
    );
    {
        temporary!(__tmp_33: std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ = ZeroInitialization::zero_init());
        {
            match (match ({
                let mut __tmp_32 = {
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::size ( LvalueRef::bind(&raw const w2 ) , ) as u64
                };
                {
                    (*libcc2rs::cout_unsafe()).put(__tmp_32);
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream,)
            {
                (__tmp_31,) => {
                    (  * __tmp_31   ).put(     { let _a: *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__  = & w2 ; operator_eq_7 ( LvalueRef ::bind ( _a ) , [100 as i32 , 99 as i32 , 97 as i32 , 98 as i32 , 99 as i32 , 0 as i32 , ] .as_ptr() , ) }      );
                    &raw mut (*__tmp_31)
                }
            } as *mut Stream,)
            {
                (__tmp_30,) => {
                    (  * __tmp_30   ).put(   ( std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ :: operator_call_1_class_std_basic_string_char_ ( LvalueRef::bind(& ( * (temporary!(__tmp_33 = <std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ >::default() ) ) ) ) , LvalueRef ::bind ( & w ) , ) ) . wrapping_rem ( 7_usize ) as u64    );
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        }
    };
    0
}
pub unsafe fn allocator_traits_allocate_25(
    allocator: LvalueRef<Al_char_>,
    mut size: usize,
) -> *mut libc::c_char {
    let allocator = allocator.as_ptr() as *mut Al_char_;
    return Al_char_::allocate(LvalueRef::bind(&raw mut (*allocator)), size);
}
pub unsafe fn allocator_traits_deallocate_27(
    allocator: LvalueRef<Al_char_>,
    mut pointer: *mut libc::c_char,
    mut size: usize,
) {
    let allocator = allocator.as_ptr() as *mut Al_char_;
    Al_char_::deallocate(LvalueRef::bind(&raw mut (*allocator)), pointer, size);
}
pub unsafe fn __allocator_construct_31(
    mut _a0: i64,
    _a1: LvalueRef<Al_char_>,
    mut object: *mut libc::c_char,
) {
    let _a1 = _a1.as_ptr() as *mut Al_char_;
    {
        let __p: *mut libc::c_char = (object as *mut ::libc::c_void).cast();
        (__p).write(0 as libc::c_char);
        __p
    };
}
pub unsafe fn allocator_traits_construct_26(
    allocator: LvalueRef<Al_char_>,
    mut object: *mut libc::c_char,
) {
    let allocator = allocator.as_ptr() as *mut Al_char_;
    __allocator_construct_31(0_i64, LvalueRef::bind(allocator), object);
}
pub unsafe fn char_traits_eq_9(a: LvalueRef<Const<i32>>, b: LvalueRef<Const<i32>>) -> bool {
    let a = a.as_ptr() as *const i32;
    let b = b.as_ptr() as *const i32;
    return (*a) == (*b);
}
pub unsafe fn char_traits_eq_24(
    a: LvalueRef<Const<libc::c_char>>,
    b: LvalueRef<Const<libc::c_char>>,
) -> bool {
    let a = a.as_ptr() as *const libc::c_char;
    let b = b.as_ptr() as *const libc::c_char;
    return ((*a) as i32) == ((*b) as i32);
}
pub unsafe fn char_traits_lt_10(a: LvalueRef<Const<i32>>, b: LvalueRef<Const<i32>>) -> bool {
    let a = a.as_ptr() as *const i32;
    let b = b.as_ptr() as *const i32;
    {
        return (*a) < (*b);
    }
    panic!("ub: non-void function does not return a value")
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_in_place_index_t_0_;
impl CopyAssignable for std_basic_string_char__Tr__std_allocator_char__ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_char__Tr__std_allocator_char__::copy_assign is never defined"
        )
    }
}
impl MoveAssignable for std_basic_string_char__Tr__std_allocator_char__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_char__Tr__std_allocator_char__::move_assign is never defined"
        )
    }
}
impl CopyAssignable for std_basic_string_char__std_char_traits_char___Al_char__ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_char__std_char_traits_char___Al_char__::copy_assign is never defined"
        )
    }
}
impl MoveAssignable for std_basic_string_char__std_char_traits_char___Al_char__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_char__std_char_traits_char___Al_char__::move_assign is never defined"
        )
    }
}
impl CopyAssignable for std_basic_string_short__std_char_traits_short___std_allocator_short__ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_short__std_char_traits_short___std_allocator_short__::copy_assign is never defined"
        )
    }
}
impl MoveAssignable for std_basic_string_short__std_char_traits_short___std_allocator_short__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_short__std_char_traits_short___std_allocator_short__::move_assign is never defined"
        )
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
    std::cell::LazyCell::force(&*&raw const in_place_index_0);
    std::cell::LazyCell::force(&*&raw const npos_6);
    std::cell::LazyCell::force(&*&raw const npos_11);
    std::cell::LazyCell::force(&*&raw const npos_18);
    std::cell::LazyCell::force(&*&raw const npos_28);
    std::cell::LazyCell::force(&*&raw const count_30);
}
