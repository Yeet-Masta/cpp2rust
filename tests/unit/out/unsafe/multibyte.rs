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
pub struct itimerspec {
    pub it_interval: ::libc::timespec,
    pub it_value: ::libc::timespec,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union sigval {
    pub sival_int: i32,
    pub sival_ptr: *mut ::libc::c_void,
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
        let allocator = (allocator.as_ptr() as *const CxxAllocator<i32>);
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(
            this,
            LvalueRef::bind(allocator),
        );
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_61_const_char_ptr_void ( LvalueRef::bind(this ) , first , last , ) ;
    }
}
pub static mut npos_1: libcc2rs::LazyStatic<usize> =
    libcc2rs::LazyStatic::new(|| unsafe { (-1_i32 as usize) });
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
        let allocator = (allocator.as_ptr() as *const CxxAllocator<i32>);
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
        let allocator = (allocator.as_ptr() as *const CxxAllocator<i32>);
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
        let allocator = (allocator.as_ptr() as *const CxxAllocator<i32>);
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(
            this,
            LvalueRef::bind(allocator),
        );
        ({
            let _chars: *const i32 = chars;
            let _n: usize  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__length ( chars , ) ;
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56(
                LvalueRef::bind(this),
                _chars,
                _n,
            )
        });
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        return (*this).size_;
    }
    pub unsafe fn max_size(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        return ((((18446744073709551615 as usize).wrapping_div(2_usize) as u64)
            .wrapping_div((::std::mem::size_of::<i32>() as u64)) as u64)
            .wrapping_sub(1_u64) as usize);
    }
    pub unsafe fn capacity(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        return if (((*this).capacity_) > (anon_2___local as usize)) {
            (*this).capacity_
        } else {
            (anon_2___local as usize)
        };
    }
    pub unsafe fn append_56(
        this: LvalueRef<Self>,
        mut chars: *const i32,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        if ((n) > (((*this).capacity_).wrapping_sub((*this).size_))) {
            let mut old_capacity: usize = (*this).capacity_;
            let mut old: *mut i32 = ({
                let _n: usize = ((*this).size_).wrapping_add(n);
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__grow(
                    LvalueRef::bind(this),
                    _n,
                )
            });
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
        if ((n) != (0_usize)) {
            ({
                let _n: usize = ((*this).size_).wrapping_add(n);
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size ( LvalueRef::bind(this ) , _n , )
            });
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn append_57(
        this: LvalueRef<Self>,
        mut chars: *const i32,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        return LvalueRef ::bind ( ((( { let _chars: *const i32  = chars ; let _n: usize  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__length ( chars , ) ; std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56 ( LvalueRef::bind(this ) , _chars , _n , ) } ) ).as_ptr() as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ ) ) ;
    }
    pub unsafe fn append_58(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        let other = (other.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        return LvalueRef ::bind ( ((( { let _chars: *const i32  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind(&raw const ( * other ) ) , ) ; let _n: usize  = ( * other ) . size_ ; std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56 ( LvalueRef::bind(this ) , _chars , _n , ) } ) ).as_ptr() as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ ) ) ;
    }
    pub unsafe fn append_60(
        this: LvalueRef<Self>,
        mut n: usize,
        mut c: i32,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        if ((n) > (((*this).capacity_).wrapping_sub((*this).size_))) {
            ({
                let _n: usize = ({
                    let _n: usize = ((*this).size_).wrapping_add(n);
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__next_capacity ( LvalueRef::bind(( this ) .cast_const() ) , _n , )
                });
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__reallocate ( LvalueRef::bind(this ) , _n , )
            });
        }
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < (n)) {
                'for_body: {
                    (*(*this)
                        .data_
                        .offset((((*this).size_).wrapping_add(i)) as isize)) = c;
                }
                i.prefix_inc();
            }
        }
        if ((n) != (0_usize)) {
            ({
                let _n: usize = ((*this).size_).wrapping_add(n);
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size ( LvalueRef::bind(this ) , _n , )
            });
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_add_assign_66(
        this: LvalueRef<Self>,
        mut chars: *const i32,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        return LvalueRef ::bind ( ((std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_57 ( LvalueRef::bind(this ) , chars , ) ).as_ptr() as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ ) ) ;
    }
    pub unsafe fn push_back(this: LvalueRef<Self>, mut c: i32) {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_60(
            LvalueRef::bind(this),
            1_usize,
            c,
        );
    }
    pub unsafe fn c_str(this: LvalueRef<Const<Self>>) -> *const i32 {
        let this = (this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        return std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind(this ) , ) ;
    }
    pub unsafe fn data_113(this: LvalueRef<Const<Self>>) -> *const i32 {
        let this = (this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        return if !((*this).data_).is_null() {
            ((*this).data_).cast_const()
        } else {
            (&(*this).empty_ as *const i32)
        };
    }
    unsafe fn __length(mut chars: *const i32) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_0: i32 = ZeroInitialization::zero_init());
            !({
                temporary!(__tmp_0 = 0_i32);
                char_traits_eq_3(
                    LvalueRef::bind(&(*chars.offset((n) as isize))),
                    LvalueRef::bind(&mut __tmp_0),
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
            'loop_: while ((i) < (n)) {
                'for_body: {
                    (*to.offset((i) as isize)) = (*from.offset((i) as isize));
                }
                i.prefix_inc();
            }
        }
    }
    unsafe fn __set_size(this: LvalueRef<Self>, mut n: usize) {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        (*this).size_ = n;
        if !((*this).data_).is_null() {
            (*(*this).data_.offset((n) as isize)) = 0_i32;
        }
    }
    unsafe fn __allocate(this: LvalueRef<Self>, mut n: usize) -> *mut i32 {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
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
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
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
        let this = (this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        if ( ( n ) > ( std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::max_size ( LvalueRef::bind(this ) , ) ) ) { std::process::abort() ;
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
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        let mut capacity : usize = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__next_capacity ( LvalueRef::bind(( this ) .cast_const() ) , n , ) ;
        let mut grown: *mut i32 =
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__allocate(
                LvalueRef::bind(this),
                capacity,
            );
        ({
            let _from: *const i32 = ((*this).data_).cast_const();
            let _n: usize = (*this).size_;
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                grown, _from, _n,
            )
        });
        (*this).capacity_ = capacity;
        let mut old: *mut i32 = (*this).data_;
        (*this).data_ = grown;
        return old;
    }
    unsafe fn __reallocate(this: LvalueRef<Self>, mut n: usize) {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        let mut moved: *mut i32 =
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__allocate(
                LvalueRef::bind(this),
                n,
            );
        ({
            let _from: *const i32 = ((*this).data_).cast_const();
            let _n: usize = (*this).size_;
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                moved, _from, _n,
            )
        });
        ({
            let _allocated: *mut i32 = (*this).data_;
            let _n: usize = (*this).capacity_;
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__deallocate ( LvalueRef::bind(this ) , _allocated , _n , )
        });
        (*this).data_ = moved;
        (*this).capacity_ = n;
    }
    pub unsafe fn append_61_const_char_ptr_void(
        this: LvalueRef<Self>,
        mut first: *const libc::c_char,
        mut last: *const libc::c_char,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        object!(chars, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1());
        'loop_: while ((first) != (last)) {
            'for_body: {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back ( LvalueRef::bind(&raw mut chars ) , ( ( * first ) as i32 ) , ) ;
            }
            first.prefix_inc();
        }
        return LvalueRef ::bind ( ((std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( & chars ) , ) ).as_ptr() as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ ) ) ;
    }
}
impl Destructible for std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__);
        ({
            let _allocated: *mut i32 = (*this).data_;
            let _n: usize = (*this).capacity_;
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__deallocate ( LvalueRef::bind(this ) , _allocated , _n , )
        });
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
    let mut w: [i32; 20] = [0_i32; 20];
    let mut n: usize = libcc2rs::c_api::mbstowcs((w.as_mut_ptr()), (c"abc".as_ptr()), (20_usize));
    libc::printf(
        c"%zu %d %zu\n".as_ptr() as *const libc::c_char,
        (n),
        (((w[(2) as usize]) == (99 as i32)) as i32),
        (libcc2rs::c_api::mbstowcs((std::ptr::null_mut()), (c"four".as_ptr()), (0_usize))),
    );
    let mut b: [libc::c_char; 20] = [(0 as libc::c_char); 20];
    n = libcc2rs::c_api::wcstombs(
        (b.as_mut_ptr()),
        ([120 as i32, 121 as i32, 122 as i32, 0 as i32].as_ptr()),
        (20_usize),
    );
    libc::printf(
        c"%zu %s\n".as_ptr() as *const libc::c_char,
        (n),
        (b.as_mut_ptr()),
    );
    let mut c: i32 = 0_i32;
    let mut len: i32 = libcc2rs::c_api::mbtowc((&mut c as *mut i32), (c"q".as_ptr()), (1_usize));
    libc::printf(
        c"%d %d %d %d\n".as_ptr() as *const libc::c_char,
        (len),
        (((c) == (113 as i32)) as i32),
        (libcc2rs::c_api::wctomb((b.as_mut_ptr()), (114 as i32))),
        (((b[(0) as usize] as i32) == (('r' as libc::c_char) as i32)) as i32),
    );
    libc::printf(
        c"%d %d %d\n".as_ptr() as *const libc::c_char,
        (libcc2rs::c_api::mblen((c"ab".as_ptr()), (2_usize))),
        (((libcc2rs::c_api::btowc((('a' as libc::c_char) as i32))) == ((97 as i32) as u32)) as i32),
        (libcc2rs::c_api::wctob(((122 as i32) as u32))),
    );
    libc::printf(
        c"%zu %d\n".as_ptr() as *const libc::c_char,
        (libc::wcslen(([102 as i32, 111 as i32, 117 as i32, 114 as i32, 0 as i32].as_ptr()))),
        (((libcc2rs::c_api::wcscmp(
            ([97 as i32, 0 as i32].as_ptr()),
            ([98 as i32, 0 as i32].as_ptr()),
        )) < (0)) as i32),
    );
    libc::printf(
        c"%d %s\n".as_ptr() as *const libc::c_char,
        (((libc::setlocale((6), (c"no_SUCH".as_ptr()))).is_null()) as i32),
        (libc::setlocale((6), (std::ptr::null()))),
    );
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (((libcc2rs::c_api::mbstowcs((w.as_mut_ptr()), (c"\xff".as_ptr()), (5_usize)))
            == (-1_i32 as usize)) as i32),
    );
    if !(libc::setlocale((6), (c"C.UTF-8".as_ptr()))).is_null() {
        n = libcc2rs::c_api::mbstowcs(
            (w.as_mut_ptr()),
            (c"\xc3\xa9\xe2\x82\xac!".as_ptr()),
            (20_usize),
        );
        libc::printf(
            c"%zu %x %x\n".as_ptr() as *const libc::c_char,
            (n),
            (w[(0) as usize] as u32),
            (w[(1) as usize] as u32),
        );
        n = libcc2rs::c_api::wcstombs((b.as_mut_ptr()), ((w.as_mut_ptr()).cast_const()), (4_usize));
        libc::printf(
            c"%zu %zu %.*s\n".as_ptr() as *const libc::c_char,
            (n),
            (libcc2rs::c_api::wcstombs(
                (std::ptr::null_mut()),
                ((w.as_mut_ptr()).cast_const()),
                (0_usize),
            )),
            (n as i32),
            (b.as_mut_ptr()),
        );
        libc::printf(
            c"%d %d\n".as_ptr() as *const libc::c_char,
            (libcc2rs::c_api::mblen((c"\xe2\x82\xac".as_ptr()), (6_usize))),
            (libcc2rs::c_api::mbtowc((&mut c as *mut i32), (c"\xe2\x82\xac".as_ptr()), (2_usize))),
        );
    }
    let mut end: *mut i32 = std::ptr::null_mut();
    let mut u: u64 = libcc2rs::c_api::wcstoul(
        ([
            102 as i32, 102 as i32, 32 as i32, 114 as i32, 101 as i32, 115 as i32, 116 as i32,
            0 as i32,
        ]
        .as_ptr()),
        (&mut end as *mut *mut i32),
        (16),
    );
    let mut ll: i64 = libcc2rs::c_api::wcstol(
        ([45 as i32, 49 as i32, 50 as i32, 0 as i32].as_ptr()),
        (std::ptr::null_mut()),
        (10),
    );
    libc::printf(
        c"%lu %d %lld %.1f\n".as_ptr() as *const libc::c_char,
        (u),
        (((*end) == (32 as i32)) as i32),
        (ll),
        ((libcc2rs::c_api::wcstof(
            ([49 as i32, 46 as i32, 53 as i32, 0 as i32].as_ptr()),
            (std::ptr::null_mut()),
        )) as f64),
    );
    libc::printf(
        c"%zu %zu %d\n".as_ptr() as *const libc::c_char,
        (libcc2rs::c_api::wcsspn(
            ([97 as i32, 97 as i32, 98 as i32, 99 as i32, 0 as i32].as_ptr()),
            ([97 as i32, 98 as i32, 0 as i32].as_ptr()),
        )),
        (libcc2rs::c_api::wcscspn(
            ([120 as i32, 121 as i32, 122 as i32, 44 as i32, 0 as i32].as_ptr()),
            ([44 as i32, 59 as i32, 0 as i32].as_ptr()),
        )),
        (((*libcc2rs::c_api::wcspbrk(
            ([97 as i32, 59 as i32, 98 as i32, 0 as i32].as_ptr()),
            ([59 as i32, 0 as i32].as_ptr()),
        )) == (59 as i32)) as i32),
    );
    let mut copy: *mut i32 =
        libcc2rs::c_api::wcsdup(([100 as i32, 117 as i32, 112 as i32, 0 as i32].as_ptr()));
    libc::printf(c"%ls\n".as_ptr() as *const libc::c_char, (copy));
    c_free((copy as *mut ::libc::c_void));
    let mut out: [i32; 16] = [0_i32; 16];
    len = libcc2rs::c_api::swprintf(
        out.as_mut_ptr() as *mut i32,
        16_usize as usize,
        [
            37 as i32, 100 as i32, 45 as i32, 37 as i32, 108 as i32, 115 as i32, 45 as i32,
            37 as i32, 115 as i32, 0 as i32,
        ]
        .as_ptr() as *const i32,
        (7),
        ([119 as i32, 0 as i32].as_ptr()),
        (c"n".as_ptr()),
    );
    libc::printf(
        c"%d %ls\n".as_ptr() as *const libc::c_char,
        (len),
        (out.as_mut_ptr()),
    );
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        (((libcc2rs::c_api::swprintf(
            out.as_mut_ptr() as *mut i32,
            3_usize as usize,
            [37 as i32, 100 as i32, 0 as i32].as_ptr() as *const i32,
            (12345),
        )) < (0)) as i32),
    );
    object!(
        ws,
        (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__),
        |ws| {
            temporary!(__tmp_1: CxxAllocator<i32> = ZeroInitialization::zero_init());
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_10(ws, [119 as i32 , 105 as i32 , 100 as i32 , 101 as i32 , 0 as i32 , ] .as_ptr() , LvalueRef::bind(temporary!(__tmp_1 = CxxAllocator::zero_init() ) ))
        }
    );
    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ :: operator_add_assign_66 ( LvalueRef::bind(&raw mut ws ) , [32 as i32 , 115 as i32 , 116 as i32 , 114 as i32 , 105 as i32 , 110 as i32 , 103 as i32 , 0 as i32 , ] .as_ptr() , ) ;
    libc::printf(
        c"%ls %zu\n".as_ptr() as *const libc::c_char,
        (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::c_str(
            LvalueRef::bind(&raw const ws),
        )),
        (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::size(
            LvalueRef::bind(&raw const ws),
        )),
    );
    libc::fclose((c_stdout()));
    0
}
pub unsafe fn char_traits_eq_3(a: LvalueRef<Const<i32>>, b: LvalueRef<Const<i32>>) -> bool {
    let a = (a.as_ptr() as *const i32);
    let b = (b.as_ptr() as *const i32);
    return ((*a) == (*b));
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
    libcc2rs::LazyStatic::get(&raw mut npos_1);
}
