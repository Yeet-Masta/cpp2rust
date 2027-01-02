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
pub struct std_reverse_iterator_const_char16_t_ptr_ {
    base_: *const u16,
}
impl std_reverse_iterator_const_char16_t_ptr_ {}
impl IteratorTraits for std_reverse_iterator_const_char16_t_ptr_ {
    type DifferenceType = isize;
    type ValueType = u16;
    type Pointer = *const u16;
    type Reference = LvalueRef<Const<u16>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_const_char32_t_ptr_ {
    base_: *const u32,
}
impl std_reverse_iterator_const_char32_t_ptr_ {}
impl IteratorTraits for std_reverse_iterator_const_char32_t_ptr_ {
    type DifferenceType = isize;
    type ValueType = u32;
    type Pointer = *const u32;
    type Reference = LvalueRef<Const<u32>>;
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
pub struct std_reverse_iterator_char16_t_ptr_ {
    base_: *mut u16,
}
impl std_reverse_iterator_char16_t_ptr_ {}
impl IteratorTraits for std_reverse_iterator_char16_t_ptr_ {
    type DifferenceType = isize;
    type ValueType = u16;
    type Pointer = *mut u16;
    type Reference = LvalueRef<u16>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_char32_t_ptr_ {
    base_: *mut u32,
}
impl std_reverse_iterator_char32_t_ptr_ {}
impl IteratorTraits for std_reverse_iterator_char32_t_ptr_ {
    type DifferenceType = isize;
    type ValueType = u32;
    type Pointer = *mut u32;
    type Reference = LvalueRef<u32>;
    type IteratorCategory = RandomAccessIteratorTag;
}
pub unsafe fn __random_below_0(
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
    mut range: u64,
) -> u64 {
    let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
    let mut product : u128 = (   ( std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ :: operator_call ( LvalueRef::bind(&raw mut ( * g ) ) , ) as u64 ) as u128   ) . wrapping_mul (   range as u128   ) ;
    let mut low: u64 = product as u64;
    if (low) < (range) {
        let threshold: u64 = ((range).wrapping_neg() as u64).wrapping_rem(range);
        'loop_: while (low) < (threshold) {
            product = (   ( std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ :: operator_call ( LvalueRef::bind(&raw mut ( * g ) ) , ) as u64 ) as u128   ) . wrapping_mul (   range as u128   ) ;
            low = product as u64;
        }
    }
    return ((product) >> (64 as i32)) as u64;
}
pub unsafe fn __random_below_1(
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
    mut range: u32,
) -> u32 {
    let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
    let mut product : u64 = (   ( std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ :: operator_call ( LvalueRef::bind(&raw mut ( * g ) ) , ) as u32 ) as u64   ) . wrapping_mul (   range as u64   ) ;
    let mut low: u32 = product as u32;
    if (low) < (range) {
        let threshold: u32 = ((range).wrapping_neg() as u32).wrapping_rem(range);
        'loop_: while (low) < (threshold) {
            product = (   ( std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ :: operator_call ( LvalueRef::bind(&raw mut ( * g ) ) , ) as u32 ) as u64   ) . wrapping_mul (   range as u64   ) ;
            low = product as u32;
        }
    }
    return ((product) >> (32 as i32)) as u32;
}
pub unsafe fn __random_up_to_2(
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
    mut range: u64,
) -> u64 {
    let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
    let generated : u64 = (   ( std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::max ( ) as u64 ) as u64   ) . wrapping_sub (   ( std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::min ( ) as u64 ) as u64   ) ;
    if (generated) > (range) {
        let n: u64 = (range).wrapping_add(1_u64);
        {
            return __random_below_0(LvalueRef::bind(g), n as u64) as u64;
        }
        {}
        let scale: u64 = (generated).wrapping_div(n);
        let end: u64 = (n).wrapping_mul(scale);
        let mut result : u64 = (   std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ :: operator_call ( LvalueRef::bind(&raw mut ( * g ) ) , ) as u64   ) . wrapping_sub (   ( std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::min ( ) as u64 ) as u64   ) ;
        'loop_: while (result) >= (end) {
            result = (   std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ :: operator_call ( LvalueRef::bind(&raw mut ( * g ) ) , ) as u64   ) . wrapping_sub (   ( std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::min ( ) as u64 ) as u64   ) ;
        }
        return (result).wrapping_div(scale);
    }
    if (generated) < (range) {
        let n: u64 = (generated).wrapping_add(1_u64);
        'loop_: while true {
            let high: u64 = (n).wrapping_mul(__random_up_to_2(
                LvalueRef::bind(g),
                (range).wrapping_div(::std::hint::black_box(n)),
            ));
            let result : u64 = ( high ) . wrapping_add (   (   std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ :: operator_call ( LvalueRef::bind(&raw mut ( * g ) ) , ) as u64   ) . wrapping_sub (   ( std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::min ( ) as u64 ) as u64   )   ) ;
            if ((result) <= (range)) && ((result) >= (high)) {
                return result;
            }
        }
    }
    return (   std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ :: operator_call ( LvalueRef::bind(&raw mut ( * g ) ) , ) as u64   ) . wrapping_sub (   ( std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::min ( ) as u64 ) as u64   ) ;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std_exception {
    pub __vptr: VPtr<std_exception_VTable>,
}
pub struct std_exception_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std_exception, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std_exception),
    pub __destroy: unsafe fn(*mut std_exception),
    pub what: unsafe fn(LvalueRef<Const<std_exception>>) -> *const libc::c_char,
}
impl std_exception {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_exception>(c"St9exception"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_exception::what(LvalueRef::bind(__this.as_ptr() as *const std_exception))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<std_exception>>) -> *const libc::c_char {
        let __f = (*(this.as_ptr() as *const std_exception)).__vptr.get().what;
        __f(this)
    }
}
impl std_exception {
    unsafe fn delete_virtual(__p: *mut std_exception) {
        let __p = __p as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_exception {
    unsafe fn destroy_virtual(this: LvalueRef<std_exception>) {
        let __p = this.as_ptr() as *mut std_exception;
        let __p = __p as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_exception {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<std_exception>>) {
        let _a0 = _a0.as_ptr() as *const std_exception;
        (&raw mut (*this).__vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_exception;
        return c"std::exception".as_ptr();
    }
}
impl Destructible for std_exception {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_exception;
        (&raw mut (*this).__vptr).write(VPtr::new(&std_exception::__VTABLE_0));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_type_info {
    name_: *const libc::c_char,
}
impl std_type_info {
    pub unsafe fn constructor_1(this: *mut Self, mut name: *const libc::c_char) {
        (&raw mut (*this).name_).write(name);
    }
    pub unsafe fn name(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_type_info;
        return (*this).name_;
    }
    pub unsafe fn before(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_type_info;
        let other = other.as_ptr() as *const std_type_info;
        return (std_type_info::__compare(LvalueRef::bind(this), LvalueRef::bind(other))) < (0);
    }
    pub unsafe fn hash_code(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_type_info;
        let mut hash: usize = 14695981039346656037_u64 as usize;
        {
            let mut c: *const libc::c_char = (*this).name_;
            'loop_: while ((*c) as i32) != (0) {
                'for_body: {
                    hash = (((hash) ^ (((*c) as u8) as usize)) as u64)
                        .wrapping_mul(1099511628211_u64 as u64) as usize;
                }
                c.prefix_inc();
            }
        }
        return hash;
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_type_info;
        let other = other.as_ptr() as *const std_type_info;
        return (std_type_info::__compare(LvalueRef::bind(this), LvalueRef::bind(other))) == (0);
    }
    pub unsafe fn operator_ne(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_type_info;
        let other = other.as_ptr() as *const std_type_info;
        return (std_type_info::__compare(LvalueRef::bind(this), LvalueRef::bind(other))) != (0);
    }
    unsafe fn __compare(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_type_info>>,
    ) -> i32 {
        let this = this.as_ptr() as *const std_type_info;
        let other = other.as_ptr() as *const std_type_info;
        let mut a: *const libc::c_char = (*this).name_;
        let mut b: *const libc::c_char = (*other).name_;
        'loop_: while (((*a) as i32) != (0)) && (((*a) as i32) == ((*b) as i32)) {
            a.prefix_inc();
            b.prefix_inc();
        }
        return (((*a) as u8) as i32) - (((*b) as u8) as i32);
    }
}
pub unsafe fn __cpp2rust_copied_3(
    __return: *mut CxxAllocator<i32>,
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_replaces_allocator_4(
    a: LvalueRef<Const<CxxAllocator<i32>>>,
    b: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<i32>;
    let b = b.as_ptr() as *const CxxAllocator<i32>;
    {
        return false;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copy_allocator_5(
    allocator: LvalueRef<CxxAllocator<i32>>,
    other: LvalueRef<Const<CxxAllocator<i32>>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<i32>;
    let other = other.as_ptr() as *const CxxAllocator<i32>;
    {}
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
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_3(this: *mut Self, mut chars: *const libc::c_char, mut n: usize) {
        (&raw mut (*this).data_).write(chars);
        (&raw mut (*this).size_).write(n);
    }
    pub unsafe fn begin(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        return (*this).data_;
    }
    pub unsafe fn end(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
        return (*this).data_.offset(((*this).size_) as isize);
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
impl Default for std_basic_string_view_char__std_char_traits_char__ {
    fn default() -> Self {
        unsafe {
            std_basic_string_view_char__std_char_traits_char__ {
                data_: std::ptr::null(),
                size_: 0_usize,
            }
        }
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
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_basic_string_view_wchar_t__std_char_traits_wchar_t__;
        return (*this).size_;
    }
    pub unsafe fn data(this: LvalueRef<Const<Self>>) -> *const i32 {
        let this = this.as_ptr() as *const std_basic_string_view_wchar_t__std_char_traits_wchar_t__;
        return (*this).data_;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_string_view_char16_t__std_char_traits_char16_t__ {
    data_: *const u16,
    size_: usize,
}
impl std_basic_string_view_char16_t__std_char_traits_char16_t__ {
    pub unsafe fn constructor_3(this: *mut Self, mut chars: *const u16, mut n: usize) {
        (&raw mut (*this).data_).write(chars);
        (&raw mut (*this).size_).write(n);
    }
    pub unsafe fn constructor_4(this: *mut Self, mut chars: *const u16) {
        (&raw mut (*this).data_).write(chars);
        (&raw mut (*this).size_)
            .write(std_basic_string_view_char16_t__std_char_traits_char16_t__::__length(chars));
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this =
            this.as_ptr() as *const std_basic_string_view_char16_t__std_char_traits_char16_t__;
        return (*this).size_;
    }
    pub unsafe fn operator_index(
        this: LvalueRef<Const<Self>>,
        mut pos: usize,
    ) -> LvalueRef<Const<u16>> {
        let this =
            this.as_ptr() as *const std_basic_string_view_char16_t__std_char_traits_char16_t__;
        return LvalueRef::bind(&(*(*this).data_.offset((pos) as isize)));
    }
    unsafe fn __length(mut chars: *const u16) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_0: u16 = ZeroInitialization::zero_init());
            !({
                temporary!(__tmp_0 = 0_u16);
                char_traits_eq_9(
                    LvalueRef::bind(&(*chars.offset((n) as isize))),
                    LvalueRef::bind(&mut __tmp_0),
                )
            })
        } {
            n.prefix_inc();
        }
        return n;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_basic_string_view_char32_t__std_char_traits_char32_t__ {
    data_: *const u32,
    size_: usize,
}
impl std_basic_string_view_char32_t__std_char_traits_char32_t__ {
    pub unsafe fn constructor_3(this: *mut Self, mut chars: *const u32, mut n: usize) {
        (&raw mut (*this).data_).write(chars);
        (&raw mut (*this).size_).write(n);
    }
    pub unsafe fn constructor_4(this: *mut Self, mut chars: *const u32) {
        (&raw mut (*this).data_).write(chars);
        (&raw mut (*this).size_)
            .write(std_basic_string_view_char32_t__std_char_traits_char32_t__::__length(chars));
    }
    pub unsafe fn begin(this: LvalueRef<Const<Self>>) -> *const u32 {
        let this =
            this.as_ptr() as *const std_basic_string_view_char32_t__std_char_traits_char32_t__;
        return (*this).data_;
    }
    pub unsafe fn end(this: LvalueRef<Const<Self>>) -> *const u32 {
        let this =
            this.as_ptr() as *const std_basic_string_view_char32_t__std_char_traits_char32_t__;
        return (*this).data_.offset(((*this).size_) as isize);
    }
    unsafe fn __length(mut chars: *const u32) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_1: u32 = ZeroInitialization::zero_init());
            !({
                temporary!(__tmp_1 = 0_u32);
                char_traits_eq_11(
                    LvalueRef::bind(&(*chars.offset((n) as isize))),
                    LvalueRef::bind(&mut __tmp_1),
                )
            })
        } {
            n.prefix_inc();
        }
        return n;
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
impl std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    pub unsafe fn constructor_12_2(
        this: *mut Self,
        mut first: *const u32,
        mut last: *const u32,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(
            this,
            LvalueRef::bind(allocator),
        );
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_61_const_char32_t_ptr_void ( LvalueRef::bind(this ) , first , last , ) ;
    }
}
impl std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    pub unsafe fn constructor_12_3(
        this: *mut Self,
        mut first: *const i32,
        mut last: *const i32,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(
            this,
            LvalueRef::bind(allocator),
        );
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_61_const_wchar_t_ptr_void ( LvalueRef::bind(this ) , first , last , ) ;
    }
}
impl std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    pub unsafe fn constructor_14_4(
        this: *mut Self,
        chars: LvalueRef<Const<std_basic_string_view_wchar_t__std_char_traits_wchar_t__>>,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let chars =
            chars.as_ptr() as *const std_basic_string_view_wchar_t__std_char_traits_wchar_t__;
        let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(
            this,
            LvalueRef::bind(allocator),
        );
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_63_class_std_basic_string_view_wchar_t_ ( LvalueRef::bind(this ) , LvalueRef ::bind ( chars ) , ) ;
    }
}
pub static mut npos_12: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 as usize });
pub unsafe fn operator_eq_13(
    a: LvalueRef<
        Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
    b: LvalueRef<
        Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
) -> bool {
    let a = a.as_ptr()
        as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
    let b = b.as_ptr()
        as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
    return (   ( ( * a ) . size_ ) == ( ( * b ) . size_ )   ) && (   ( std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::compare_147 ( LvalueRef::bind(&raw const ( * a ) ) , LvalueRef ::bind ( b ) , ) ) == ( 0 )   ) ;
}
pub unsafe fn operator_le_14(
    a: LvalueRef<
        Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
    b: LvalueRef<
        Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
) -> bool {
    let a = a.as_ptr()
        as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
    let b = b.as_ptr()
        as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
    return   ( std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::compare_147 ( LvalueRef::bind(&raw const ( * a ) ) , LvalueRef ::bind ( b ) , ) ) <= ( 0 )   ;
}
pub type anon_15 = usize;
pub const anon_15___local: anon_15 = 3;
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
    pub unsafe fn constructor_3(
        this: *mut Self,
        other: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
    ) {
        let other = other.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        {
            temporary!(__tmp_2: CxxAllocator<i32> = ZeroInitialization::zero_init());
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(this, LvalueRef::bind(temporary!(__tmp_2, __cpp2rust_copied_3 ( &raw mut __tmp_2 , LvalueRef ::bind ( & ( * other ) . allocator_ ) , ) ) ))
        };
        {
            let __object = this;
            let _chars: *const i32  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind(&raw const ( * other ) ) , ) ;
            let _n: usize = (*other).size_;
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56(
                LvalueRef::bind(__object),
                _chars,
                _n,
            )
        };
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        other: RvalueRef<
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        >,
    ) {
        let other = other.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        (&raw mut (*this).data_).write((*other).data_);
        (&raw mut (*this).size_).write((*other).size_);
        (&raw mut (*this).capacity_).write((*other).capacity_);
        (&raw mut (*this).empty_).write(0_i32);
        (&raw mut (*this).allocator_).write(Default::default());
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__release(
            LvalueRef::bind(&raw mut (*other)),
        );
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
    pub unsafe fn begin_25(this: LvalueRef<Const<Self>>) -> *const i32 {
        let this = this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind(this ) , ) ;
    }
    pub unsafe fn end_26(this: LvalueRef<Self>) -> *mut i32 {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__data ( LvalueRef::bind(this ) , ) . offset ( ( ( * this ) . size_ ) as isize ) ;
    }
    pub unsafe fn end_27(this: LvalueRef<Const<Self>>) -> *const i32 {
        let this = this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind(this ) , ) . offset ( ( ( * this ) . size_ ) as isize ) ;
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
        return if ((*this).capacity_) > (anon_15___local as usize) {
            (*this).capacity_
        } else {
            anon_15___local as usize
        };
    }
    pub unsafe fn operator_index_49(
        this: LvalueRef<Const<Self>>,
        mut pos: usize,
    ) -> LvalueRef<Const<i32>> {
        let this = this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return LvalueRef ::bind ( & ( * std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind(this ) , ) . offset ( ( pos ) as isize ) ) ) ;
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
    pub unsafe fn assign_72(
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
        return LvalueRef::bind(if ((this).cast_const()) == (other) {
            &mut (*this)
                as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__
        } else {
            (  { let __object = this ; let _chars: *const i32  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind(&raw const ( * other ) ) , ) ; let _n: usize  = ( * other ) . size_ ; std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::assign_74 ( LvalueRef::bind(__object) , _chars , _n , ) }   ).as_ptr() as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__
        });
    }
    pub unsafe fn assign_74(
        this: LvalueRef<Self>,
        mut chars: *const i32,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return LvalueRef ::bind (  (  { let _n: usize  = ( * this ) . size_ ; std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::replace_96 ( LvalueRef::bind(this ) , 0_usize , _n , chars , n , ) }   ).as_ptr() as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__   ) ;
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
    pub unsafe fn compare_147(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
    ) -> i32 {
        let this = this.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        let other = other.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        return {
            let _a: *const i32  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind(this ) , ) ;
            let _a_n: usize = (*this).size_;
            let _b: *const i32  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind(&raw const ( * other ) ) , ) ;
            let _b_n: usize = (*other).size_;
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__compare(
                _a, _a_n, _b, _b_n,
            )
        };
    }
    unsafe fn __length(mut chars: *const i32) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_3: i32 = ZeroInitialization::zero_init());
            !({
                temporary!(__tmp_3 = 0_i32);
                char_traits_eq_16(
                    LvalueRef::bind(&(*chars.offset((n) as isize))),
                    LvalueRef::bind(&mut __tmp_3),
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
                        char_traits_lt_17(LvalueRef::bind(_a), LvalueRef::bind(_b))
                    } {
                        return -1_i32;
                    }
                    if {
                        let _a: *const i32 = &(*b.offset((i) as isize));
                        let _b: *const i32 = &(*a.offset((i) as isize));
                        char_traits_lt_17(LvalueRef::bind(_a), LvalueRef::bind(_b))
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
    unsafe fn __release(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        (*this).data_ = std::ptr::null_mut();
        (*this).size_ = 0_usize;
        (*this).capacity_ = 0_usize;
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
        ))) && ((n) > (anon_15___local as usize))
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
    pub unsafe fn append_61_const_char32_t_ptr_void(
        this: LvalueRef<Self>,
        mut first: *const u32,
        mut last: *const u32,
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
    pub unsafe fn append_61_const_wchar_t_ptr_void(
        this: LvalueRef<Self>,
        mut first: *const i32,
        mut last: *const i32,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        object!(chars, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1());
        'loop_: while (first) != (last) {
            'for_body: {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back ( LvalueRef::bind(&raw mut chars ) ,   * first   , ) ;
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
    pub unsafe fn append_63_class_std_basic_string_view_wchar_t_(
        this: LvalueRef<Self>,
        chars: LvalueRef<Const<std_basic_string_view_wchar_t__std_char_traits_wchar_t__>>,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        let chars =
            chars.as_ptr() as *const std_basic_string_view_wchar_t__std_char_traits_wchar_t__;
        let mut view: std_basic_string_view_wchar_t__std_char_traits_wchar_t__ = *chars;
        return LvalueRef ::bind (  (  { let __object = this ; let _chars: *const i32  = std_basic_string_view_wchar_t__std_char_traits_wchar_t__::data ( LvalueRef::bind(&raw const view ) , ) ; let _n: usize  = std_basic_string_view_wchar_t__std_char_traits_wchar_t__::size ( LvalueRef::bind(&raw const view ) , ) ; std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56 ( LvalueRef::bind(__object) , _chars , _n , ) }   ).as_ptr() as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__   ) ;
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
impl CopyAssignable
    for std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__
{
    unsafe fn copy_assign(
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
        if ((this).cast_const()) != (other) {
            if {
                let _a: *const CxxAllocator<i32> = &(*this).allocator_;
                let _b: *const CxxAllocator<i32> = &(*other).allocator_;
                __cpp2rust_replaces_allocator_4(LvalueRef::bind(_a), LvalueRef::bind(_b))
            } {
                {
                    let _allocated: *mut i32 = (*this).data_;
                    let _n: usize = (*this).capacity_;
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__deallocate ( LvalueRef::bind(this ) , _allocated , _n , )
                };
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__release ( LvalueRef::bind(this ) , ) ;
            }
            ({
                let _allocator: *mut CxxAllocator<i32> = &mut (*this).allocator_;
                let _other: *const CxxAllocator<i32> = &(*other).allocator_;
                __cpp2rust_copy_allocator_5(LvalueRef::bind(_allocator), LvalueRef::bind(_other))
            });
        }
        return LvalueRef::bind(
            (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::assign_72(
                LvalueRef::bind(this),
                LvalueRef::bind(other),
            ))
            .as_ptr()
                as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        );
    }
}
pub static mut npos_18: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 as usize });
pub type anon_19 = usize;
pub const anon_19___local: anon_19 = 7;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ {
    data_: *mut u16,
    size_: usize,
    capacity_: usize,
    empty_: u16,
    allocator_: CxxAllocator<u16>,
}
impl std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).data_).write(std::ptr::null_mut());
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).empty_).write(0_u16);
        (&raw mut (*this).allocator_).write(CxxAllocator::zero_init());
    }
    pub unsafe fn constructor_2(this: *mut Self, allocator: LvalueRef<Const<CxxAllocator<u16>>>) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<u16>;
        (&raw mut (*this).data_).write(std::ptr::null_mut());
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).empty_).write(0_u16);
        (&raw mut (*this).allocator_).write(Default::default());
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        other: RvalueRef<
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
        >,
    ) {
        let other = other.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__;
        (&raw mut (*this).data_).write((*other).data_);
        (&raw mut (*this).size_).write((*other).size_);
        (&raw mut (*this).capacity_).write((*other).capacity_);
        (&raw mut (*this).empty_).write(0_u16);
        (&raw mut (*this).allocator_).write(Default::default());
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__release(
            LvalueRef::bind(&raw mut (*other)),
        );
    }
    pub unsafe fn constructor_9(
        this: *mut Self,
        mut chars: *const u16,
        mut n: usize,
        allocator: LvalueRef<Const<CxxAllocator<u16>>>,
    ) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<u16>;
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_2(this, LvalueRef::bind(allocator )) ;
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::append_56(
            LvalueRef::bind(this),
            chars,
            n,
        );
    }
    pub unsafe fn to_std_basic_string_view_char16_t__std_char_traits_char16_t__(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char16_t__std_char_traits_char16_t__ {
        let this =  this.as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__  ;
        return {
            let mut __v: std_basic_string_view_char16_t__std_char_traits_char16_t__ =
                ZeroInitialization::zero_init();
            std_basic_string_view_char16_t__std_char_traits_char16_t__::constructor_3(&raw mut __v, std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::data_113 ( LvalueRef::bind(this ) , ) , ( * this ) . size_ ) ;
            __v
        };
    }
    pub unsafe fn max_size(this: LvalueRef<Const<Self>>) -> usize {
        let this =  this.as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__  ;
        return (((18446744073709551615 as usize).wrapping_div(2_usize) as u64)
            .wrapping_div(::std::mem::size_of::<u16>() as u64) as u64)
            .wrapping_sub(1_u64) as usize;
    }
    pub unsafe fn capacity(this: LvalueRef<Const<Self>>) -> usize {
        let this =  this.as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__  ;
        return if ((*this).capacity_) > (anon_19___local as usize) {
            (*this).capacity_
        } else {
            anon_19___local as usize
        };
    }
    pub unsafe fn append_56(
        this: LvalueRef<Self>,
        mut chars: *const u16,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__;
        if (n) > (((*this).capacity_).wrapping_sub((*this).size_)) {
            let mut old_capacity: usize = (*this).capacity_;
            let mut old: *mut u16 = {
                let _n: usize = ((*this).size_).wrapping_add(n);
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__grow ( LvalueRef::bind(this ) , _n , )
            };
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__copy(
                (*this).data_.offset(((*this).size_) as isize),
                chars,
                n,
            );
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__deallocate ( LvalueRef::bind(this ) , old , old_capacity , ) ;
        } else {
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__copy(
                (*this).data_.offset(((*this).size_) as isize),
                chars,
                n,
            );
        }
        if (n) != (0_usize) {
            {
                let _n: usize = ((*this).size_).wrapping_add(n);
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__set_size ( LvalueRef::bind(this ) , _n , )
            };
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn append_60(
        this: LvalueRef<Self>,
        mut n: usize,
        mut c: u16,
    ) -> LvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__;
        if (n) > (((*this).capacity_).wrapping_sub((*this).size_)) {
            {
                let __object = this;
                let _n: usize = {
                    let _n: usize = ((*this).size_).wrapping_add(n);
                    std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__next_capacity ( LvalueRef::bind(( this ) .cast_const() ) , _n , )
                };
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__reallocate ( LvalueRef::bind(__object) , _n , )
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
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__set_size ( LvalueRef::bind(this ) , _n , )
            };
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn push_back(this: LvalueRef<Self>, mut c: u16) {
        let this = this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__;
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::append_60(
            LvalueRef::bind(this),
            1_usize,
            c,
        );
    }
    pub unsafe fn data_113(this: LvalueRef<Const<Self>>) -> *const u16 {
        let this =  this.as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__  ;
        return if !((*this).data_).is_null() {
            ((*this).data_).cast_const()
        } else {
            &(*this).empty_ as *const u16
        };
    }
    unsafe fn __copy(mut to: *mut u16, mut from: *const u16, mut n: usize) {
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
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__;
        (*this).size_ = n;
        if !((*this).data_).is_null() {
            (*(*this).data_.offset((n) as isize)) = 0_u16;
        }
    }
    unsafe fn __release(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__;
        (*this).data_ = std::ptr::null_mut();
        (*this).size_ = 0_usize;
        (*this).capacity_ = 0_usize;
    }
    unsafe fn __allocate(this: LvalueRef<Self>, mut n: usize) -> *mut u16 {
        let this = this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__;
        {
            return Box::leak(
                (0..(n).wrapping_add(1_usize))
                    .map(|_| 0_u16)
                    .collect::<Box<[u16]>>(),
            )
            .as_mut_ptr();
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __deallocate(this: LvalueRef<Self>, mut allocated: *mut u16, mut n: usize) {
        let this = this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__;
        {
            {
                let __p = allocated;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                            / ::std::mem::size_of::<u16>(),
                    )))
                }
            };
        }
    }
    unsafe fn __next_capacity(this: LvalueRef<Const<Self>>, mut n: usize) -> usize {
        let this =  this.as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__  ;
        if   ( n ) > ( std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::max_size ( LvalueRef::bind(this ) , ) )   { std::process::abort() ;
}
        return if (   ( n ) < ( ( 2_usize ) . wrapping_mul ( std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::capacity ( LvalueRef::bind(this ) , ) ) )   ) && (   ( n ) > (   anon_19___local as usize   )   ) { ( 2_usize ) . wrapping_mul ( std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::capacity ( LvalueRef::bind(this ) , ) ) } else { n } ;
    }
    unsafe fn __grow(this: LvalueRef<Self>, mut n: usize) -> *mut u16 {
        let this = this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__;
        let mut capacity : usize = std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__next_capacity ( LvalueRef::bind(( this ) .cast_const() ) , n , ) ;
        let mut grown : *mut u16 = std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__allocate ( LvalueRef::bind(this ) , capacity , ) ;
        {
            let _from: *const u16 = ((*this).data_).cast_const();
            let _n: usize = (*this).size_;
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__copy(
                grown, _from, _n,
            )
        };
        (*this).capacity_ = capacity;
        let mut old: *mut u16 = (*this).data_;
        (*this).data_ = grown;
        return old;
    }
    unsafe fn __reallocate(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__;
        let mut moved : *mut u16 = std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__allocate ( LvalueRef::bind(this ) , n , ) ;
        {
            let _from: *const u16 = ((*this).data_).cast_const();
            let _n: usize = (*this).size_;
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__copy(
                moved, _from, _n,
            )
        };
        {
            let _allocated: *mut u16 = (*this).data_;
            let _n: usize = (*this).capacity_;
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__deallocate ( LvalueRef::bind(this ) , _allocated , _n , )
        };
        (*this).data_ = moved;
        (*this).capacity_ = n;
    }
}
impl Destructible
    for std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__
{
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__;
        {
            let _allocated: *mut u16 = (*this).data_;
            let _n: usize = (*this).capacity_;
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__deallocate ( LvalueRef::bind(this ) , _allocated , _n , )
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
    }
}
impl std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ {
    pub unsafe fn constructor_12_1(
        this: *mut Self,
        mut first: *const i32,
        mut last: *const i32,
        allocator: LvalueRef<Const<CxxAllocator<u32>>>,
    ) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<u32>;
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_2(this, LvalueRef::bind(allocator )) ;
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_61_const_wchar_t_ptr_void ( LvalueRef::bind(this ) , first , last , ) ;
    }
}
pub static mut npos_20: std::cell::LazyCell<usize> =
    std::cell::LazyCell::new(|| unsafe { -1_i32 as usize });
pub type anon_21 = usize;
pub const anon_21___local: anon_21 = 3;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ {
    data_: *mut u32,
    size_: usize,
    capacity_: usize,
    empty_: u32,
    allocator_: CxxAllocator<u32>,
}
impl std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).data_).write(std::ptr::null_mut());
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).empty_).write(0_u32);
        (&raw mut (*this).allocator_).write(CxxAllocator::zero_init());
    }
    pub unsafe fn constructor_2(this: *mut Self, allocator: LvalueRef<Const<CxxAllocator<u32>>>) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<u32>;
        (&raw mut (*this).data_).write(std::ptr::null_mut());
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).empty_).write(0_u32);
        (&raw mut (*this).allocator_).write(Default::default());
    }
    pub unsafe fn constructor_9(
        this: *mut Self,
        mut chars: *const u32,
        mut n: usize,
        allocator: LvalueRef<Const<CxxAllocator<u32>>>,
    ) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<u32>;
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_2(this, LvalueRef::bind(allocator )) ;
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_56(
            LvalueRef::bind(this),
            chars,
            n,
        );
    }
    pub unsafe fn to_std_basic_string_view_char32_t__std_char_traits_char32_t__(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char32_t__std_char_traits_char32_t__ {
        let this =  this.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__  ;
        return {
            let mut __v: std_basic_string_view_char32_t__std_char_traits_char32_t__ =
                ZeroInitialization::zero_init();
            std_basic_string_view_char32_t__std_char_traits_char32_t__::constructor_3(&raw mut __v, std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::data_113 ( LvalueRef::bind(this ) , ) , ( * this ) . size_ ) ;
            __v
        };
    }
    pub unsafe fn max_size(this: LvalueRef<Const<Self>>) -> usize {
        let this =  this.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__  ;
        return (((18446744073709551615 as usize).wrapping_div(2_usize) as u64)
            .wrapping_div(::std::mem::size_of::<u32>() as u64) as u64)
            .wrapping_sub(1_u64) as usize;
    }
    pub unsafe fn capacity(this: LvalueRef<Const<Self>>) -> usize {
        let this =  this.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__  ;
        return if ((*this).capacity_) > (anon_21___local as usize) {
            (*this).capacity_
        } else {
            anon_21___local as usize
        };
    }
    pub unsafe fn append_56(
        this: LvalueRef<Self>,
        mut chars: *const u32,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__;
        if (n) > (((*this).capacity_).wrapping_sub((*this).size_)) {
            let mut old_capacity: usize = (*this).capacity_;
            let mut old: *mut u32 = {
                let _n: usize = ((*this).size_).wrapping_add(n);
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__grow ( LvalueRef::bind(this ) , _n , )
            };
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__copy(
                (*this).data_.offset(((*this).size_) as isize),
                chars,
                n,
            );
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__deallocate ( LvalueRef::bind(this ) , old , old_capacity , ) ;
        } else {
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__copy(
                (*this).data_.offset(((*this).size_) as isize),
                chars,
                n,
            );
        }
        if (n) != (0_usize) {
            {
                let _n: usize = ((*this).size_).wrapping_add(n);
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__set_size ( LvalueRef::bind(this ) , _n , )
            };
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn append_58(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>,
        >,
    ) -> LvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__;
        let other =  other.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__  ;
        return LvalueRef ::bind (  (  { let __object = this ; let _chars: *const u32  = std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::data_113 ( LvalueRef::bind(&raw const ( * other ) ) , ) ; let _n: usize  = ( * other ) . size_ ; std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_56 ( LvalueRef::bind(__object) , _chars , _n , ) }   ).as_ptr() as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__   ) ;
    }
    pub unsafe fn append_60(
        this: LvalueRef<Self>,
        mut n: usize,
        mut c: u32,
    ) -> LvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__;
        if (n) > (((*this).capacity_).wrapping_sub((*this).size_)) {
            {
                let __object = this;
                let _n: usize = {
                    let _n: usize = ((*this).size_).wrapping_add(n);
                    std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__next_capacity ( LvalueRef::bind(( this ) .cast_const() ) , _n , )
                };
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__reallocate ( LvalueRef::bind(__object) , _n , )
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
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__set_size ( LvalueRef::bind(this ) , _n , )
            };
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn push_back(this: LvalueRef<Self>, mut c: u32) {
        let this = this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__;
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_60(
            LvalueRef::bind(this),
            1_usize,
            c,
        );
    }
    pub unsafe fn data_113(this: LvalueRef<Const<Self>>) -> *const u32 {
        let this =  this.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__  ;
        return if !((*this).data_).is_null() {
            ((*this).data_).cast_const()
        } else {
            &(*this).empty_ as *const u32
        };
    }
    unsafe fn __copy(mut to: *mut u32, mut from: *const u32, mut n: usize) {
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
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__;
        (*this).size_ = n;
        if !((*this).data_).is_null() {
            (*(*this).data_.offset((n) as isize)) = 0_u32;
        }
    }
    unsafe fn __allocate(this: LvalueRef<Self>, mut n: usize) -> *mut u32 {
        let this = this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__;
        {
            return Box::leak(
                (0..(n).wrapping_add(1_usize))
                    .map(|_| 0_u32)
                    .collect::<Box<[u32]>>(),
            )
            .as_mut_ptr();
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __deallocate(this: LvalueRef<Self>, mut allocated: *mut u32, mut n: usize) {
        let this = this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__;
        {
            {
                let __p = allocated;
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                        __p,
                        libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                            / ::std::mem::size_of::<u32>(),
                    )))
                }
            };
        }
    }
    unsafe fn __next_capacity(this: LvalueRef<Const<Self>>, mut n: usize) -> usize {
        let this =  this.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__  ;
        if   ( n ) > ( std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::max_size ( LvalueRef::bind(this ) , ) )   { std::process::abort() ;
}
        return if (   ( n ) < ( ( 2_usize ) . wrapping_mul ( std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::capacity ( LvalueRef::bind(this ) , ) ) )   ) && (   ( n ) > (   anon_21___local as usize   )   ) { ( 2_usize ) . wrapping_mul ( std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::capacity ( LvalueRef::bind(this ) , ) ) } else { n } ;
    }
    unsafe fn __grow(this: LvalueRef<Self>, mut n: usize) -> *mut u32 {
        let this = this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__;
        let mut capacity : usize = std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__next_capacity ( LvalueRef::bind(( this ) .cast_const() ) , n , ) ;
        let mut grown : *mut u32 = std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__allocate ( LvalueRef::bind(this ) , capacity , ) ;
        {
            let _from: *const u32 = ((*this).data_).cast_const();
            let _n: usize = (*this).size_;
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__copy(
                grown, _from, _n,
            )
        };
        (*this).capacity_ = capacity;
        let mut old: *mut u32 = (*this).data_;
        (*this).data_ = grown;
        return old;
    }
    unsafe fn __reallocate(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__;
        let mut moved : *mut u32 = std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__allocate ( LvalueRef::bind(this ) , n , ) ;
        {
            let _from: *const u32 = ((*this).data_).cast_const();
            let _n: usize = (*this).size_;
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__copy(
                moved, _from, _n,
            )
        };
        {
            let _allocated: *mut u32 = (*this).data_;
            let _n: usize = (*this).capacity_;
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__deallocate ( LvalueRef::bind(this ) , _allocated , _n , )
        };
        (*this).data_ = moved;
        (*this).capacity_ = n;
    }
    pub unsafe fn append_61_const_wchar_t_ptr_void(
        this: LvalueRef<Self>,
        mut first: *const i32,
        mut last: *const i32,
    ) -> LvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>
    {
        let this = this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__;
        object!(chars, std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_1());
        'loop_: while (first) != (last) {
            'for_body: {
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::push_back ( LvalueRef::bind(&raw mut chars ) ,   ( * first ) as u32   , ) ;
            }
            first.prefix_inc();
        }
        return LvalueRef ::bind (  (std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_58 ( LvalueRef::bind(this ) , LvalueRef ::bind ( & chars ) , ) ).as_ptr() as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__   ) ;
    }
}
impl Destructible
    for std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__
{
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__;
        {
            let _allocated: *mut u32 = (*this).data_;
            let _n: usize = (*this).capacity_;
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__deallocate ( LvalueRef::bind(this ) , _allocated , _n , )
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
    }
}
pub type std_errc = i32;
pub const std_errc_address_family_not_supported: std_errc = 97;
pub const std_errc_address_in_use: std_errc = 98;
pub const std_errc_address_not_available: std_errc = 99;
pub const std_errc_already_connected: std_errc = 106;
pub const std_errc_argument_list_too_long: std_errc = 7;
pub const std_errc_argument_out_of_domain: std_errc = 33;
pub const std_errc_bad_address: std_errc = 14;
pub const std_errc_bad_file_descriptor: std_errc = 9;
pub const std_errc_bad_message: std_errc = 74;
pub const std_errc_broken_pipe: std_errc = 32;
pub const std_errc_connection_aborted: std_errc = 103;
pub const std_errc_connection_already_in_progress: std_errc = 114;
pub const std_errc_connection_refused: std_errc = 111;
pub const std_errc_connection_reset: std_errc = 104;
pub const std_errc_cross_device_link: std_errc = 18;
pub const std_errc_destination_address_required: std_errc = 89;
pub const std_errc_device_or_resource_busy: std_errc = 16;
pub const std_errc_directory_not_empty: std_errc = 39;
pub const std_errc_executable_format_error: std_errc = 8;
pub const std_errc_file_exists: std_errc = 17;
pub const std_errc_file_too_large: std_errc = 27;
pub const std_errc_filename_too_long: std_errc = 36;
pub const std_errc_function_not_supported: std_errc = 38;
pub const std_errc_host_unreachable: std_errc = 113;
pub const std_errc_identifier_removed: std_errc = 43;
pub const std_errc_illegal_byte_sequence: std_errc = 84;
pub const std_errc_inappropriate_io_control_operation: std_errc = 25;
pub const std_errc_interrupted: std_errc = 4;
pub const std_errc_invalid_argument: std_errc = 22;
pub const std_errc_invalid_seek: std_errc = 29;
pub const std_errc_io_error: std_errc = 5;
pub const std_errc_is_a_directory: std_errc = 21;
pub const std_errc_message_size: std_errc = 90;
pub const std_errc_network_down: std_errc = 100;
pub const std_errc_network_reset: std_errc = 102;
pub const std_errc_network_unreachable: std_errc = 101;
pub const std_errc_no_buffer_space: std_errc = 105;
pub const std_errc_no_child_process: std_errc = 10;
pub const std_errc_no_link: std_errc = 67;
pub const std_errc_no_lock_available: std_errc = 37;
pub const std_errc_no_message_available: std_errc = 61;
pub const std_errc_no_message: std_errc = 42;
pub const std_errc_no_protocol_option: std_errc = 92;
pub const std_errc_no_space_on_device: std_errc = 28;
pub const std_errc_no_stream_resources: std_errc = 63;
pub const std_errc_no_such_device_or_address: std_errc = 6;
pub const std_errc_no_such_device: std_errc = 19;
pub const std_errc_no_such_file_or_directory: std_errc = 2;
pub const std_errc_no_such_process: std_errc = 3;
pub const std_errc_not_a_directory: std_errc = 20;
pub const std_errc_not_a_socket: std_errc = 88;
pub const std_errc_not_a_stream: std_errc = 60;
pub const std_errc_not_connected: std_errc = 107;
pub const std_errc_not_enough_memory: std_errc = 12;
pub const std_errc_not_supported: std_errc = 95;
pub const std_errc_operation_canceled: std_errc = 125;
pub const std_errc_operation_in_progress: std_errc = 115;
pub const std_errc_operation_not_permitted: std_errc = 1;
pub const std_errc_operation_not_supported: std_errc = 95;
pub const std_errc_operation_would_block: std_errc = 11;
pub const std_errc_owner_dead: std_errc = 130;
pub const std_errc_permission_denied: std_errc = 13;
pub const std_errc_protocol_error: std_errc = 71;
pub const std_errc_protocol_not_supported: std_errc = 93;
pub const std_errc_read_only_file_system: std_errc = 30;
pub const std_errc_resource_deadlock_would_occur: std_errc = 35;
pub const std_errc_resource_unavailable_try_again: std_errc = 11;
pub const std_errc_result_out_of_range: std_errc = 34;
pub const std_errc_state_not_recoverable: std_errc = 131;
pub const std_errc_stream_timeout: std_errc = 62;
pub const std_errc_text_file_busy: std_errc = 26;
pub const std_errc_timed_out: std_errc = 110;
pub const std_errc_too_many_files_open_in_system: std_errc = 23;
pub const std_errc_too_many_files_open: std_errc = 24;
pub const std_errc_too_many_links: std_errc = 31;
pub const std_errc_too_many_symbolic_link_levels: std_errc = 40;
pub const std_errc_value_too_large: std_errc = 75;
pub const std_errc_wrong_protocol_type: std_errc = 91;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_runtime_error {
    pub __base: std_exception,
    __what: Vec<libc::c_char>,
}
impl std_runtime_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_runtime_error>(c"St13runtime_error"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std_runtime_error, __base) as *mut std_runtime_error;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_runtime_error>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std_runtime_error, __base) as *mut std_runtime_error;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std_runtime_error, __base) as *mut std_runtime_error;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_runtime_error::what(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_exception,
                std_runtime_error,
                __base
            ) as *const std_runtime_error))
        },
    };
    pub unsafe fn what_virtual(this: LvalueRef<Const<std_runtime_error>>) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std_runtime_error,
            __base
        ) as *const std_exception))
    }
}
impl std_runtime_error {
    unsafe fn delete_virtual(__p: *mut std_runtime_error) {
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_runtime_error {
    unsafe fn destroy_virtual(this: LvalueRef<std_runtime_error>) {
        let __p = this.as_ptr() as *mut std_runtime_error;
        let __p = base_ptr!(__p, __base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_runtime_error {
    pub unsafe fn constructor_1(this: *mut Self, what: LvalueRef<Const<Vec<libc::c_char>>>) {
        let what = what.as_ptr() as *const Vec<libc::c_char>;
        std_exception::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        (&raw mut (*this).__what).write((*what).clone());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut what: *const libc::c_char) {
        std_exception::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        (&raw mut (*this).__what).write(
            std::slice::from_raw_parts(
                what,
                (0..).take_while(|&i| *(what).add(i) != 0).count() + 1,
            )
            .to_vec(),
        );
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std_runtime_error>>) {
        let _a0 = _a0.as_ptr() as *const std_runtime_error;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        (&raw mut (*this).__what).write(((*_a0).__what).clone());
    }
    pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std_runtime_error>) {
        let _a0 = _a0.as_ptr() as *mut std_runtime_error;
        std_exception::constructor_2(&raw mut (*this).__base, LvalueRef::bind(&mut (*_a0).__base));
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        (&raw mut (*this).__what).write(std::mem::replace(&mut (*_a0).__what, vec![0]));
    }
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_runtime_error;
        return ((*this).__what).as_ptr();
    }
}
impl Destructible for std_runtime_error {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_runtime_error;
        (&raw mut (*this).__base.__vptr).write(VPtr::new(&std_runtime_error::__VTABLE_0));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__what));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).__base));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
#[virtual_delete]
pub struct std_error_category {
    pub __vptr: VPtr<std_error_category_VTable>,
}
pub struct std_error_category_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std_error_category, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std_error_category),
    pub __destroy: unsafe fn(*mut std_error_category),
    pub name: unsafe fn(LvalueRef<Const<std_error_category>>) -> *const libc::c_char,
    pub message: unsafe fn(LvalueRef<Const<std_error_category>>, *mut Vec<libc::c_char>, i32),
    pub default_error_condition:
        unsafe fn(LvalueRef<Const<std_error_category>>, i32) -> std_error_condition,
    pub equivalent_8: unsafe fn(
        LvalueRef<Const<std_error_category>>,
        i32,
        LvalueRef<Const<std_error_condition>>,
    ) -> bool,
    pub equivalent_9: unsafe fn(
        LvalueRef<Const<std_error_category>>,
        LvalueRef<Const<std_error_code>>,
        i32,
    ) -> bool,
}
impl std_error_category {
    const __VTABLE_0: std_error_category_VTable = std_error_category_VTable {
        __type: TypeInfo::of::<std_error_category>(c"St14error_category"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        name: |__this| pure_virtual_call(),
        message: |__this, __a0, __a1| pure_virtual_call(),
        default_error_condition: |__this, __a0| unsafe {
            std_error_category::default_error_condition(
                LvalueRef::bind(__this.as_ptr() as *const std_error_category),
                __a0,
            )
        },
        equivalent_8: |__this, __a0, __a1| unsafe {
            std_error_category::equivalent_8(
                LvalueRef::bind(__this.as_ptr() as *const std_error_category),
                __a0,
                __a1,
            )
        },
        equivalent_9: |__this, __a0, __a1| unsafe {
            std_error_category::equivalent_9(
                LvalueRef::bind(__this.as_ptr() as *const std_error_category),
                __a0,
                __a1,
            )
        },
    };
    pub unsafe fn name_virtual(this: LvalueRef<Const<std_error_category>>) -> *const libc::c_char {
        let __f = (*(this.as_ptr() as *const std_error_category))
            .__vptr
            .get()
            .name;
        __f(this)
    }
    pub unsafe fn message_virtual(
        this: LvalueRef<Const<std_error_category>>,
        __a0: *mut Vec<libc::c_char>,
        __a1: i32,
    ) {
        let __f = (*(this.as_ptr() as *const std_error_category))
            .__vptr
            .get()
            .message;
        __f(this, __a0, __a1)
    }
    pub unsafe fn default_error_condition_virtual(
        this: LvalueRef<Const<std_error_category>>,
        __a0: i32,
    ) -> std_error_condition {
        let __f = (*(this.as_ptr() as *const std_error_category))
            .__vptr
            .get()
            .default_error_condition;
        __f(this, __a0)
    }
    pub unsafe fn equivalent_8_virtual(
        this: LvalueRef<Const<std_error_category>>,
        __a0: i32,
        __a1: LvalueRef<Const<std_error_condition>>,
    ) -> bool {
        let __f = (*(this.as_ptr() as *const std_error_category))
            .__vptr
            .get()
            .equivalent_8;
        __f(this, __a0, __a1)
    }
    pub unsafe fn equivalent_9_virtual(
        this: LvalueRef<Const<std_error_category>>,
        __a0: LvalueRef<Const<std_error_code>>,
        __a1: i32,
    ) -> bool {
        let __f = (*(this.as_ptr() as *const std_error_category))
            .__vptr
            .get()
            .equivalent_9;
        __f(this, __a0, __a1)
    }
}
impl std_error_category {
    unsafe fn delete_virtual(__p: *mut std_error_category) {
        let __p = __p as *mut std_error_category;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_error_category {
    unsafe fn destroy_virtual(this: LvalueRef<std_error_category>) {
        let __p = this.as_ptr() as *mut std_error_category;
        let __p = __p as *mut std_error_category;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_error_category {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std_error_category::__VTABLE_0));
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_error_category>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_error_category;
        let other = other.as_ptr() as *const std_error_category;
        return (this) == (other);
    }
    pub unsafe fn operator_ne(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_error_category>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_error_category;
        let other = other.as_ptr() as *const std_error_category;
        return (this) != (other);
    }
    pub unsafe fn operator_lt(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_error_category>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_error_category;
        let other = other.as_ptr() as *const std_error_category;
        return (this) < (other);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_error_condition {
    value_: i32,
    category_: *const std_error_category,
}
impl std_error_condition {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
    ) {
        let category = category.as_ptr() as *const std_error_category;
        (&raw mut (*this).value_).write(value);
        (&raw mut (*this).category_).write(category);
    }
    pub unsafe fn assign(
        this: LvalueRef<Self>,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
    ) {
        let this = this.as_ptr() as *mut std_error_condition;
        let category = category.as_ptr() as *const std_error_category;
        (*this).value_ = value;
        (*this).category_ = category;
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_error_condition;
        std_error_condition::assign(
            LvalueRef::bind(this),
            0,
            LvalueRef::bind((generic_category_23()).as_ptr() as *const std_error_category),
        );
    }
    pub unsafe fn value(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const std_error_condition;
        return (*this).value_;
    }
    pub unsafe fn category(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_error_category>> {
        let this = this.as_ptr() as *const std_error_condition;
        return LvalueRef::bind(&(*(*this).category_));
    }
    pub unsafe fn message(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *const std_error_condition;
        {
            let _arg0: i32 = (*this).value_;
            std_error_category::message_virtual(
                LvalueRef::bind(&raw const (*(*this).category_)),
                __return,
                _arg0,
            )
        };
        return;
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_error_condition;
        return ((*this).value_) != (0);
    }
}
impl Default for std_error_condition {
    fn default() -> Self {
        unsafe {
            std_error_condition {
                value_: 0,
                category_: ((generic_category_23()).as_ptr() as *const std_error_category),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_error_code {
    value_: i32,
    category_: *const std_error_category,
}
impl std_error_code {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
    ) {
        let category = category.as_ptr() as *const std_error_category;
        (&raw mut (*this).value_).write(value);
        (&raw mut (*this).category_).write(category);
    }
    pub unsafe fn assign(
        this: LvalueRef<Self>,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
    ) {
        let this = this.as_ptr() as *mut std_error_code;
        let category = category.as_ptr() as *const std_error_category;
        (*this).value_ = value;
        (*this).category_ = category;
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_error_code;
        std_error_code::assign(
            LvalueRef::bind(this),
            0,
            LvalueRef::bind((system_category_24()).as_ptr() as *const std_error_category),
        );
    }
    pub unsafe fn value(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const std_error_code;
        return (*this).value_;
    }
    pub unsafe fn category(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_error_category>> {
        let this = this.as_ptr() as *const std_error_code;
        return LvalueRef::bind(&(*(*this).category_));
    }
    pub unsafe fn default_error_condition(this: LvalueRef<Const<Self>>) -> std_error_condition {
        let this = this.as_ptr() as *const std_error_code;
        return {
            let _code: i32 = (*this).value_;
            std_error_category::default_error_condition_virtual(
                LvalueRef::bind(&raw const (*(*this).category_)),
                _code,
            )
        };
    }
    pub unsafe fn message(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *const std_error_code;
        {
            let _arg0: i32 = (*this).value_;
            std_error_category::message_virtual(
                LvalueRef::bind(&raw const (*(*this).category_)),
                __return,
                _arg0,
            )
        };
        return;
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_error_code;
        return ((*this).value_) != (0);
    }
}
impl Default for std_error_code {
    fn default() -> Self {
        unsafe {
            std_error_code {
                value_: 0,
                category_: ((system_category_24()).as_ptr() as *const std_error_category),
            }
        }
    }
}
pub unsafe fn make_error_code_25(mut e: std_errc) -> std_error_code {
    return {
        let mut __v: std_error_code = ZeroInitialization::zero_init();
        std_error_code::constructor_2(
            &raw mut __v,
            e as i32,
            LvalueRef::bind((generic_category_23()).as_ptr() as *const std_error_category),
        );
        __v
    };
}
pub unsafe fn operator_eq_26(
    a: LvalueRef<Const<std_error_condition>>,
    b: LvalueRef<Const<std_error_condition>>,
) -> bool {
    let a = a.as_ptr() as *const std_error_condition;
    let b = b.as_ptr() as *const std_error_condition;
    return ({
        let __object = &raw const (*((std_error_condition::category(LvalueRef::bind(
            &raw const (*a),
        )))
        .as_ptr() as *const std_error_category));
        let _other: *const std_error_category =
            (std_error_condition::category(LvalueRef::bind(&raw const (*b)))).as_ptr()
                as *const std_error_category;
        std_error_category::operator_eq(LvalueRef::bind(__object), LvalueRef::bind(_other))
    }) && ((std_error_condition::value(LvalueRef::bind(&raw const (*a))))
        == (std_error_condition::value(LvalueRef::bind(&raw const (*b)))));
}
impl std_error_category {
    pub unsafe fn default_error_condition(
        this: LvalueRef<Const<Self>>,
        mut code: i32,
    ) -> std_error_condition {
        let this = this.as_ptr() as *const std_error_category;
        return {
            let mut __v: std_error_condition = ZeroInitialization::zero_init();
            std_error_condition::constructor_2(&raw mut __v, code, LvalueRef::bind(&(*this)));
            __v
        };
    }
}
impl std_error_category {
    pub unsafe fn equivalent_8(
        this: LvalueRef<Const<Self>>,
        mut code: i32,
        condition: LvalueRef<Const<std_error_condition>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_error_category;
        let condition = condition.as_ptr() as *const std_error_condition;
        return {
            temporary!(__tmp_4: std_error_condition = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_4 = std_error_category::default_error_condition_virtual(
                        LvalueRef::bind(this),
                        code,
                    )
                );
                operator_eq_26(LvalueRef::bind(&mut __tmp_4), LvalueRef::bind(condition))
            }
        };
    }
}
impl std_error_category {
    pub unsafe fn equivalent_9(
        this: LvalueRef<Const<Self>>,
        code: LvalueRef<Const<std_error_code>>,
        mut condition: i32,
    ) -> bool {
        let this = this.as_ptr() as *const std_error_category;
        let code = code.as_ptr() as *const std_error_code;
        return (std_error_category::operator_eq(
            LvalueRef::bind(&raw const (*this)),
            LvalueRef::bind(
                (std_error_code::category(LvalueRef::bind(&raw const (*code)))).as_ptr()
                    as *const std_error_category,
            ),
        )) && ((std_error_code::value(LvalueRef::bind(&raw const (*code)))) == (condition));
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_generic_category {
    pub __base: std_error_category,
}
impl std___cpp2rust_generic_category {
    const __VTABLE_0: std_error_category_VTable = std_error_category_VTable {
        __type: TypeInfo::of::<std___cpp2rust_generic_category>(c"St27__cpp2rust_generic_category"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_generic_category, __base)
                as *mut std___cpp2rust_generic_category;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_generic_category>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_generic_category, __base)
                as *mut std___cpp2rust_generic_category;
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_generic_category, __base)
                as *mut std___cpp2rust_generic_category;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        name: |__this| unsafe {
            std___cpp2rust_generic_category::name(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_error_category,
                std___cpp2rust_generic_category,
                __base
            )
                as *const std___cpp2rust_generic_category))
        },
        message: |__this, __a0, __a1| unsafe {
            std___cpp2rust_generic_category::message(
                LvalueRef::bind(derived_ptr!(
                    __this.as_ptr() as *const std_error_category,
                    std___cpp2rust_generic_category,
                    __base
                ) as *const std___cpp2rust_generic_category),
                __a0,
                __a1,
            )
        },
        default_error_condition: |__this, __a0| unsafe {
            std_error_category::default_error_condition(
                LvalueRef::bind(__this.as_ptr() as *const std_error_category),
                __a0,
            )
        },
        equivalent_8: |__this, __a0, __a1| unsafe {
            std_error_category::equivalent_8(
                LvalueRef::bind(__this.as_ptr() as *const std_error_category),
                __a0,
                __a1,
            )
        },
        equivalent_9: |__this, __a0, __a1| unsafe {
            std_error_category::equivalent_9(
                LvalueRef::bind(__this.as_ptr() as *const std_error_category),
                __a0,
                __a1,
            )
        },
    };
    pub unsafe fn name_virtual(
        this: LvalueRef<Const<std___cpp2rust_generic_category>>,
    ) -> *const libc::c_char {
        std_error_category::name_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std___cpp2rust_generic_category,
            __base
        ) as *const std_error_category))
    }
    pub unsafe fn message_virtual(
        this: LvalueRef<Const<std___cpp2rust_generic_category>>,
        __a0: *mut Vec<libc::c_char>,
        __a1: i32,
    ) {
        std_error_category::message_virtual(
            LvalueRef::bind(base_ptr!(
                this.as_ptr() as *const std___cpp2rust_generic_category,
                __base
            ) as *const std_error_category),
            __a0,
            __a1,
        )
    }
}
impl std___cpp2rust_generic_category {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_generic_category) {
        let __p = base_ptr!(__p, __base) as *mut std_error_category;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_generic_category {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_generic_category>) {
        let __p = this.as_ptr() as *mut std___cpp2rust_generic_category;
        let __p = base_ptr!(__p, __base) as *mut std_error_category;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_generic_category {
    pub unsafe fn name(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std___cpp2rust_generic_category;
        return c"generic".as_ptr();
    }
    pub unsafe fn message(
        this: LvalueRef<Const<Self>>,
        __return: *mut Vec<libc::c_char>,
        mut code: i32,
    ) {
        let this = this.as_ptr() as *const std___cpp2rust_generic_category;
        __return.write({
            let mut __tmp_5 = { (libc::strerror(code)).cast_const() };
            std::slice::from_raw_parts(
                __tmp_5,
                (0..).take_while(|&i| *(__tmp_5).add(i) != 0).count() + 1,
            )
            .to_vec()
        });
        return;
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_error_category::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std___cpp2rust_generic_category::__VTABLE_0));
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Destructible)]
#[virtual_delete]
pub struct std___cpp2rust_system_category {
    pub __base: std_error_category,
}
impl std___cpp2rust_system_category {
    const __VTABLE_0: std_error_category_VTable = std_error_category_VTable {
        __type: TypeInfo::of::<std___cpp2rust_system_category>(c"St26__cpp2rust_system_category"),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_system_category, __base)
                as *mut std___cpp2rust_system_category;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std___cpp2rust_system_category>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_system_category, __base)
                as *mut std___cpp2rust_system_category;
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(__this, std___cpp2rust_system_category, __base)
                as *mut std___cpp2rust_system_category;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        name: |__this| unsafe {
            std___cpp2rust_system_category::name(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_error_category,
                std___cpp2rust_system_category,
                __base
            )
                as *const std___cpp2rust_system_category))
        },
        message: |__this, __a0, __a1| unsafe {
            std___cpp2rust_system_category::message(
                LvalueRef::bind(derived_ptr!(
                    __this.as_ptr() as *const std_error_category,
                    std___cpp2rust_system_category,
                    __base
                ) as *const std___cpp2rust_system_category),
                __a0,
                __a1,
            )
        },
        default_error_condition: |__this, __a0| unsafe {
            std___cpp2rust_system_category::default_error_condition(
                LvalueRef::bind(derived_ptr!(
                    __this.as_ptr() as *const std_error_category,
                    std___cpp2rust_system_category,
                    __base
                ) as *const std___cpp2rust_system_category),
                __a0,
            )
        },
        equivalent_8: |__this, __a0, __a1| unsafe {
            std_error_category::equivalent_8(
                LvalueRef::bind(__this.as_ptr() as *const std_error_category),
                __a0,
                __a1,
            )
        },
        equivalent_9: |__this, __a0, __a1| unsafe {
            std_error_category::equivalent_9(
                LvalueRef::bind(__this.as_ptr() as *const std_error_category),
                __a0,
                __a1,
            )
        },
    };
    pub unsafe fn name_virtual(
        this: LvalueRef<Const<std___cpp2rust_system_category>>,
    ) -> *const libc::c_char {
        std_error_category::name_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std___cpp2rust_system_category,
            __base
        ) as *const std_error_category))
    }
    pub unsafe fn message_virtual(
        this: LvalueRef<Const<std___cpp2rust_system_category>>,
        __a0: *mut Vec<libc::c_char>,
        __a1: i32,
    ) {
        std_error_category::message_virtual(
            LvalueRef::bind(base_ptr!(
                this.as_ptr() as *const std___cpp2rust_system_category,
                __base
            ) as *const std_error_category),
            __a0,
            __a1,
        )
    }
    pub unsafe fn default_error_condition_virtual(
        this: LvalueRef<Const<std___cpp2rust_system_category>>,
        __a0: i32,
    ) -> std_error_condition {
        std_error_category::default_error_condition_virtual(
            LvalueRef::bind(base_ptr!(
                this.as_ptr() as *const std___cpp2rust_system_category,
                __base
            ) as *const std_error_category),
            __a0,
        )
    }
}
impl std___cpp2rust_system_category {
    unsafe fn delete_virtual(__p: *mut std___cpp2rust_system_category) {
        let __p = base_ptr!(__p, __base) as *mut std_error_category;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___cpp2rust_system_category {
    unsafe fn destroy_virtual(this: LvalueRef<std___cpp2rust_system_category>) {
        let __p = this.as_ptr() as *mut std___cpp2rust_system_category;
        let __p = base_ptr!(__p, __base) as *mut std_error_category;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___cpp2rust_system_category {
    pub unsafe fn name(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std___cpp2rust_system_category;
        return c"system".as_ptr();
    }
    pub unsafe fn message(
        this: LvalueRef<Const<Self>>,
        __return: *mut Vec<libc::c_char>,
        mut code: i32,
    ) {
        let this = this.as_ptr() as *const std___cpp2rust_system_category;
        __return.write({
            let mut __tmp_6 = { (libc::strerror(code)).cast_const() };
            std::slice::from_raw_parts(
                __tmp_6,
                (0..).take_while(|&i| *(__tmp_6).add(i) != 0).count() + 1,
            )
            .to_vec()
        });
        return;
    }
    pub unsafe fn default_error_condition(
        this: LvalueRef<Const<Self>>,
        mut code: i32,
    ) -> std_error_condition {
        let this = this.as_ptr() as *const std___cpp2rust_system_category;
        let mut known: bool = ((code) >= (0))
            && ((code) <= (libc::EHWPOISON))
            && ((code) != (41))
            && ((code) != (58));
        if known {
            return {
                let mut __v: std_error_condition = ZeroInitialization::zero_init();
                std_error_condition::constructor_2(
                    &raw mut __v,
                    code,
                    LvalueRef::bind((generic_category_23()).as_ptr() as *const std_error_category),
                );
                __v
            };
        }
        return {
            let mut __v: std_error_condition = ZeroInitialization::zero_init();
            std_error_condition::constructor_2(
                &raw mut __v,
                code,
                LvalueRef::bind(&(*this).__base),
            );
            __v
        };
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_error_category::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr)
            .write(VPtr::new(&std___cpp2rust_system_category::__VTABLE_0));
    }
}
pub unsafe fn generic_category_23() -> LvalueRef<Const<std_error_category>> {
    std::cell::LazyCell::force(&*&raw const category_27);
    return LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut category_27)).__base);
}
pub unsafe fn system_category_24() -> LvalueRef<Const<std_error_category>> {
    std::cell::LazyCell::force(&*&raw const category_28);
    return LvalueRef::bind(&(*std::cell::LazyCell::force_mut(&mut *&raw mut category_28)).__base);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std_system_error {
    pub __base: std_runtime_error,
    code_: std_error_code,
}
impl std_system_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_system_error>(c"St12system_error"),
        __cast: |__this, __type| unsafe {
            let __p =
                derived_ptr!(__this, std_system_error, __base.__base) as *mut std_system_error;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_system_error>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_runtime_error>() {
                return (base_ptr!(__p, __base) as *mut std_runtime_error).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p =
                derived_ptr!(__this, std_system_error, __base.__base) as *mut std_system_error;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p =
                derived_ptr!(__this, std_system_error, __base.__base) as *mut std_system_error;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_runtime_error::what(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_exception,
                std_runtime_error,
                __base
            ) as *const std_runtime_error))
        },
    };
}
impl std_system_error {
    unsafe fn delete_virtual(__p: *mut std_system_error) {
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_system_error {
    unsafe fn destroy_virtual(this: LvalueRef<std_system_error>) {
        let __p = this.as_ptr() as *mut std_system_error;
        let __p = base_ptr!(__p, __base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_system_error {
    pub unsafe fn constructor_1(this: *mut Self, mut code: std_error_code) {
        {
            temporary!(__tmp_7: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_runtime_error::constructor_1(
                &raw mut (*this).__base,
                LvalueRef::bind(temporary!(
                    __tmp_7,
                    std_error_code::message(LvalueRef::bind(&raw const code), &raw mut __tmp_7,)
                )),
            )
        };
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_system_error::__VTABLE_0));
        (&raw mut (*this).code_).write(code);
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut code: std_error_code,
        what: LvalueRef<Const<Vec<libc::c_char>>>,
    ) {
        let what = what.as_ptr() as *const Vec<libc::c_char>;
        {
            temporary!(__tmp_9: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_8: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_runtime_error::constructor_1(
                &raw mut (*this).__base,
                LvalueRef::bind(temporary!(
                    __tmp_8 = {
                        let mut __s = {
                            let mut __tmp2 = (*what).clone();
                            __tmp2.pop();
                            __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                                c": ".as_ptr(),
                                (0..).position(|i| *(c": ".as_ptr()).add(i) == 0).unwrap(),
                            ));
                            __tmp2.push(0);
                            __tmp2
                        };
                        __s.append_chars(
                            (*temporary!(
                                __tmp_9,
                                std_error_code::message(
                                    LvalueRef::bind(&raw const code),
                                    &raw mut __tmp_9,
                                )
                            ))
                            .chars(),
                        );
                        __s
                    }
                )),
            )
        };
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_system_error::__VTABLE_0));
        (&raw mut (*this).code_).write(code);
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        mut code: std_error_code,
        mut what: *const libc::c_char,
    ) {
        {
            temporary!(__tmp_10: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_system_error::constructor_2(
                this,
                code,
                LvalueRef::bind(temporary!(
                    __tmp_10 = std::slice::from_raw_parts(
                        what,
                        (0..).take_while(|&i| *(what).add(i) != 0).count() + 1
                    )
                    .to_vec()
                )),
            )
        };
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
    ) {
        let category = category.as_ptr() as *const std_error_category;
        std_system_error::constructor_1(this, {
            let mut __v: std_error_code = ZeroInitialization::zero_init();
            std_error_code::constructor_2(&raw mut __v, value, LvalueRef::bind(category));
            __v
        });
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
        what: LvalueRef<Const<Vec<libc::c_char>>>,
    ) {
        let category = category.as_ptr() as *const std_error_category;
        let what = what.as_ptr() as *const Vec<libc::c_char>;
        std_system_error::constructor_2(
            this,
            {
                let mut __v: std_error_code = ZeroInitialization::zero_init();
                std_error_code::constructor_2(&raw mut __v, value, LvalueRef::bind(category));
                __v
            },
            LvalueRef::bind(what),
        );
    }
    pub unsafe fn constructor_6(
        this: *mut Self,
        mut value: i32,
        category: LvalueRef<Const<std_error_category>>,
        mut what: *const libc::c_char,
    ) {
        let category = category.as_ptr() as *const std_error_category;
        {
            temporary!(__tmp_11: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_system_error::constructor_2(
                this,
                {
                    let mut __v: std_error_code = ZeroInitialization::zero_init();
                    std_error_code::constructor_2(&raw mut __v, value, LvalueRef::bind(category));
                    __v
                },
                LvalueRef::bind(temporary!(
                    __tmp_11 = std::slice::from_raw_parts(
                        what,
                        (0..).take_while(|&i| *(what).add(i) != 0).count() + 1
                    )
                    .to_vec()
                )),
            )
        };
    }
    pub unsafe fn code(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_error_code>> {
        let this = this.as_ptr() as *const std_system_error;
        return LvalueRef::bind(&(*this).code_);
    }
    pub unsafe fn constructor_8(this: *mut Self, _a0: LvalueRef<Const<std_system_error>>) {
        let _a0 = _a0.as_ptr() as *const std_system_error;
        std_runtime_error::constructor_3(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_system_error::__VTABLE_0));
        (&raw mut (*this).code_).write((*_a0).code_);
    }
    pub unsafe fn constructor_9(this: *mut Self, _a0: RvalueRef<std_system_error>) {
        let _a0 = _a0.as_ptr() as *mut std_system_error;
        std_runtime_error::constructor_4(
            &raw mut (*this).__base,
            RvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__base.__vptr).write(VPtr::new(&std_system_error::__VTABLE_0));
        (&raw mut (*this).code_).write((*_a0).code_);
    }
}
static mut category_27: std::cell::LazyCell<std___cpp2rust_generic_category> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: std___cpp2rust_generic_category = {
                let mut __v: std___cpp2rust_generic_category = ZeroInitialization::zero_init();
                std___cpp2rust_generic_category::constructor_1(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    std::cell::LazyCell::force_mut(&mut *&raw mut category_27),
                ))
            });
            __static
        }
    });
static mut category_28: std::cell::LazyCell<std___cpp2rust_system_category> =
    std::cell::LazyCell::new(|| unsafe {
        {
            let __static: std___cpp2rust_system_category = {
                let mut __v: std___cpp2rust_system_category = ZeroInitialization::zero_init();
                std___cpp2rust_system_category::constructor_1(&raw mut __v);
                __v
            };
            libcc2rs::register_static_destructor(|| {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    std::cell::LazyCell::force_mut(&mut *&raw mut category_28),
                ))
            });
            __static
        }
    });
impl std_shared_ptr_const_std_filesystem_filesystem_error___state_ {
    pub unsafe fn constructor_12_1(
        this: *mut Self,
        other: RvalueRef<std_shared_ptr_std_filesystem_filesystem_error___state_>,
    ) {
        let other = other.as_ptr() as *mut std_shared_ptr_std_filesystem_filesystem_error___state_;
        (&raw mut (*this).pointer_).write(((*other).pointer_).cast_const());
        (&raw mut (*this).block_).write((*other).block_);
        (*other).pointer_ = std::ptr::null_mut();
        (*other).block_ = std::ptr::null_mut();
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_shared_ptr_const_std_filesystem_filesystem_error___state_ {
    pointer_: *const std_filesystem_filesystem_error___state,
    block_: *mut std___control_block,
}
impl std_shared_ptr_const_std_filesystem_filesystem_error___state_ {
    pub unsafe fn constructor_9(
        this: *mut Self,
        other: LvalueRef<Const<std_shared_ptr_const_std_filesystem_filesystem_error___state_>>,
    ) {
        let other =
            other.as_ptr() as *const std_shared_ptr_const_std_filesystem_filesystem_error___state_;
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        std___control_block::acquire((*this).block_);
    }
    pub unsafe fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_shared_ptr_const_std_filesystem_filesystem_error___state_>,
    ) {
        let this =
            this.as_ptr() as *mut std_shared_ptr_const_std_filesystem_filesystem_error___state_;
        let other =
            other.as_ptr() as *mut std_shared_ptr_const_std_filesystem_filesystem_error___state_;
        swap(
            (&mut (*this).pointer_).bind_lvalue(),
            (&mut (*other).pointer_).bind_lvalue(),
        );
        swap(
            (&mut (*this).block_).bind_lvalue(),
            (&mut (*other).block_).bind_lvalue(),
        );
    }
    pub unsafe fn operator_arrow(
        this: LvalueRef<Const<Self>>,
    ) -> *const std_filesystem_filesystem_error___state {
        let this =
            this.as_ptr() as *const std_shared_ptr_const_std_filesystem_filesystem_error___state_;
        return (*this).pointer_;
    }
}
impl Destructible for std_shared_ptr_const_std_filesystem_filesystem_error___state_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this =
            this.as_ptr() as *mut std_shared_ptr_const_std_filesystem_filesystem_error___state_;
        std___control_block::release((*this).block_);
    }
}
impl CopyAssignable for std_shared_ptr_const_std_filesystem_filesystem_error___state_ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_shared_ptr_const_std_filesystem_filesystem_error___state_>>,
    ) -> LvalueRef<std_shared_ptr_const_std_filesystem_filesystem_error___state_> {
        let this =
            this.as_ptr() as *mut std_shared_ptr_const_std_filesystem_filesystem_error___state_;
        let other =
            other.as_ptr() as *const std_shared_ptr_const_std_filesystem_filesystem_error___state_;
        {
            temporary!(__tmp_12: std_shared_ptr_const_std_filesystem_filesystem_error___state_ = ZeroInitialization::zero_init());
            std_shared_ptr_const_std_filesystem_filesystem_error___state_::swap ( LvalueRef::bind(&mut ( * (temporary!(__tmp_12, std_shared_ptr_const_std_filesystem_filesystem_error___state_::constructor_9(&raw mut __tmp_12, LvalueRef::bind(other )) ) ) ) ) , LvalueRef ::bind ( & mut ( * this ) ) , )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_shared_ptr_std_filesystem_filesystem_error___state_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        mut p: *mut std_filesystem_filesystem_error___state,
    ) {
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).block_).write(std_shared_ptr_std_filesystem_filesystem_error___state_::__new_block_39_struct_std_filesystem_filesystem_error___state ( p , FalseType , ) );
        std_shared_ptr_std_filesystem_filesystem_error___state_::__share_this_43_struct_std_filesystem_filesystem_error___state ( LvalueRef::bind(this ) , p , ) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_shared_ptr_std_filesystem_filesystem_error___state_ {
    pointer_: *mut std_filesystem_filesystem_error___state,
    block_: *mut std___control_block,
}
impl std_shared_ptr_std_filesystem_filesystem_error___state_ {
    unsafe fn __new_block_39_struct_std_filesystem_filesystem_error___state(
        mut p: *mut std_filesystem_filesystem_error___state,
        mut _a1: FalseType,
    ) -> *mut std___control_block {
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!(
            (::std::mem::size_of::<std_filesystem_filesystem_error___state>()) > (0_usize),
            "sizeof(U) > 0"
        );;
        match ::libcc2rs::catch::<*mut std___control_block>(&["..."], || unsafe {
            return ::libcc2rs::Flow::Return(base_ptr!(
                {
                    let __p: *mut std___pointer_block_std_filesystem_filesystem_error___state_  = Box::leak(Box::new(<std___pointer_block_std_filesystem_filesystem_error___state_ >::zero_init()));
                    std___pointer_block_std_filesystem_filesystem_error___state_::constructor_1(
                        __p, p,
                    );
                    __p
                },
                __base
            ) as *mut std___control_block);
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Ok(::libcc2rs::Flow::Return(__value)) => {
                return __value;
            }
            Err(__caught) => {
                {
                    let __p = p;
                    if !__p.is_null() {
                        Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __share_42_struct_std_filesystem_filesystem_error___state_struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: *mut std_filesystem_filesystem_error___state,
        mut _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_std_filesystem_filesystem_error___state_;
    }
    unsafe fn __share_this_43_struct_std_filesystem_filesystem_error___state(
        this: LvalueRef<Self>,
        mut p: *mut std_filesystem_filesystem_error___state,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_std_filesystem_filesystem_error___state_;
        std_shared_ptr_std_filesystem_filesystem_error___state_::__share_42_struct_std_filesystem_filesystem_error___state_struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this ) , p , FalseType , 0_i64 , ) ;
    }
}
impl Destructible for std_shared_ptr_std_filesystem_filesystem_error___state_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_shared_ptr_std_filesystem_filesystem_error___state_;
        std___control_block::release((*this).block_);
    }
}
impl std_shared_ptr_std_filesystem___cpp2rust_directory_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        mut p: *mut std_filesystem___cpp2rust_directory,
    ) {
        (&raw mut (*this).pointer_).write(p);
        (&raw mut (*this).block_).write(std_shared_ptr_std_filesystem___cpp2rust_directory_::__new_block_39_class_std_filesystem___cpp2rust_directory ( p , FalseType , ) );
        std_shared_ptr_std_filesystem___cpp2rust_directory_::__share_this_43_class_std_filesystem___cpp2rust_directory ( LvalueRef::bind(this ) , p , ) ;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_shared_ptr_std_filesystem___cpp2rust_directory_ {
    pointer_: *mut std_filesystem___cpp2rust_directory,
    block_: *mut std___control_block,
}
impl std_shared_ptr_std_filesystem___cpp2rust_directory_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_9(
        this: *mut Self,
        other: LvalueRef<Const<std_shared_ptr_std_filesystem___cpp2rust_directory_>>,
    ) {
        let other = other.as_ptr() as *const std_shared_ptr_std_filesystem___cpp2rust_directory_;
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        std___control_block::acquire((*this).block_);
    }
    pub unsafe fn constructor_11(
        this: *mut Self,
        other: RvalueRef<std_shared_ptr_std_filesystem___cpp2rust_directory_>,
    ) {
        let other = other.as_ptr() as *mut std_shared_ptr_std_filesystem___cpp2rust_directory_;
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        (*other).pointer_ = std::ptr::null_mut();
        (*other).block_ = std::ptr::null_mut();
    }
    pub unsafe fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_shared_ptr_std_filesystem___cpp2rust_directory_>,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_std_filesystem___cpp2rust_directory_;
        let other = other.as_ptr() as *mut std_shared_ptr_std_filesystem___cpp2rust_directory_;
        swap(
            (&mut (*this).pointer_).bind_lvalue(),
            (&mut (*other).pointer_).bind_lvalue(),
        );
        swap(
            (&mut (*this).block_).bind_lvalue(),
            (&mut (*other).block_).bind_lvalue(),
        );
    }
    pub unsafe fn reset(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_shared_ptr_std_filesystem___cpp2rust_directory_;
        {
            temporary!(__tmp_13: std_shared_ptr_std_filesystem___cpp2rust_directory_ = ZeroInitialization::zero_init());
            std_shared_ptr_std_filesystem___cpp2rust_directory_::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_13 = <std_shared_ptr_std_filesystem___cpp2rust_directory_>::default()
                    ))),
                ),
                LvalueRef::bind(&mut (*this)),
            )
        };
    }
    pub unsafe fn get(this: LvalueRef<Const<Self>>) -> *mut std_filesystem___cpp2rust_directory {
        let this = this.as_ptr() as *const std_shared_ptr_std_filesystem___cpp2rust_directory_;
        return (*this).pointer_;
    }
    pub unsafe fn operator_arrow(
        this: LvalueRef<Const<Self>>,
    ) -> *mut std_filesystem___cpp2rust_directory {
        let this = this.as_ptr() as *const std_shared_ptr_std_filesystem___cpp2rust_directory_;
        return (*this).pointer_;
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_shared_ptr_std_filesystem___cpp2rust_directory_;
        return !(((*this).pointer_).is_null());
    }
    unsafe fn __new_block_39_class_std_filesystem___cpp2rust_directory(
        mut p: *mut std_filesystem___cpp2rust_directory,
        mut _a1: FalseType,
    ) -> *mut std___control_block {
        const _: () = assert!(true, "!is_void<U>::value");;
        const _: () = assert!(
            (::std::mem::size_of::<std_filesystem___cpp2rust_directory>()) > (0_usize),
            "sizeof(U) > 0"
        );;
        match ::libcc2rs::catch::<*mut std___control_block>(&["..."], || unsafe {
            return ::libcc2rs::Flow::Return(base_ptr!(
                {
                    let __p: *mut std___pointer_block_std_filesystem___cpp2rust_directory_ =
                        Box::leak(Box::new(
                            <std___pointer_block_std_filesystem___cpp2rust_directory_>::zero_init(),
                        ));
                    std___pointer_block_std_filesystem___cpp2rust_directory_::constructor_1(__p, p);
                    __p
                },
                __base
            ) as *mut std___control_block);
            ::libcc2rs::Flow::Next
        }) {
            Ok(::libcc2rs::Flow::Next) => {}
            Ok(::libcc2rs::Flow::Return(__value)) => {
                return __value;
            }
            Err(__caught) => {
                {
                    let __p = p;
                    if !__p.is_null() {
                        Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                        ::std::mem::drop(Box::from_raw(__p))
                    }
                };
                ::libcc2rs::rethrow();
            }
            _ => unreachable!(),
        };
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn __share_42_class_std_filesystem___cpp2rust_directory_struct_std_integral_constant__Bool__false_(
        this: LvalueRef<Self>,
        mut _a0: *mut std_filesystem___cpp2rust_directory,
        mut _a1: FalseType,
        mut _a2: i64,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_std_filesystem___cpp2rust_directory_;
    }
    unsafe fn __share_this_43_class_std_filesystem___cpp2rust_directory(
        this: LvalueRef<Self>,
        mut p: *mut std_filesystem___cpp2rust_directory,
    ) {
        let this = this.as_ptr() as *mut std_shared_ptr_std_filesystem___cpp2rust_directory_;
        std_shared_ptr_std_filesystem___cpp2rust_directory_::__share_42_class_std_filesystem___cpp2rust_directory_struct_std_integral_constant__Bool__false_ ( LvalueRef::bind(this ) , p , FalseType , 0_i64 , ) ;
    }
}
impl Destructible for std_shared_ptr_std_filesystem___cpp2rust_directory_ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_shared_ptr_std_filesystem___cpp2rust_directory_;
        std___control_block::release((*this).block_);
    }
}
impl CopyAssignable for std_shared_ptr_std_filesystem___cpp2rust_directory_ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_shared_ptr_std_filesystem___cpp2rust_directory_>>,
    ) -> LvalueRef<std_shared_ptr_std_filesystem___cpp2rust_directory_> {
        let this = this.as_ptr() as *mut std_shared_ptr_std_filesystem___cpp2rust_directory_;
        let other = other.as_ptr() as *const std_shared_ptr_std_filesystem___cpp2rust_directory_;
        {
            temporary!(__tmp_14: std_shared_ptr_std_filesystem___cpp2rust_directory_ = ZeroInitialization::zero_init());
            std_shared_ptr_std_filesystem___cpp2rust_directory_::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_14,
                        std_shared_ptr_std_filesystem___cpp2rust_directory_::constructor_9(
                            &raw mut __tmp_14,
                            LvalueRef::bind(other)
                        )
                    ))),
                ),
                LvalueRef::bind(&mut (*this)),
            )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for std_shared_ptr_std_filesystem___cpp2rust_directory_ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_shared_ptr_std_filesystem___cpp2rust_directory_>,
    ) -> LvalueRef<std_shared_ptr_std_filesystem___cpp2rust_directory_> {
        let this = this.as_ptr() as *mut std_shared_ptr_std_filesystem___cpp2rust_directory_;
        let other = other.as_ptr() as *mut std_shared_ptr_std_filesystem___cpp2rust_directory_;
        {
            temporary!(__tmp_15: std_shared_ptr_std_filesystem___cpp2rust_directory_ = ZeroInitialization::zero_init());
            std_shared_ptr_std_filesystem___cpp2rust_directory_::swap(
                LvalueRef::bind(
                    &mut (*(temporary!(
                        __tmp_15,
                        std_shared_ptr_std_filesystem___cpp2rust_directory_::constructor_11(
                            &raw mut __tmp_15,
                            RvalueRef::bind(other)
                        )
                    ))),
                ),
                LvalueRef::bind(&mut (*this)),
            )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl Default for std_shared_ptr_std_filesystem___cpp2rust_directory_ {
    fn default() -> Self {
        unsafe {
            std_shared_ptr_std_filesystem___cpp2rust_directory_ {
                pointer_: std::ptr::null_mut(),
                block_: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ {
    pointer_: *mut std___cpp2rust_regex_automaton_std_regex_traits_char__,
    block_: *mut std___control_block,
}
impl std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ {
    pub unsafe fn constructor_9(
        this: *mut Self,
        other: LvalueRef<
            Const<std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___>,
        >,
    ) {
        let other = other.as_ptr()
            as *const std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___;
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        std___control_block::acquire((*this).block_);
    }
    pub unsafe fn constructor_11(
        this: *mut Self,
        other: RvalueRef<std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___>,
    ) {
        let other = other.as_ptr()
            as *mut std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___;
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        (*other).pointer_ = std::ptr::null_mut();
        (*other).block_ = std::ptr::null_mut();
    }
    pub unsafe fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___>,
    ) {
        let this = this.as_ptr()
            as *mut std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___;
        let other = other.as_ptr()
            as *mut std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___;
        swap(
            (&mut (*this).pointer_).bind_lvalue(),
            (&mut (*other).pointer_).bind_lvalue(),
        );
        swap(
            (&mut (*this).block_).bind_lvalue(),
            (&mut (*other).block_).bind_lvalue(),
        );
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<std___cpp2rust_regex_automaton_std_regex_traits_char__> {
        let this = this.as_ptr()
            as *const std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___;
        return LvalueRef::bind(&mut (*(*this).pointer_));
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr()
            as *const std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___;
        return !(((*this).pointer_).is_null());
    }
}
impl Destructible for std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___;
        std___control_block::release((*this).block_);
    }
}
impl CopyAssignable for std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___>,
        >,
    ) -> LvalueRef<std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___> {
        let this = this.as_ptr()
            as *mut std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___;
        let other = other.as_ptr()
            as *const std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___;
        {
            temporary!(__tmp_16: std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ = ZeroInitialization::zero_init());
            std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___::swap ( LvalueRef::bind(&mut ( * (temporary!(__tmp_16, std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___::constructor_9(&raw mut __tmp_16, LvalueRef::bind(other )) ) ) ) ) , LvalueRef ::bind ( & mut ( * this ) ) , )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___>,
    ) -> LvalueRef<std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___> {
        let this = this.as_ptr()
            as *mut std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___;
        let other = other.as_ptr()
            as *mut std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___;
        {
            temporary!(__tmp_17: std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ = ZeroInitialization::zero_init());
            std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___::swap ( LvalueRef::bind(&mut ( * (temporary!(__tmp_17, std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___::constructor_11(&raw mut __tmp_17, RvalueRef::bind(other )) ) ) ) ) , LvalueRef ::bind ( & mut ( * this ) ) , )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___ {
    pointer_: *mut std___cpp2rust_regex_automaton_std_regex_traits_wchar_t__,
    block_: *mut std___control_block,
}
impl std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___ {
    pub unsafe fn constructor_9(
        this: *mut Self,
        other: LvalueRef<
            Const<std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___>,
        >,
    ) {
        let other = other.as_ptr()
            as *const std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___;
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        std___control_block::acquire((*this).block_);
    }
    pub unsafe fn constructor_11(
        this: *mut Self,
        other: RvalueRef<std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___>,
    ) {
        let other = other.as_ptr()
            as *mut std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___;
        (&raw mut (*this).pointer_).write((*other).pointer_);
        (&raw mut (*this).block_).write((*other).block_);
        (*other).pointer_ = std::ptr::null_mut();
        (*other).block_ = std::ptr::null_mut();
    }
    pub unsafe fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___>,
    ) {
        let this = this.as_ptr()
            as *mut std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___;
        let other = other.as_ptr()
            as *mut std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___;
        swap(
            (&mut (*this).pointer_).bind_lvalue(),
            (&mut (*other).pointer_).bind_lvalue(),
        );
        swap(
            (&mut (*this).block_).bind_lvalue(),
            (&mut (*other).block_).bind_lvalue(),
        );
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<std___cpp2rust_regex_automaton_std_regex_traits_wchar_t__> {
        let this = this.as_ptr()
            as *const std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___;
        return LvalueRef::bind(&mut (*(*this).pointer_));
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr()
            as *const std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___;
        return !(((*this).pointer_).is_null());
    }
}
impl Destructible for std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___;
        std___control_block::release((*this).block_);
    }
}
impl CopyAssignable for std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___>,
        >,
    ) -> LvalueRef<std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___> {
        let this = this.as_ptr()
            as *mut std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___;
        let other = other.as_ptr()
            as *const std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___;
        {
            temporary!(__tmp_18: std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___ = ZeroInitialization::zero_init());
            std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___::swap ( LvalueRef::bind(&mut ( * (temporary!(__tmp_18, std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___::constructor_9(&raw mut __tmp_18, LvalueRef::bind(other )) ) ) ) ) , LvalueRef ::bind ( & mut ( * this ) ) , )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___>,
    ) -> LvalueRef<std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___> {
        let this = this.as_ptr()
            as *mut std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___;
        let other = other.as_ptr()
            as *mut std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___;
        {
            temporary!(__tmp_19: std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___ = ZeroInitialization::zero_init());
            std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___::swap ( LvalueRef::bind(&mut ( * (temporary!(__tmp_19, std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___::constructor_11(&raw mut __tmp_19, RvalueRef::bind(other )) ) ) ) ) , LvalueRef ::bind ( & mut ( * this ) ) , )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct std___control_block {
    pub __vptr: VPtr<std___control_block_VTable>,
    pub uses: i64,
    pub weak_uses: i64,
}
pub struct std___control_block_VTable {
    pub __type: TypeInfo,
    pub __cast: unsafe fn(*mut std___control_block, ::std::any::TypeId) -> *mut (),
    pub __delete: unsafe fn(*mut std___control_block),
    pub __destroy: unsafe fn(*mut std___control_block),
    pub dispose: unsafe fn(LvalueRef<std___control_block>),
    pub deleter: unsafe fn(
        LvalueRef<std___control_block>,
        LvalueRef<Const<std_type_info>>,
    ) -> *mut ::libc::c_void,
}
impl std___control_block {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___control_block>(c"St15__control_block"),
        __cast: |__this, __type| unsafe {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |_| pure_virtual_call(),
        __destroy: |_| pure_virtual_call(),
        dispose: |__this| pure_virtual_call(),
        deleter: |__this, __a0| unsafe {
            std___control_block::deleter(
                LvalueRef::bind(__this.as_ptr() as *mut std___control_block),
                __a0,
            )
        },
    };
    pub unsafe fn dispose_virtual(this: LvalueRef<std___control_block>) {
        let __f = (*(this.as_ptr() as *mut std___control_block))
            .__vptr
            .get()
            .dispose;
        __f(this)
    }
    pub unsafe fn deleter_virtual(
        this: LvalueRef<std___control_block>,
        __a0: LvalueRef<Const<std_type_info>>,
    ) -> *mut ::libc::c_void {
        let __f = (*(this.as_ptr() as *mut std___control_block))
            .__vptr
            .get()
            .deleter;
        __f(this, __a0)
    }
}
impl std___control_block {
    unsafe fn delete_virtual(__p: *mut std___control_block) {
        let __p = __p as *mut std___control_block;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___control_block {
    unsafe fn destroy_virtual(this: LvalueRef<std___control_block>) {
        let __p = this.as_ptr() as *mut std___control_block;
        let __p = __p as *mut std___control_block;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___control_block {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).__vptr).write(VPtr::new(&std___control_block::__VTABLE_0));
        (&raw mut (*this).uses).write(1_i64);
        (&raw mut (*this).weak_uses).write(1_i64);
    }
    pub unsafe fn deleter(
        this: LvalueRef<Self>,
        _a0: LvalueRef<Const<std_type_info>>,
    ) -> *mut ::libc::c_void {
        let this = this.as_ptr() as *mut std___control_block;
        let _a0 = _a0.as_ptr() as *const std_type_info;
        return std::ptr::null_mut();
    }
    pub unsafe fn acquire(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            {
                let __p = &mut (*block).uses as *mut i64;
                let __a = 1_i64;
                ::libcc2rs::atomic_update_unsafe(__p, |__v: i64| __v.wrapping_add(__a));
            };
        }
    }
    pub unsafe fn acquire_used(mut block: *mut std___control_block) -> bool {
        if (block).is_null() {
            return false;
        }
        let mut uses: i64 = ::libcc2rs::atomic_load_unsafe(&mut (*block).uses as *mut i64);
        'loop_: while (uses) != (0_i64) {
            if ::libcc2rs::atomic_compare_exchange_unsafe(
                &mut (*block).uses as *mut i64,
                &mut uses as *mut i64,
                (uses) + (1_i64),
            ) {
                return true;
            }
        }
        return false;
    }
    pub unsafe fn release(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            if ({
                let __p = &mut (*block).uses as *mut i64;
                let __a = 1_i64;
                ::libcc2rs::atomic_update_unsafe(__p, |__v: i64| __v.wrapping_sub(__a)).1
            }) == (0_i64)
            {
                std___control_block::dispose_virtual(LvalueRef::bind(&raw mut (*block)));
                std___control_block::release_weak(block);
            }
        }
    }
    pub unsafe fn acquire_weak(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            {
                let __p = &mut (*block).weak_uses as *mut i64;
                let __a = 1_i64;
                ::libcc2rs::atomic_update_unsafe(__p, |__v: i64| __v.wrapping_add(__a));
            };
        }
    }
    pub unsafe fn release_weak(mut block: *mut std___control_block) {
        if !((block).is_null()) {
            if ({
                let __p = &mut (*block).weak_uses as *mut i64;
                let __a = 1_i64;
                ::libcc2rs::atomic_update_unsafe(__p, |__v: i64| __v.wrapping_sub(__a)).1
            }) == (0_i64)
            {
                {
                    let __p = block;
                    if !__p.is_null() {
                        let __p = __p as *mut std___control_block;
                        let __f = (*__p).__vptr.get().__delete;
                        __f(__p);
                    }
                };
            }
        }
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: LvalueRef<Const<std___control_block>>) {
        let _a0 = _a0.as_ptr() as *const std___control_block;
        (&raw mut (*this).__vptr).write(VPtr::new(&std___control_block::__VTABLE_0));
        (&raw mut (*this).uses).write((*_a0).uses);
        (&raw mut (*this).weak_uses).write((*_a0).weak_uses);
    }
}
impl Destructible for std___control_block {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___control_block;
        (&raw mut (*this).__vptr).write(VPtr::new(&std___control_block::__VTABLE_0));
    }
    unsafe fn delete_object(this: *mut Self) {
        Self::delete_virtual(this)
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___pointer_block_std_filesystem_filesystem_error___state_ {
    pub __base: std___control_block,
    pointer_: *mut std_filesystem_filesystem_error___state,
}
impl std___pointer_block_std_filesystem_filesystem_error___state_ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_std_filesystem_filesystem_error___state_>(
            c"St15__pointer_blockINSt10filesystem16filesystem_error7__stateEE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(
                __this,
                std___pointer_block_std_filesystem_filesystem_error___state_,
                __base
            )
                as *mut std___pointer_block_std_filesystem_filesystem_error___state_;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<
                    std___pointer_block_std_filesystem_filesystem_error___state_,
                >()
            {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(
                __this,
                std___pointer_block_std_filesystem_filesystem_error___state_,
                __base
            )
                as *mut std___pointer_block_std_filesystem_filesystem_error___state_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(
                __this,
                std___pointer_block_std_filesystem_filesystem_error___state_,
                __base
            )
                as *mut std___pointer_block_std_filesystem_filesystem_error___state_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| unsafe {
            std___pointer_block_std_filesystem_filesystem_error___state_::dispose(LvalueRef::bind(
                derived_ptr!(
                    __this.as_ptr() as *mut std___control_block,
                    std___pointer_block_std_filesystem_filesystem_error___state_,
                    __base
                )
                    as *mut std___pointer_block_std_filesystem_filesystem_error___state_,
            ))
        },
        deleter: |__this, __a0| unsafe {
            std___control_block::deleter(
                LvalueRef::bind(__this.as_ptr() as *mut std___control_block),
                __a0,
            )
        },
    };
    pub unsafe fn dispose_virtual(
        this: LvalueRef<std___pointer_block_std_filesystem_filesystem_error___state_>,
    ) {
        std___control_block::dispose_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *mut std___pointer_block_std_filesystem_filesystem_error___state_,
            __base
        ) as *mut std___control_block))
    }
}
impl std___pointer_block_std_filesystem_filesystem_error___state_ {
    unsafe fn delete_virtual(
        __p: *mut std___pointer_block_std_filesystem_filesystem_error___state_,
    ) {
        let __p = base_ptr!(__p, __base) as *mut std___control_block;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_std_filesystem_filesystem_error___state_ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std___pointer_block_std_filesystem_filesystem_error___state_>,
    ) {
        let __p =
            this.as_ptr() as *mut std___pointer_block_std_filesystem_filesystem_error___state_;
        let __p = base_ptr!(__p, __base) as *mut std___control_block;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_std_filesystem_filesystem_error___state_ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut p: *mut std_filesystem_filesystem_error___state,
    ) {
        std___control_block::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___pointer_block_std_filesystem_filesystem_error___state_::__VTABLE_0,
        ));
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn dispose(this: LvalueRef<Self>) {
        let this =
            this.as_ptr() as *mut std___pointer_block_std_filesystem_filesystem_error___state_;
        {
            let __p = (*this).pointer_;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std___pointer_block_std_filesystem_filesystem_error___state_>>,
    ) {
        let _a0 =
            _a0.as_ptr() as *const std___pointer_block_std_filesystem_filesystem_error___state_;
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___pointer_block_std_filesystem_filesystem_error___state_::__VTABLE_0,
        ));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std___pointer_block_std_filesystem_filesystem_error___state_>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std___pointer_block_std_filesystem_filesystem_error___state_;
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___pointer_block_std_filesystem_filesystem_error___state_::__VTABLE_0,
        ));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
pub struct std___pointer_block_std_filesystem___cpp2rust_directory_ {
    pub __base: std___control_block,
    pointer_: *mut std_filesystem___cpp2rust_directory,
}
impl std___pointer_block_std_filesystem___cpp2rust_directory_ {
    const __VTABLE_0: std___control_block_VTable = std___control_block_VTable {
        __type: TypeInfo::of::<std___pointer_block_std_filesystem___cpp2rust_directory_>(
            c"St15__pointer_blockINSt10filesystem20__cpp2rust_directoryEE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(
                __this,
                std___pointer_block_std_filesystem___cpp2rust_directory_,
                __base
            )
                as *mut std___pointer_block_std_filesystem___cpp2rust_directory_;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type
                == ::std::any::TypeId::of::<std___pointer_block_std_filesystem___cpp2rust_directory_>(
                )
            {
                return __p.cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(
                __this,
                std___pointer_block_std_filesystem___cpp2rust_directory_,
                __base
            )
                as *mut std___pointer_block_std_filesystem___cpp2rust_directory_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(
                __this,
                std___pointer_block_std_filesystem___cpp2rust_directory_,
                __base
            )
                as *mut std___pointer_block_std_filesystem___cpp2rust_directory_;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        dispose: |__this| unsafe {
            std___pointer_block_std_filesystem___cpp2rust_directory_::dispose(LvalueRef::bind(
                derived_ptr!(
                    __this.as_ptr() as *mut std___control_block,
                    std___pointer_block_std_filesystem___cpp2rust_directory_,
                    __base
                ) as *mut std___pointer_block_std_filesystem___cpp2rust_directory_,
            ))
        },
        deleter: |__this, __a0| unsafe {
            std___control_block::deleter(
                LvalueRef::bind(__this.as_ptr() as *mut std___control_block),
                __a0,
            )
        },
    };
    pub unsafe fn dispose_virtual(
        this: LvalueRef<std___pointer_block_std_filesystem___cpp2rust_directory_>,
    ) {
        std___control_block::dispose_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *mut std___pointer_block_std_filesystem___cpp2rust_directory_,
            __base
        ) as *mut std___control_block))
    }
}
impl std___pointer_block_std_filesystem___cpp2rust_directory_ {
    unsafe fn delete_virtual(__p: *mut std___pointer_block_std_filesystem___cpp2rust_directory_) {
        let __p = base_ptr!(__p, __base) as *mut std___control_block;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std___pointer_block_std_filesystem___cpp2rust_directory_ {
    unsafe fn destroy_virtual(
        this: LvalueRef<std___pointer_block_std_filesystem___cpp2rust_directory_>,
    ) {
        let __p = this.as_ptr() as *mut std___pointer_block_std_filesystem___cpp2rust_directory_;
        let __p = base_ptr!(__p, __base) as *mut std___control_block;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std___pointer_block_std_filesystem___cpp2rust_directory_ {
    pub unsafe fn constructor_1(this: *mut Self, mut p: *mut std_filesystem___cpp2rust_directory) {
        std___control_block::constructor_1(&raw mut (*this).__base);
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___pointer_block_std_filesystem___cpp2rust_directory_::__VTABLE_0,
        ));
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn dispose(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std___pointer_block_std_filesystem___cpp2rust_directory_;
        {
            let __p = (*this).pointer_;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std___pointer_block_std_filesystem___cpp2rust_directory_>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___pointer_block_std_filesystem___cpp2rust_directory_;
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&(*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___pointer_block_std_filesystem___cpp2rust_directory_::__VTABLE_0,
        ));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std___pointer_block_std_filesystem___cpp2rust_directory_>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std___pointer_block_std_filesystem___cpp2rust_directory_;
        std___control_block::constructor_3(
            &raw mut (*this).__base,
            LvalueRef::bind(&mut (*_a0).__base),
        );
        (&raw mut (*this).__base.__vptr).write(VPtr::new(
            &std___pointer_block_std_filesystem___cpp2rust_directory_::__VTABLE_0,
        ));
        (&raw mut (*this).pointer_).write((*_a0).pointer_);
    }
}
impl std_shared_ptr_const_std_filesystem_filesystem_error___state_ {}
impl std_shared_ptr_std_filesystem_filesystem_error___state_ {}
impl std_shared_ptr_std_filesystem___cpp2rust_directory_ {}
pub unsafe fn make_shared_29(
    __return: *mut std_shared_ptr_std_filesystem_filesystem_error___state_,
    args_0: RvalueRef<std_filesystem_path>,
    args_1: RvalueRef<std_filesystem_path>,
    args_2: RvalueRef<Vec<libc::c_char>>,
) {
    let args_0 = args_0.as_ptr() as *mut std_filesystem_path;
    let args_1 = args_1.as_ptr() as *mut std_filesystem_path;
    let args_2 = args_2.as_ptr() as *mut Vec<libc::c_char>;
    let mut p: *mut std_filesystem_filesystem_error___state = {
        let __p: *mut std_filesystem_filesystem_error___state = Box::leak(Box::new(
            <std_filesystem_filesystem_error___state>::zero_init(),
        ));
        std_filesystem_filesystem_error___state::constructor_1(
            __p,
            LvalueRef::bind(args_0),
            LvalueRef::bind(args_1),
            LvalueRef::bind(args_2),
        );
        __p
    };
    std_shared_ptr_std_filesystem_filesystem_error___state_::constructor_3_1(__return, p);
    return;
}
pub unsafe fn make_shared_30(
    __return: *mut std_shared_ptr_std_filesystem_filesystem_error___state_,
    args_0: LvalueRef<Const<std_filesystem_path>>,
    args_1: RvalueRef<std_filesystem_path>,
    args_2: RvalueRef<Vec<libc::c_char>>,
) {
    let args_0 = args_0.as_ptr() as *const std_filesystem_path;
    let args_1 = args_1.as_ptr() as *mut std_filesystem_path;
    let args_2 = args_2.as_ptr() as *mut Vec<libc::c_char>;
    let mut p: *mut std_filesystem_filesystem_error___state = {
        let __p: *mut std_filesystem_filesystem_error___state = Box::leak(Box::new(
            <std_filesystem_filesystem_error___state>::zero_init(),
        ));
        std_filesystem_filesystem_error___state::constructor_1(
            __p,
            LvalueRef::bind(args_0),
            LvalueRef::bind(args_1),
            LvalueRef::bind(args_2),
        );
        __p
    };
    std_shared_ptr_std_filesystem_filesystem_error___state_::constructor_3_1(__return, p);
    return;
}
pub unsafe fn make_shared_31(
    __return: *mut std_shared_ptr_std_filesystem_filesystem_error___state_,
    args_0: LvalueRef<Const<std_filesystem_path>>,
    args_1: LvalueRef<Const<std_filesystem_path>>,
    args_2: RvalueRef<Vec<libc::c_char>>,
) {
    let args_0 = args_0.as_ptr() as *const std_filesystem_path;
    let args_1 = args_1.as_ptr() as *const std_filesystem_path;
    let args_2 = args_2.as_ptr() as *mut Vec<libc::c_char>;
    let mut p: *mut std_filesystem_filesystem_error___state = {
        let __p: *mut std_filesystem_filesystem_error___state = Box::leak(Box::new(
            <std_filesystem_filesystem_error___state>::zero_init(),
        ));
        std_filesystem_filesystem_error___state::constructor_1(
            __p,
            LvalueRef::bind(args_0),
            LvalueRef::bind(args_1),
            LvalueRef::bind(args_2),
        );
        __p
    };
    std_shared_ptr_std_filesystem_filesystem_error___state_::constructor_3_1(__return, p);
    return;
}
pub unsafe fn operator_eq_32(
    a: LvalueRef<Const<std_shared_ptr_std_filesystem___cpp2rust_directory_>>,
    b: LvalueRef<Const<std_shared_ptr_std_filesystem___cpp2rust_directory_>>,
) -> bool {
    let a = a.as_ptr() as *const std_shared_ptr_std_filesystem___cpp2rust_directory_;
    let b = b.as_ptr() as *const std_shared_ptr_std_filesystem___cpp2rust_directory_;
    return (std_shared_ptr_std_filesystem___cpp2rust_directory_::get(LvalueRef::bind(
        &raw const (*a),
    ))) == (std_shared_ptr_std_filesystem___cpp2rust_directory_::get(LvalueRef::bind(
        &raw const (*b),
    )));
}
pub unsafe fn operator_eq_33(
    p: LvalueRef<Const<std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___>>,
    mut _a1: *mut ::libc::c_void,
) -> bool {
    let p =
        p.as_ptr() as *const std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___;
    return !(std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___::to_bool(
        LvalueRef::bind(&raw const (*p)),
    ));
}
pub unsafe fn operator_eq_34(
    p: LvalueRef<Const<std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___>>,
    mut _a1: *mut ::libc::c_void,
) -> bool {
    let p = p.as_ptr()
        as *const std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___;
    return !(std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___::to_bool(
        LvalueRef::bind(&raw const (*p)),
    ));
}
pub unsafe fn operator_ne_35(
    a: LvalueRef<Const<std_shared_ptr_std_filesystem___cpp2rust_directory_>>,
    b: LvalueRef<Const<std_shared_ptr_std_filesystem___cpp2rust_directory_>>,
) -> bool {
    let a = a.as_ptr() as *const std_shared_ptr_std_filesystem___cpp2rust_directory_;
    let b = b.as_ptr() as *const std_shared_ptr_std_filesystem___cpp2rust_directory_;
    return (std_shared_ptr_std_filesystem___cpp2rust_directory_::get(LvalueRef::bind(
        &raw const (*a),
    ))) != (std_shared_ptr_std_filesystem___cpp2rust_directory_::get(LvalueRef::bind(
        &raw const (*b),
    )));
}
pub static mut num_36: std::cell::LazyCell<i64> =
    std::cell::LazyCell::new(|| unsafe { ((1_i64) * (1 as i64)) / (1 as i64) });
pub static mut den_38: std::cell::LazyCell<i64> =
    std::cell::LazyCell::new(|| unsafe { (1000000000 as i64) / (1 as i64) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ratio_1__1000000000_ {
    __empty: EmptyObject,
}
pub static mut num_40: std::cell::LazyCell<i64> =
    std::cell::LazyCell::new(|| unsafe { ((1000000000_i64) * (1 as i64)) / (1 as i64) });
pub static mut den_41: std::cell::LazyCell<i64> =
    std::cell::LazyCell::new(|| unsafe { (1 as i64) / (1 as i64) });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_ratio_1000000000__1_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, CopyAssignable, MoveAssignable)]
pub struct std_priority_queue_std_pair_int__int___std_vector_std_pair_int__int___std_allocator_std_pair_int__int______lambda_at_number_theoretic_transform_cpp_104_14__
{
    c: CxxVector<(i32, i32)>,
    comp: FnPtr<Generic>,
}
impl std_priority_queue_std_pair_int__int___std_vector_std_pair_int__int___std_allocator_std_pair_int__int______lambda_at_number_theoretic_transform_cpp_104_14__ { pub unsafe fn constructor_2(this: *mut Self, compare: LvalueRef<Const<FnPtr<Generic> >>, ) { let compare =  compare.as_ptr() as *const FnPtr<Generic>  ; Constructor::construct( &raw mut (*this).c , ()) ;
(&raw mut (*this).comp).write(( * compare ) .copy_from() ); } pub unsafe fn top ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<(i32, i32) >> { let this =  this.as_ptr() as *const std_priority_queue_std_pair_int__int___std_vector_std_pair_int__int___std_allocator_std_pair_int__int______lambda_at_number_theoretic_transform_cpp_104_14__  ; return LvalueRef ::bind ( & *(( * this ) . c ).front() ) ;
} pub unsafe fn constructor_16(this: *mut Self, _a0: RvalueRef<std_priority_queue_std_pair_int__int___std_vector_std_pair_int__int___std_allocator_std_pair_int__int______lambda_at_number_theoretic_transform_cpp_104_14__ >, ) { let _a0 =  _a0.as_ptr() as *mut std_priority_queue_std_pair_int__int___std_vector_std_pair_int__int___std_allocator_std_pair_int__int______lambda_at_number_theoretic_transform_cpp_104_14__  ; Constructor::construct( &raw mut (*this).c , ((& mut ( * _a0 ) . c ).bind_rvalue(),)) ;
(&raw mut (*this).comp).write(( * _a0 ) . comp .move_from() ); } pub unsafe fn emplace_19_int_int ( this: LvalueRef<Self> , args_0: RvalueRef<i32 >, args_1: RvalueRef<i32 >, ) { let this =  this.as_ptr() as *mut std_priority_queue_std_pair_int__int___std_vector_std_pair_int__int___std_allocator_std_pair_int__int______lambda_at_number_theoretic_transform_cpp_104_14__  ; let args_0 =  args_0.as_ptr() as *mut i32  ; let args_1 =  args_1.as_ptr() as *mut i32  ; &mut *CxxVector::emplace_back((& mut ( * this ) . c ).bind_lvalue(), (<RvalueRef<i32 >>::bind(args_0 ),<RvalueRef<i32 >>::bind(args_1 ),)) ;
{ temporary!(__tmp_20: RandomAccessIterator<(i32, i32)> = ZeroInitialization::zero_init());temporary!(__tmp_21: RandomAccessIterator<(i32, i32)> = ZeroInitialization::zero_init());  { temporary!(__tmp_20 = (( * this ) . c ).begin() ); temporary!(__tmp_21 = (( * this ) . c ).end() ); let _comp: FnPtr<Generic>  = ( * this ) . comp .copy_from() ; push_heap_42 ( ParameterObject::bind(& mut __tmp_20) , ParameterObject::bind(& mut __tmp_21) , _comp , ) }   } ;
} }
impl std_chrono_duration_long__std_ratio_1__1000000000__ {
    pub unsafe fn constructor_3_1(this: *mut Self, count: LvalueRef<Const<i64>>) {
        let count = count.as_ptr() as *const i64;
        (&raw mut (*this).count_).write((*count) as i64);
    }
}
impl std_chrono_duration_long__std_ratio_1__1000000000__ {
    pub unsafe fn constructor_4_2(
        this: *mut Self,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    ) {
        let other = other.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
        (&raw mut (*this).count_).write({ temporary!(__tmp_22: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());std_chrono_duration_long__std_ratio_1__1000000000__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_22 = duration_cast_43 ( LvalueRef ::bind ( other ) , ) ) ) ) ) , ) } );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono_duration_long__std_ratio_1__1000000000__ {
    count_: i64,
}
impl std_chrono_duration_long__std_ratio_1__1000000000__ {
    pub unsafe fn count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__;
        return (*this).count_;
    }
    pub unsafe fn operator_add_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
    ) -> LvalueRef<std_chrono_duration_long__std_ratio_1__1000000000__> {
        let this = this.as_ptr() as *mut std_chrono_duration_long__std_ratio_1__1000000000__;
        let other = other.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__;
        (*this).count_ += (*other).count_;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn zero() -> std_chrono_duration_long__std_ratio_1__1000000000__ {
        return {
            temporary!(__tmp_23: i64 = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_duration_long__std_ratio_1__1000000000__ =
                    ZeroInitialization::zero_init();
                std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                    &raw mut __v,
                    LvalueRef::bind(temporary!(
                        __tmp_23 = std_chrono_duration_values_long_::zero()
                    )),
                );
                __v
            }
        };
    }
    pub unsafe fn min() -> std_chrono_duration_long__std_ratio_1__1000000000__ {
        return {
            temporary!(__tmp_24: i64 = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_duration_long__std_ratio_1__1000000000__ =
                    ZeroInitialization::zero_init();
                std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                    &raw mut __v,
                    LvalueRef::bind(temporary!(
                        __tmp_24 = std_chrono_duration_values_long_::min()
                    )),
                );
                __v
            }
        };
    }
}
impl std_chrono_duration_long__std_ratio_1__1__ {
    pub unsafe fn constructor_3_1(this: *mut Self, count: LvalueRef<Const<i64>>) {
        let count = count.as_ptr() as *const i64;
        (&raw mut (*this).count_).write((*count) as i64);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono_duration_long__std_ratio_1__1__ {
    count_: i64,
}
impl std_chrono_duration_long__std_ratio_1__1__ {
    pub unsafe fn count(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
        return (*this).count_;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___
{
    since_epoch_: std_chrono_duration_long__std_ratio_1__1000000000__,
}
impl std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ { pub unsafe fn constructor_2(this: *mut Self, d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__ >>, ) { let d =  d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__  ; (&raw mut (*this).since_epoch_).write(  * d   ); } pub unsafe fn time_since_epoch ( this: LvalueRef<Const<Self>> , ) -> std_chrono_duration_long__std_ratio_1__1000000000__ { let this =  this.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___  ; return ( * this ) . since_epoch_ ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___
{
    since_epoch_: std_chrono_duration_long__std_ratio_1__1000000000__,
}
impl std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ { pub unsafe fn constructor_1(this: *mut Self, ) { (&raw mut (*this).since_epoch_).write(std_chrono_duration_long__std_ratio_1__1000000000__::zero ( ) ); } pub unsafe fn constructor_2(this: *mut Self, d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__ >>, ) { let d =  d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__  ; (&raw mut (*this).since_epoch_).write(  * d   ); } pub unsafe fn time_since_epoch ( this: LvalueRef<Const<Self>> , ) -> std_chrono_duration_long__std_ratio_1__1000000000__ { let this =  this.as_ptr() as *const std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___  ; return ( * this ) . since_epoch_ ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___
{
    since_epoch_: std_chrono_duration_long__std_ratio_1__1000000000__,
}
impl std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___ { pub unsafe fn constructor_2(this: *mut Self, d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__ >>, ) { let d =  d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__  ; (&raw mut (*this).since_epoch_).write(  * d   ); } pub unsafe fn time_since_epoch ( this: LvalueRef<Const<Self>> , ) -> std_chrono_duration_long__std_ratio_1__1000000000__ { let this =  this.as_ptr() as *const std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___  ; return ( * this ) . since_epoch_ ;
} pub unsafe fn min ( ) -> std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___ { return { temporary!(__tmp_25: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());{ let mut __v: std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___  = ZeroInitialization::zero_init(); std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_25 = std_chrono_duration_long__std_ratio_1__1000000000__::min ( ) ) )) ;
__v } } ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono_duration_values_long_ {
    __empty: EmptyObject,
}
impl std_chrono_duration_values_long_ {
    pub unsafe fn zero() -> i64 {
        return 0_i64;
    }
    pub unsafe fn min() -> i64 {
        return -9223372036854775808 as i64;
    }
}
pub unsafe fn duration_cast_44(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> std_chrono_duration_long__std_ratio_1__1__ {
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__;
    return {
        temporary!(__tmp_26: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_26 = if (1000000000 as i64) == (1_i64) {
                        (std_chrono_duration_long__std_ratio_1__1000000000__::count(
                            LvalueRef::bind(&raw const (*d)),
                        ) as i64)
                            * ((1 as i64) as i64)
                    } else {
                        if (1 as i64) == (1_i64) {
                            (std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                LvalueRef::bind(&raw const (*d)),
                            ) as i64)
                                / ((1000000000 as i64) as i64)
                        } else {
                            ((std_chrono_duration_long__std_ratio_1__1000000000__::count(
                                LvalueRef::bind(&raw const (*d)),
                            ) as i64)
                                * ((1 as i64) as i64))
                                / ((1000000000 as i64) as i64)
                        }
                    } as i64
                )),
            );
            __v
        }
    };
}
pub unsafe fn duration_cast_43(
    d: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let d = d.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
    return {
        temporary!(__tmp_27: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000000000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_27 = if (1 as i64) == (1_i64) {
                        (std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                            &raw const (*d),
                        )) as i64)
                            * ((1000000000 as i64) as i64)
                    } else {
                        if (1000000000 as i64) == (1_i64) {
                            (std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                / ((1 as i64) as i64)
                        } else {
                            ((std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                                &raw const (*d),
                            )) as i64)
                                * ((1000000000 as i64) as i64))
                                / ((1 as i64) as i64)
                        }
                    } as i64
                )),
            );
            __v
        }
    };
}
impl std_chrono_duration_long__std_ratio_1__1000000000__ {}
impl std_chrono_duration_long__std_ratio_1__1000000000__ {}
impl std_chrono_duration_long__std_ratio_1__1__ {}
pub unsafe fn operator_add_45(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let a = a.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
    let b = b.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__;
    return {
        temporary!(__tmp_29: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_30: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_28: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000000000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_28 =   ( std_chrono_duration_long__std_ratio_1__1000000000__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_29, std_chrono_duration_long__std_ratio_1__1000000000__::constructor_4_2(&raw mut __tmp_29, LvalueRef::bind(a )) ) ) ) ) , ) ) + ( std_chrono_duration_long__std_ratio_1__1000000000__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_30 =   * b   ) ) ) ) , ) )   ) )) ;
            __v
        }
    };
}
pub unsafe fn operator_sub_46(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let a = a.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__;
    let b = b.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1__;
    return {
        temporary!(__tmp_32: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_33: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_31: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000000000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(&raw mut __v, LvalueRef::bind(temporary!(__tmp_31 =   ( std_chrono_duration_long__std_ratio_1__1000000000__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_32 =   * a   ) ) ) ) , ) ) - ( std_chrono_duration_long__std_ratio_1__1000000000__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_33, std_chrono_duration_long__std_ratio_1__1000000000__::constructor_4_2(&raw mut __tmp_33, LvalueRef::bind(b )) ) ) ) ) , ) )   ) )) ;
            __v
        }
    };
}
pub unsafe fn operator_sub_47(
    a: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
    b: LvalueRef<Const<std_chrono_duration_long__std_ratio_1__1000000000__>>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let a = a.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__;
    let b = b.as_ptr() as *const std_chrono_duration_long__std_ratio_1__1000000000__;
    return {
        temporary!(__tmp_35: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_36: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_34: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000000000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_34 = (std_chrono_duration_long__std_ratio_1__1000000000__::count(
                        LvalueRef::bind(&(*(temporary!(__tmp_35 = *a)))),
                    )) - (std_chrono_duration_long__std_ratio_1__1000000000__::count(
                        LvalueRef::bind(&(*(temporary!(__tmp_36 = *b)))),
                    ))
                )),
            );
            __v
        }
    };
}
pub unsafe fn operator_sub_48(
    a: LvalueRef<Const<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
    b: LvalueRef<Const<std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let a =  a.as_ptr() as *const std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___  ;
    let b =  b.as_ptr() as *const std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___  ;
    return {
        temporary!(__tmp_37: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_38: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_37 = std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind(&raw const ( * a ) ) , ) );
            temporary!(__tmp_38 = std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind(&raw const ( * b ) ) , ) );
            operator_sub_47(
                LvalueRef::bind(&mut __tmp_37),
                LvalueRef::bind(&mut __tmp_38),
            )
        }
    };
}
pub unsafe fn __read_clock_49(mut id: i32) -> std_chrono_duration_long__std_ratio_1__1000000000__ {
    let mut time: ::libc::timespec = std::mem::zeroed();
    libc::clock_gettime(id, &mut time as *mut ::libc::timespec);
    return {
        temporary!(__tmp_39: i64 = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_duration_long__std_ratio_1__1000000000__ =
                ZeroInitialization::zero_init();
            std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                &raw mut __v,
                LvalueRef::bind(temporary!(
                    __tmp_39 = ((time.tv_sec as i64) * (1000000000_i64)) + (time.tv_nsec)
                )),
            );
            __v
        }
    };
}
pub static mut is_steady_50: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono_system_clock {
    __empty: EmptyObject,
}
impl std_chrono_system_clock {
    pub unsafe fn now ( ) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
        return {
            temporary!(__tmp_40: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___  = ZeroInitialization::zero_init();
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_40 = __read_clock_49 ( libc::CLOCK_REALTIME , ) ) )) ;
                __v
            }
        };
    }
    pub unsafe fn to_time_t(
        t: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>,
    ) -> ::libc::time_t {
        let t =  t.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___  ;
        return {
            temporary!(__tmp_42: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
            temporary!(__tmp_41: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
            std_chrono_duration_long__std_ratio_1__1__::count(LvalueRef::bind(
                &(*(temporary!(
                    __tmp_41 = {
                        temporary!(__tmp_42 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind(&raw const ( * t ) ) , ) );
                        duration_cast_44(LvalueRef::bind(&mut __tmp_42))
                    }
                ))),
            )) as ::libc::time_t
        };
    }    pub unsafe fn from_time_t ( mut t : ::libc::time_t , ) -> std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
        return {
            temporary!(__tmp_44: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
            temporary!(__tmp_43: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___  = ZeroInitialization::zero_init();
                std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_43, std_chrono_duration_long__std_ratio_1__1000000000__::constructor_4_2(&raw mut __tmp_43, LvalueRef::bind(temporary!(__tmp_44, std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(&raw mut __tmp_44, LvalueRef::bind(& *(&raw const t ).cast::<i64>() )) ) )) ) )) ;
                __v
            }
        };
    }
}
pub static mut is_steady_51: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { true });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_chrono_steady_clock {
    __empty: EmptyObject,
}
impl std_chrono_steady_clock {
    pub unsafe fn now ( ) -> std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
        return {
            temporary!(__tmp_45: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___  = ZeroInitialization::zero_init();
                std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_45 = __read_clock_49 ( libc::CLOCK_MONOTONIC , ) ) )) ;
                __v
            }
        };
    }
}
pub static mut is_steady_52: std::cell::LazyCell<bool> =
    std::cell::LazyCell::new(|| unsafe { false });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_filesystem___file_clock {
    __empty: EmptyObject,
}
impl std_filesystem___file_clock {
    pub unsafe fn now ( ) -> std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
        return {
            temporary!(__tmp_46: std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_46 = std_chrono_system_clock::now());
                std_filesystem___file_clock::from_sys_2_class_std_chrono_duration_long__struct_std_ratio_1__1000000000___ ( LvalueRef ::bind ( & mut __tmp_46 ) , )
            }
        };
    }    pub unsafe fn from_sys_2_class_std_chrono_duration_long__struct_std_ratio_1__1000000000___ ( t: LvalueRef<Const<std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___ >>, ) -> std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
        let t =  t.as_ptr() as *const std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___  ;
        return {
            temporary!(__tmp_48: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
            temporary!(__tmp_50: i64 = ZeroInitialization::zero_init());
            temporary!(__tmp_49: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
            temporary!(__tmp_47: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
            {
                let mut __v: std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___  = ZeroInitialization::zero_init();
                std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_47 =   { temporary!(__tmp_48 = std_chrono_time_point_std_chrono_system_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind(&raw const ( * t ) ) , ) ); temporary!(__tmp_49, std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(&raw mut __tmp_49, LvalueRef::bind(temporary!(__tmp_50 = 6437664000_i64 ) )) ); operator_sub_46 ( LvalueRef ::bind ( & mut __tmp_48 ) , LvalueRef ::bind ( & mut __tmp_49 ) , ) }   ) )) ;
                __v
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_
{
    x_: [u64; 312],
    next_: usize,
}
impl std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ { pub unsafe fn min ( ) -> u64 { return 0_u64 ;
} pub unsafe fn max ( ) -> u64 { return   ( ! 0_u64 ) >> (   (   (64 as i32 ) as u64   ) . wrapping_sub (   64_u64 as u64   )   )   ;
} pub unsafe fn constructor_2(this: *mut Self, mut value: u64 , ) { (&raw mut (*this).x_).write([0_u64; 312] ); (&raw mut (*this).next_).write(0_usize ); std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::seed ( LvalueRef::bind(this ) , value , ) ;
} pub unsafe fn seed ( this: LvalueRef<Self> , mut value : u64 , ) { let this =  this.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ; ( * this ) . x_ [ ( 0 ) as usize ] =   ( value ) & ( std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::max ( ) )   ;
{ let mut i : usize = 1_usize ;
;
;
'loop_: while   ( i ) < (   312_u64 as usize   )   { 'for_body: { let x : u64 = ( * this ) . x_ [   ( i ) . wrapping_sub ( 1_usize )   ] ;
;
;
( * this ) . x_ [   i   ] =   (   ( (   6364136223846793005_u64 as u64   ) . wrapping_mul (     ( x ) ^ (     ( x ) >> (   (   64_u64 as u64   ) . wrapping_sub ( 2_u64 )   )     )     ) ) . wrapping_add (   i as u64   )   ) & ( std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::max ( ) )   ;
} i .prefix_inc() ;
} } ( * this ) . next_ =   312_u64 as usize   ;
} pub unsafe fn operator_call ( this: LvalueRef<Self> , ) -> u64 { let this =  this.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ; if   ( ( * this ) . next_ ) >= (   312_u64 as usize   )   { std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::__generate ( LvalueRef::bind(this ) , ) ;
} let mut z : u64 = ( * this ) . x_ [   ( * this ) . next_   ] ;
;
;
( * this ) . next_ .prefix_inc() ;
z ^=   (     ( z ) >> ( 29_u64 )     ) & ( 6148914691236517205_u64 )   ;
z ^=   (     ( z ) << ( 17_u64 )     ) & ( 8202884508482404352_u64 )   ;
z ^=   (     ( z ) << ( 37_u64 )     ) & ( 18444473444759240704_u64 )   ;
z ^=   ( z ) >> ( 43_u64 )   ;
return z ;
} unsafe fn __generate ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ; let lower : u64 = (   (   ( 1_u64 ) << ( 31_u64 )   ) as u64   ) . wrapping_sub ( 1_u64 ) ;
;
;
{ let mut i : usize = 0_usize ;
;
;
'loop_: while   ( i ) < (   312_u64 as usize   )   { 'for_body: { let y : u64 =   (     ( ( * this ) . x_ [   i   ] ) & ( ! lower )     ) | (     ( ( * this ) . x_ [ ( (   ( ( i ) . wrapping_add ( 1_usize ) ) as u64   ) . wrapping_rem (   312_u64 as u64   ) ) as usize ] ) & ( lower )     )   ;
;
;
( * this ) . x_ [   i   ] =   (   ( ( * this ) . x_ [ ( (   (   i as u64   ) . wrapping_add (   156_u64 as u64   )   ) . wrapping_rem (   312_u64 as u64   ) ) as usize ] ) ^ (     ( y ) >> ( 1 )     )   ) ^ (   if   (     ( y ) & ( 1_u64 )     ) != ( 0_u64 )   { 13043109905998158313_u64 } else { 0_u64 }   )   ;
} i .prefix_inc() ;
} } ( * this ) . next_ = 0_usize ;
} }
pub type std_regex_constants_syntax_option_type = u32;
pub const std_regex_constants_syntax_option_type___cpp2rust_icase:
    std_regex_constants_syntax_option_type = 1;
pub const std_regex_constants_syntax_option_type___cpp2rust_nosubs:
    std_regex_constants_syntax_option_type = 2;
pub const std_regex_constants_syntax_option_type___cpp2rust_optimize:
    std_regex_constants_syntax_option_type = 4;
pub const std_regex_constants_syntax_option_type___cpp2rust_collate:
    std_regex_constants_syntax_option_type = 8;
pub const std_regex_constants_syntax_option_type___cpp2rust_ECMAScript:
    std_regex_constants_syntax_option_type = 16;
pub const std_regex_constants_syntax_option_type___cpp2rust_basic:
    std_regex_constants_syntax_option_type = 32;
pub const std_regex_constants_syntax_option_type___cpp2rust_extended:
    std_regex_constants_syntax_option_type = 64;
pub const std_regex_constants_syntax_option_type___cpp2rust_awk:
    std_regex_constants_syntax_option_type = 128;
pub const std_regex_constants_syntax_option_type___cpp2rust_grep:
    std_regex_constants_syntax_option_type = 256;
pub const std_regex_constants_syntax_option_type___cpp2rust_egrep:
    std_regex_constants_syntax_option_type = 512;
pub const std_regex_constants_syntax_option_type___cpp2rust_polynomial:
    std_regex_constants_syntax_option_type = 1024;
pub const std_regex_constants_syntax_option_type___cpp2rust_multiline:
    std_regex_constants_syntax_option_type = 2048;
pub static mut icase_67: std::cell::LazyCell<std_regex_constants_syntax_option_type> =
    std::cell::LazyCell::new(|| unsafe { std_regex_constants_syntax_option_type___cpp2rust_icase });
pub static mut collate_68: std::cell::LazyCell<std_regex_constants_syntax_option_type> =
    std::cell::LazyCell::new(|| unsafe {
        std_regex_constants_syntax_option_type___cpp2rust_collate
    });
pub static mut ECMAScript_69: std::cell::LazyCell<std_regex_constants_syntax_option_type> =
    std::cell::LazyCell::new(|| unsafe {
        std_regex_constants_syntax_option_type___cpp2rust_ECMAScript
    });
pub static mut __multiline_70: std::cell::LazyCell<std_regex_constants_syntax_option_type> =
    std::cell::LazyCell::new(|| unsafe {
        std_regex_constants_syntax_option_type___cpp2rust_multiline
    });
pub unsafe fn operator_bitand_71(
    mut a: std_regex_constants_syntax_option_type,
    mut b: std_regex_constants_syntax_option_type,
) -> std_regex_constants_syntax_option_type {
    return ((a as u32) & (b as u32)) as std_regex_constants_syntax_option_type;
}
pub type std_regex_constants_match_flag_type = u32;
pub const std_regex_constants_match_flag_type___cpp2rust_default:
    std_regex_constants_match_flag_type = 0;
pub const std_regex_constants_match_flag_type___cpp2rust_not_bol:
    std_regex_constants_match_flag_type = 1;
pub const std_regex_constants_match_flag_type___cpp2rust_not_eol:
    std_regex_constants_match_flag_type = 2;
pub const std_regex_constants_match_flag_type___cpp2rust_not_bow:
    std_regex_constants_match_flag_type = 4;
pub const std_regex_constants_match_flag_type___cpp2rust_not_eow:
    std_regex_constants_match_flag_type = 8;
pub const std_regex_constants_match_flag_type___cpp2rust_any: std_regex_constants_match_flag_type =
    16;
pub const std_regex_constants_match_flag_type___cpp2rust_not_null:
    std_regex_constants_match_flag_type = 32;
pub const std_regex_constants_match_flag_type___cpp2rust_continuous:
    std_regex_constants_match_flag_type = 64;
pub const std_regex_constants_match_flag_type___cpp2rust_prev_avail:
    std_regex_constants_match_flag_type = 128;
pub const std_regex_constants_match_flag_type___cpp2rust_sed: std_regex_constants_match_flag_type =
    256;
pub const std_regex_constants_match_flag_type___cpp2rust_no_copy:
    std_regex_constants_match_flag_type = 512;
pub const std_regex_constants_match_flag_type___cpp2rust_first_only:
    std_regex_constants_match_flag_type = 1024;
pub static mut match_default_72: std::cell::LazyCell<std_regex_constants_match_flag_type> =
    std::cell::LazyCell::new(|| unsafe { std_regex_constants_match_flag_type___cpp2rust_default });
pub static mut match_not_bol_73: std::cell::LazyCell<std_regex_constants_match_flag_type> =
    std::cell::LazyCell::new(|| unsafe { std_regex_constants_match_flag_type___cpp2rust_not_bol });
pub static mut match_not_eol_74: std::cell::LazyCell<std_regex_constants_match_flag_type> =
    std::cell::LazyCell::new(|| unsafe { std_regex_constants_match_flag_type___cpp2rust_not_eol });
pub static mut match_not_bow_75: std::cell::LazyCell<std_regex_constants_match_flag_type> =
    std::cell::LazyCell::new(|| unsafe { std_regex_constants_match_flag_type___cpp2rust_not_bow });
pub static mut match_not_eow_76: std::cell::LazyCell<std_regex_constants_match_flag_type> =
    std::cell::LazyCell::new(|| unsafe { std_regex_constants_match_flag_type___cpp2rust_not_eow });
pub static mut match_not_null_77: std::cell::LazyCell<std_regex_constants_match_flag_type> =
    std::cell::LazyCell::new(|| unsafe { std_regex_constants_match_flag_type___cpp2rust_not_null });
pub static mut match_continuous_78: std::cell::LazyCell<std_regex_constants_match_flag_type> =
    std::cell::LazyCell::new(|| unsafe {
        std_regex_constants_match_flag_type___cpp2rust_continuous
    });
pub static mut match_prev_avail_79: std::cell::LazyCell<std_regex_constants_match_flag_type> =
    std::cell::LazyCell::new(|| unsafe {
        std_regex_constants_match_flag_type___cpp2rust_prev_avail
    });
pub static mut format_default_80: std::cell::LazyCell<std_regex_constants_match_flag_type> =
    std::cell::LazyCell::new(|| unsafe { std_regex_constants_match_flag_type___cpp2rust_default });
pub unsafe fn operator_bitand_81(
    mut a: std_regex_constants_match_flag_type,
    mut b: std_regex_constants_match_flag_type,
) -> std_regex_constants_match_flag_type {
    return ((a as u32) & (b as u32)) as std_regex_constants_match_flag_type;
}
pub unsafe fn operator_bitor_82(
    mut a: std_regex_constants_match_flag_type,
    mut b: std_regex_constants_match_flag_type,
) -> std_regex_constants_match_flag_type {
    return ((a as u32) | (b as u32)) as std_regex_constants_match_flag_type;
}
pub unsafe fn operator_bitnot_83(
    mut a: std_regex_constants_match_flag_type,
) -> std_regex_constants_match_flag_type {
    return (!(a as u32)) as std_regex_constants_match_flag_type;
}
pub unsafe fn operator_bitand_assign_84(
    a: LvalueRef<std_regex_constants_match_flag_type>,
    mut b: std_regex_constants_match_flag_type,
) -> LvalueRef<std_regex_constants_match_flag_type> {
    let a = a.as_ptr() as *mut std_regex_constants_match_flag_type;
    return LvalueRef::bind(
        match (
            {
                {
                    let _a: std_regex_constants_match_flag_type = *a;
                    operator_bitand_81(_a, b)
                }
            },
            a as *mut std_regex_constants_match_flag_type,
        ) {
            (__tmp_52, __tmp_51) => {
                __tmp_51.write(__tmp_52);
                __tmp_51
            }
        },
    );
}
pub unsafe fn operator_bitor_assign_85(
    a: LvalueRef<std_regex_constants_match_flag_type>,
    mut b: std_regex_constants_match_flag_type,
) -> LvalueRef<std_regex_constants_match_flag_type> {
    let a = a.as_ptr() as *mut std_regex_constants_match_flag_type;
    return LvalueRef::bind(
        match (
            {
                {
                    let _a: std_regex_constants_match_flag_type = *a;
                    operator_bitor_82(_a, b)
                }
            },
            a as *mut std_regex_constants_match_flag_type,
        ) {
            (__tmp_54, __tmp_53) => {
                __tmp_53.write(__tmp_54);
                __tmp_53
            }
        },
    );
}
pub static mut upper_86: std::cell::LazyCell<u32> = std::cell::LazyCell::new(|| unsafe { 1_u32 });
pub static mut lower_87: std::cell::LazyCell<u32> = std::cell::LazyCell::new(|| unsafe { 2_u32 });
pub static mut alpha_88: std::cell::LazyCell<u32> = std::cell::LazyCell::new(|| unsafe { 4_u32 });
pub static mut digit_89: std::cell::LazyCell<u32> = std::cell::LazyCell::new(|| unsafe { 8_u32 });
pub static mut xdigit_90: std::cell::LazyCell<u32> = std::cell::LazyCell::new(|| unsafe { 16_u32 });
pub static mut space_91: std::cell::LazyCell<u32> = std::cell::LazyCell::new(|| unsafe { 32_u32 });
pub static mut print_92: std::cell::LazyCell<u32> = std::cell::LazyCell::new(|| unsafe { 64_u32 });
pub static mut graph_93: std::cell::LazyCell<u32> = std::cell::LazyCell::new(|| unsafe { 128_u32 });
pub static mut cntrl_94: std::cell::LazyCell<u32> = std::cell::LazyCell::new(|| unsafe { 256_u32 });
pub static mut punct_95: std::cell::LazyCell<u32> = std::cell::LazyCell::new(|| unsafe { 512_u32 });
pub static mut alnum_96: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 1024_u32 });
pub static mut blank_97: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 2048_u32 });
pub static mut underscore_98: std::cell::LazyCell<u32> =
    std::cell::LazyCell::new(|| unsafe { 4096_u32 });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_regex_ctype {
    __empty: EmptyObject,
}
impl std___cpp2rust_regex_ctype {
    pub unsafe fn is_1(mut c: libc::c_char, mut mask: u32) -> bool {
        let u: i32 = (c as u8) as i32;
        return ((((mask) & (1 as u32)) != (0_u32)) && ((libcc2rs::ctype::isupper(u)) != (0)))
            || ((((mask) & (2 as u32)) != (0_u32)) && ((libcc2rs::ctype::islower(u)) != (0)))
            || ((((mask) & (4 as u32)) != (0_u32)) && ((libcc2rs::ctype::isalpha(u)) != (0)))
            || ((((mask) & (8 as u32)) != (0_u32)) && ((libcc2rs::ctype::isdigit(u)) != (0)))
            || ((((mask) & (16 as u32)) != (0_u32)) && ((libcc2rs::ctype::isxdigit(u)) != (0)))
            || ((((mask) & (32 as u32)) != (0_u32)) && ((libcc2rs::ctype::isspace(u)) != (0)))
            || ((((mask) & (64 as u32)) != (0_u32)) && ((libcc2rs::ctype::isprint(u)) != (0)))
            || ((((mask) & (128 as u32)) != (0_u32)) && ((libcc2rs::ctype::isgraph(u)) != (0)))
            || ((((mask) & (256 as u32)) != (0_u32)) && ((libcc2rs::ctype::iscntrl(u)) != (0)))
            || ((((mask) & (512 as u32)) != (0_u32)) && ((libcc2rs::ctype::ispunct(u)) != (0)))
            || ((((mask) & (1024 as u32)) != (0_u32)) && ((libcc2rs::ctype::isalnum(u)) != (0)))
            || ((((mask) & (2048 as u32)) != (0_u32)) && ((libcc2rs::ctype::isblank(u)) != (0)))
            || ((((mask) & (4096 as u32)) != (0_u32))
                && ((c as i32) == (('_' as libc::c_char) as i32)));
    }
    pub unsafe fn is_2(mut c: i32, mut mask: u32) -> bool {
        return ((c) >= (0))
            && ((c) < (128))
            && (std___cpp2rust_regex_ctype::is_1(c as libc::c_char, mask));
    }
    pub unsafe fn to_lower_3(mut c: libc::c_char) -> libc::c_char {
        return (libcc2rs::ctype::tolower((c as u8) as i32)) as libc::c_char;
    }
    pub unsafe fn to_upper_4(mut c: libc::c_char) -> libc::c_char {
        return ({
            let mut __tmp_55 = { (c as u8) as i32 };
            if (0..=255).contains(&(__tmp_55)) {
                ((__tmp_55) as u8).to_ascii_uppercase() as i32
            } else {
                __tmp_55
            }
        }) as libc::c_char;
    }
    pub unsafe fn to_lower_5(mut c: i32) -> i32 {
        return if ((c) >= (0)) && ((c) < (128)) {
            std___cpp2rust_regex_ctype::to_lower_3(c as libc::c_char) as i32
        } else {
            c
        };
    }
    pub unsafe fn to_upper_6(mut c: i32) -> i32 {
        return if ((c) >= (0)) && ((c) < (128)) {
            std___cpp2rust_regex_ctype::to_upper_4(c as libc::c_char) as i32
        } else {
            c
        };
    }
    pub unsafe fn narrow_7(mut c: libc::c_char, mut _a1: libc::c_char) -> libc::c_char {
        return c;
    }
    pub unsafe fn narrow_8(mut c: i32, mut fallback: libc::c_char) -> libc::c_char {
        return if ((c) >= (0)) && ((c) < (128)) {
            c as libc::c_char
        } else {
            fallback
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_regex_traits_char_ {
    __empty: EmptyObject,
}
impl std_regex_traits_char_ {
    pub unsafe fn translate(this: LvalueRef<Const<Self>>, mut c: libc::c_char) -> libc::c_char {
        let this = this.as_ptr() as *const std_regex_traits_char_;
        return c;
    }
    pub unsafe fn translate_nocase(
        this: LvalueRef<Const<Self>>,
        mut c: libc::c_char,
    ) -> libc::c_char {
        let this = this.as_ptr() as *const std_regex_traits_char_;
        return std___cpp2rust_regex_ctype::to_lower_3(c);
    }
    pub unsafe fn isctype(
        this: LvalueRef<Const<Self>>,
        mut c: libc::c_char,
        mut mask: u32,
    ) -> bool {
        let this = this.as_ptr() as *const std_regex_traits_char_;
        return std___cpp2rust_regex_ctype::is_1(c, mask);
    }
    pub unsafe fn transform_5_class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        __return: *mut Vec<libc::c_char>,
        first: ParameterObject<RandomAccessIterator<libc::c_char>>,
        last: ParameterObject<RandomAccessIterator<libc::c_char>>,
    ) {
        let first = first.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
        let last = last.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
        let this = this.as_ptr() as *const std_regex_traits_char_;
        {
            temporary!(__tmp_56: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_57: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_58: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_56,
                    Constructor::construct(&raw mut __tmp_56, ((first).bind_lvalue_const(),))
                );
                temporary!(
                    __tmp_57,
                    Constructor::construct(&raw mut __tmp_57, ((last).bind_lvalue_const(),))
                );
                temporary!(__tmp_58 = CxxAllocator::zero_init());
                basic_string_construct_99(
                    __return,
                    ParameterObject::bind(&mut __tmp_56),
                    ParameterObject::bind(&mut __tmp_57),
                    LvalueRef::bind(&mut __tmp_58),
                )
            }
        };
        return;
    }
    pub unsafe fn transform_primary_6_class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char___(
        this: LvalueRef<Const<Self>>,
        __return: *mut Vec<libc::c_char>,
        first: ParameterObject<RandomAccessIterator<libc::c_char>>,
        last: ParameterObject<RandomAccessIterator<libc::c_char>>,
    ) {
        let first = first.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
        let last = last.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
        let this = this.as_ptr() as *const std_regex_traits_char_;
        let mut key: Vec<libc::c_char> = vec![0];
        let _dtor_key = DestroyGuard::new(&raw mut key);
        'loop_: while NotEqualComparable::is_not_equal(
            (first).bind_lvalue_const(),
            (last).bind_lvalue_const(),
        ) {
            'for_body: {
                {
                    let mut __tmp_59 = {
                        std___cpp2rust_regex_ctype::to_lower_3(
                            *((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                                as *const libc::c_char),
                        )
                    };
                    (key).pop();
                    (key).push(__tmp_59);
                    (key).push(0)
                };
            }
            PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
        }
        __return.write(std::mem::replace(&mut key, vec![0]));
        return;
    }
    pub unsafe fn lookup_classname_8_const_char_ptr(
        this: LvalueRef<Const<Self>>,
        mut first: *const libc::c_char,
        mut last: *const libc::c_char,
        mut nocase: bool,
    ) -> u32 {
        let this = this.as_ptr() as *const std_regex_traits_char_;
        let mut name: Vec<libc::c_char> = vec![0];
        let _dtor_name = DestroyGuard::new(&raw mut name);
        'loop_: while (first) != (last) {
            'for_body: {
                {
                    let mut __tmp_60 = {
                        std___cpp2rust_regex_ctype::to_lower_3(
                            std___cpp2rust_regex_ctype::narrow_7(*first, '\0' as libc::c_char),
                        )
                    };
                    (name).pop();
                    (name).push(__tmp_60);
                    (name).push(0)
                };
            }
            first.prefix_inc();
        }
        {
            let mut i: i32 = 0;
            'loop_: while (i) < (15) {
                'for_body: {
                    if {
                        let mut __tmp_61 = {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut names_100))
                                [(i) as usize]
                        };
                        (name) == {
                            std::slice::from_raw_parts(
                                __tmp_61,
                                (0..).take_while(|&i| *(__tmp_61).add(i) != 0).count() + 1,
                            )
                            .to_vec()
                        }
                    } {
                        let mask: u32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut masks_101))
                            [(i) as usize];
                        if (nocase) && (((mask) == (2 as u32)) || ((mask) == (1 as u32))) {
                            return 4 as u32;
                        }
                        return mask;
                    }
                }
                i.prefix_inc();
            }
        }
        return 0_u32;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_regex_traits_wchar_t_ {
    __empty: EmptyObject,
}
impl std_regex_traits_wchar_t_ {
    pub unsafe fn translate(this: LvalueRef<Const<Self>>, mut c: i32) -> i32 {
        let this = this.as_ptr() as *const std_regex_traits_wchar_t_;
        return c;
    }
    pub unsafe fn translate_nocase(this: LvalueRef<Const<Self>>, mut c: i32) -> i32 {
        let this = this.as_ptr() as *const std_regex_traits_wchar_t_;
        return std___cpp2rust_regex_ctype::to_lower_5(c);
    }
    pub unsafe fn isctype(this: LvalueRef<Const<Self>>, mut c: i32, mut mask: u32) -> bool {
        let this = this.as_ptr() as *const std_regex_traits_wchar_t_;
        return std___cpp2rust_regex_ctype::is_2(c, mask);
    }
    pub unsafe fn transform_5_const_wchar_t_ptr(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        mut first: *const i32,
        mut last: *const i32,
    ) {
        let this = this.as_ptr() as *const std_regex_traits_wchar_t_;
        {
            temporary!(__tmp_62: CxxAllocator<i32> = ZeroInitialization::zero_init());
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_12_3(__return, first , last , LvalueRef::bind(temporary!(__tmp_62 = CxxAllocator::zero_init() ) ))
        };
        return;
    }
    pub unsafe fn transform_primary_6_const_wchar_t_ptr(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        mut first: *const i32,
        mut last: *const i32,
    ) {
        let this = this.as_ptr() as *const std_regex_traits_wchar_t_;
        let key: *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ =
            __return
                as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1(
            __return,
        );
        let _returned_key = ::libcc2rs::ReturnGuard::new({
            let __object = __return;
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.add(0)));
            }
        });
        'loop_: while (first) != (last) {
            'for_body: {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back ( LvalueRef::bind(&raw mut ( * key ) ) , std___cpp2rust_regex_ctype::to_lower_5 (   * first   , ) , ) ;
            }
            first.prefix_inc();
        }
        _returned_key.release();
        return;
    }
    pub unsafe fn lookup_classname_8_const_wchar_t_ptr(
        this: LvalueRef<Const<Self>>,
        mut first: *const i32,
        mut last: *const i32,
        mut nocase: bool,
    ) -> u32 {
        let this = this.as_ptr() as *const std_regex_traits_wchar_t_;
        let mut name: Vec<libc::c_char> = vec![0];
        let _dtor_name = DestroyGuard::new(&raw mut name);
        'loop_: while (first) != (last) {
            'for_body: {
                {
                    let mut __tmp_63 = {
                        std___cpp2rust_regex_ctype::to_lower_3(
                            std___cpp2rust_regex_ctype::narrow_8(*first, '\0' as libc::c_char),
                        )
                    };
                    (name).pop();
                    (name).push(__tmp_63);
                    (name).push(0)
                };
            }
            first.prefix_inc();
        }
        {
            let mut i: i32 = 0;
            'loop_: while (i) < (15) {
                'for_body: {
                    if {
                        let mut __tmp_64 = {
                            (*std::cell::LazyCell::force_mut(&mut *&raw mut names_102))
                                [(i) as usize]
                        };
                        (name) == {
                            std::slice::from_raw_parts(
                                __tmp_64,
                                (0..).take_while(|&i| *(__tmp_64).add(i) != 0).count() + 1,
                            )
                            .to_vec()
                        }
                    } {
                        let mask: u32 = (*std::cell::LazyCell::force_mut(&mut *&raw mut masks_103))
                            [(i) as usize];
                        if (nocase) && (((mask) == (2 as u32)) || ((mask) == (1 as u32))) {
                            return 4 as u32;
                        }
                        return mask;
                    }
                }
                i.prefix_inc();
            }
        }
        return 0_u32;
    }
}
pub type std___cpp2rust_regex_opcode = i32;
pub const std___cpp2rust_regex_opcode_dummy: std___cpp2rust_regex_opcode = 0;
pub const std___cpp2rust_regex_opcode_alternative: std___cpp2rust_regex_opcode = 1;
pub const std___cpp2rust_regex_opcode_repeat: std___cpp2rust_regex_opcode = 2;
pub const std___cpp2rust_regex_opcode_backref: std___cpp2rust_regex_opcode = 3;
pub const std___cpp2rust_regex_opcode_line_begin: std___cpp2rust_regex_opcode = 4;
pub const std___cpp2rust_regex_opcode_line_end: std___cpp2rust_regex_opcode = 5;
pub const std___cpp2rust_regex_opcode_word_boundary: std___cpp2rust_regex_opcode = 6;
pub const std___cpp2rust_regex_opcode_lookahead: std___cpp2rust_regex_opcode = 7;
pub const std___cpp2rust_regex_opcode_subexpr_begin: std___cpp2rust_regex_opcode = 8;
pub const std___cpp2rust_regex_opcode_subexpr_end: std___cpp2rust_regex_opcode = 9;
pub const std___cpp2rust_regex_opcode_match: std___cpp2rust_regex_opcode = 10;
pub const std___cpp2rust_regex_opcode_accept: std___cpp2rust_regex_opcode = 11;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_regex_state {
    pub opcode: std___cpp2rust_regex_opcode,
    pub next: i64,
    pub alt: i64,
    pub index: usize,
    pub negated: bool,
}
impl std___cpp2rust_regex_state {
    pub unsafe fn has_alt(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std___cpp2rust_regex_state;
        return (((*this).opcode) == (std___cpp2rust_regex_opcode_alternative))
            || (((*this).opcode) == (std___cpp2rust_regex_opcode_repeat))
            || (((*this).opcode) == (std___cpp2rust_regex_opcode_lookahead));
    }
}
pub type std___cpp2rust_regex_matcher_kind = i32;
pub const std___cpp2rust_regex_matcher_kind_character: std___cpp2rust_regex_matcher_kind = 0;
pub const std___cpp2rust_regex_matcher_kind_any_ecma: std___cpp2rust_regex_matcher_kind = 1;
pub const std___cpp2rust_regex_matcher_kind_any_posix: std___cpp2rust_regex_matcher_kind = 2;
pub const std___cpp2rust_regex_matcher_kind_bracket: std___cpp2rust_regex_matcher_kind = 3;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_regex_matcher_std_regex_traits_char__ {
    pub kind: std___cpp2rust_regex_matcher_kind,
    pub flags: std_regex_constants_syntax_option_type,
    pub character: libc::c_char,
    pub negated: bool,
    pub characters: CxxVector<libc::c_char>,
    pub range_firsts: CxxVector<libc::c_char>,
    pub range_lasts: CxxVector<libc::c_char>,
    pub equivalences: CxxVector<Vec<libc::c_char>>,
    pub classes: u32,
    pub negated_classes: CxxVector<u32>,
    pub cache: CxxVector<bool>,
}
impl std___cpp2rust_regex_matcher_std_regex_traits_char__ {
    pub unsafe fn translate(
        this: LvalueRef<Const<Self>>,
        mut c: libc::c_char,
        traits: LvalueRef<Const<std_regex_traits_char_>>,
    ) -> libc::c_char {
        let this = this.as_ptr() as *const std___cpp2rust_regex_matcher_std_regex_traits_char__;
        let traits = traits.as_ptr() as *const std_regex_traits_char_;
        if (({
            let _a: std_regex_constants_syntax_option_type = (*this).flags;
            operator_bitand_71(_a, 1 as std_regex_constants_syntax_option_type)
        }) as u32)
            != (0_u32)
        {
            return std_regex_traits_char_::translate_nocase(
                LvalueRef::bind(&raw const (*traits)),
                c,
            );
        }
        if (({
            let _a: std_regex_constants_syntax_option_type = (*this).flags;
            operator_bitand_71(_a, 8 as std_regex_constants_syntax_option_type)
        }) as u32)
            != (0_u32)
        {
            return std_regex_traits_char_::translate(LvalueRef::bind(&raw const (*traits)), c);
        }
        return c;
    }
    pub unsafe fn in_range(
        this: LvalueRef<Const<Self>>,
        mut i: usize,
        mut c: libc::c_char,
        traits: LvalueRef<Const<std_regex_traits_char_>>,
    ) -> bool {
        let this = this.as_ptr() as *const std___cpp2rust_regex_matcher_std_regex_traits_char__;
        let traits = traits.as_ptr() as *const std_regex_traits_char_;
        let first: libc::c_char = *((*this).range_firsts).element(i);
        let last: libc::c_char = *((*this).range_lasts).element(i);
        if (({
            let _a: std_regex_constants_syntax_option_type = (*this).flags;
            operator_bitand_71(_a, 1 as std_regex_constants_syntax_option_type)
        }) as u32)
            != (0_u32)
        {
            let lower: libc::c_char = std___cpp2rust_regex_ctype::to_lower_3(c);
            let upper: libc::c_char = std___cpp2rust_regex_ctype::to_upper_4(c);
            return (((first as i32) <= (lower as i32)) && ((lower as i32) <= (last as i32)))
                || (((first as i32) <= (upper as i32)) && ((upper as i32) <= (last as i32)));
        }
        if (({
            let _a: std_regex_constants_syntax_option_type = (*this).flags;
            operator_bitand_71(_a, 8 as std_regex_constants_syntax_option_type)
        }) as u32)
            != (0_u32)
        {
            let mut from: Vec<libc::c_char> = vec![first; (1_usize) as usize]
                .iter()
                .cloned()
                .chain(std::iter::once(0))
                .collect::<Vec<_>>();
            let _dtor_from = DestroyGuard::new(&raw mut from);
            let mut to: Vec<libc::c_char> = vec![last; (1_usize) as usize]
                .iter()
                .cloned()
                .chain(std::iter::once(0))
                .collect::<Vec<_>>();
            let _dtor_to = DestroyGuard::new(&raw mut to);
            let mut text: Vec<libc::c_char> = vec![c; (1_usize) as usize]
                .iter()
                .cloned()
                .chain(std::iter::once(0))
                .collect::<Vec<_>>();
            let _dtor_text = DestroyGuard::new(&raw mut text);
            object!(key, Vec<libc::c_char>, |key| {
                temporary!(__tmp_65: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
                temporary!(__tmp_66: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
                {
                    temporary!(__tmp_65 = RandomAccessIterator::Vec((text).as_ptr().cast_mut()));
                    temporary!(
                        __tmp_66 = RandomAccessIterator::Vec(
                            (text).as_ptr().add((text).len() - 1).cast_mut()
                        )
                    );
                    std_regex_traits_char_::transform_5_class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char___ ( LvalueRef::bind(&raw const ( * traits ) ) , key , ParameterObject::bind(& mut __tmp_65) , ParameterObject::bind(& mut __tmp_66) , )
                }
            });
            return {
                temporary!(__tmp_68: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
                temporary!(__tmp_69: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
                temporary!(__tmp_67: Vec<libc::c_char> = ZeroInitialization::zero_init());
                temporary!(__tmp_71: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
                temporary!(__tmp_72: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
                temporary!(__tmp_70: Vec<libc::c_char> = ZeroInitialization::zero_init());
                ( ( *temporary!(__tmp_67,   { temporary!(__tmp_68 = RandomAccessIterator::Vec((from ).as_ptr().cast_mut()) ); temporary!(__tmp_69 = RandomAccessIterator::Vec((from ).as_ptr().add((from ).len() - 1).cast_mut()) ); std_regex_traits_char_::transform_5_class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char___ ( LvalueRef::bind(&raw const ( * traits ) ) , &raw mut __tmp_67 , ParameterObject::bind(& mut __tmp_68) , ParameterObject::bind(& mut __tmp_69) , ) }   )   ).compare_chars((key ).chars()).is_le() ) && ( (key ).compare_chars(( *temporary!(__tmp_70,   { temporary!(__tmp_71 = RandomAccessIterator::Vec((to ).as_ptr().cast_mut()) ); temporary!(__tmp_72 = RandomAccessIterator::Vec((to ).as_ptr().add((to ).len() - 1).cast_mut()) ); std_regex_traits_char_::transform_5_class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char___ ( LvalueRef::bind(&raw const ( * traits ) ) , &raw mut __tmp_70 , ParameterObject::bind(& mut __tmp_71) , ParameterObject::bind(& mut __tmp_72) , ) }   )   ).chars()).is_le() )
            };
        }
        return ((first as i32) <= (c as i32)) && ((c as i32) <= (last as i32));
    }
    pub unsafe fn in_bracket(
        this: LvalueRef<Const<Self>>,
        mut c: libc::c_char,
        traits: LvalueRef<Const<std_regex_traits_char_>>,
    ) -> bool {
        let this = this.as_ptr() as *const std___cpp2rust_regex_matcher_std_regex_traits_char__;
        let traits = traits.as_ptr() as *const std_regex_traits_char_;
        let translated: libc::c_char =
            std___cpp2rust_regex_matcher_std_regex_traits_char__::translate(
                LvalueRef::bind(this),
                c,
                LvalueRef::bind(traits),
            );
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (((*this).characters).size()) {
                'for_body: {
                    if ((*((*this).characters).element(i)) as i32) == (translated as i32) {
                        return true;
                    }
                }
                i.prefix_inc();
            }
        }
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (((*this).range_firsts).size()) {
                'for_body: {
                    if std___cpp2rust_regex_matcher_std_regex_traits_char__::in_range(
                        LvalueRef::bind(this),
                        i,
                        c,
                        LvalueRef::bind(traits),
                    ) {
                        return true;
                    }
                }
                i.prefix_inc();
            }
        }
        if std_regex_traits_char_::isctype(
            LvalueRef::bind(&raw const (*traits)),
            c,
            (*this).classes,
        ) {
            return true;
        }
        if !(((*this).equivalences).empty()) {
            let mut text: Vec<libc::c_char> = vec![c; (1_usize) as usize]
                .iter()
                .cloned()
                .chain(std::iter::once(0))
                .collect::<Vec<_>>();
            let _dtor_text = DestroyGuard::new(&raw mut text);
            object!(key, Vec<libc::c_char>, |key| {
                temporary!(__tmp_73: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
                temporary!(__tmp_74: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
                {
                    temporary!(__tmp_73 = RandomAccessIterator::Vec((text).as_ptr().cast_mut()));
                    temporary!(
                        __tmp_74 = RandomAccessIterator::Vec(
                            (text).as_ptr().add((text).len() - 1).cast_mut()
                        )
                    );
                    std_regex_traits_char_::transform_primary_6_class___gnu_cxx___normal_iterator_const_char_ptr__class_std_basic_string_char___ ( LvalueRef::bind(&raw const ( * traits ) ) , key , ParameterObject::bind(& mut __tmp_73) , ParameterObject::bind(& mut __tmp_74) , )
                }
            });
            {
                let mut i: usize = 0_usize;
                'loop_: while (i) < (((*this).equivalences).size()) {
                    'for_body: {
                        if (&(*((*this).equivalences).element(i))) == (&key) {
                            return true;
                        }
                    }
                    i.prefix_inc();
                }
            }
        }
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (((*this).negated_classes).size()) {
                'for_body: {
                    if !(std_regex_traits_char_::isctype(
                        LvalueRef::bind(&raw const (*traits)),
                        c,
                        *((*this).negated_classes).element(i),
                    )) {
                        return true;
                    }
                }
                i.prefix_inc();
            }
        }
        return false;
    }
    pub unsafe fn ends_line_10(mut c: libc::c_char) -> bool {
        return ((c as i32) == (('\n' as libc::c_char) as i32))
            || ((c as i32) == (('\r' as libc::c_char) as i32));
    }
    pub unsafe fn matches(
        this: LvalueRef<Const<Self>>,
        mut c: libc::c_char,
        traits: LvalueRef<Const<std_regex_traits_char_>>,
    ) -> bool {
        let this = this.as_ptr() as *const std___cpp2rust_regex_matcher_std_regex_traits_char__;
        let traits = traits.as_ptr() as *const std_regex_traits_char_;
        if ((*this).kind) == (std___cpp2rust_regex_matcher_kind_character) {
            return (std___cpp2rust_regex_matcher_std_regex_traits_char__::translate(
                LvalueRef::bind(this),
                c,
                LvalueRef::bind(traits),
            ) as i32)
                == ((*this).character as i32);
        }
        if ((*this).kind) == (std___cpp2rust_regex_matcher_kind_any_ecma) {
            return !(std___cpp2rust_regex_matcher_std_regex_traits_char__::ends_line_10(c));
        }
        if ((*this).kind) == (std___cpp2rust_regex_matcher_kind_any_posix) {
            return (c as i32) != ((0 as libc::c_char) as i32);
        }
        if !(((*this).cache).empty()) {
            return (*((*this).cache).element((c as u8) as usize)) as bool;
        }
        return (std___cpp2rust_regex_matcher_std_regex_traits_char__::in_bracket(
            LvalueRef::bind(this),
            c,
            LvalueRef::bind(traits),
        ) as i32)
            != ((*this).negated as i32);
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_regex_matcher_std_regex_traits_char__>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std___cpp2rust_regex_matcher_std_regex_traits_char__;
        (&raw mut (*this).kind).write((*_a0).kind);
        (&raw mut (*this).flags).write((*_a0).flags);
        (&raw mut (*this).character).write((*_a0).character);
        (&raw mut (*this).negated).write((*_a0).negated);
        Constructor::construct(
            &raw mut (*this).characters,
            ((&mut (*_a0).characters).bind_rvalue(),),
        );
        Constructor::construct(
            &raw mut (*this).range_firsts,
            ((&mut (*_a0).range_firsts).bind_rvalue(),),
        );
        Constructor::construct(
            &raw mut (*this).range_lasts,
            ((&mut (*_a0).range_lasts).bind_rvalue(),),
        );
        Constructor::construct(
            &raw mut (*this).equivalences,
            ((&mut (*_a0).equivalences).bind_rvalue(),),
        );
        (&raw mut (*this).classes).write((*_a0).classes);
        Constructor::construct(
            &raw mut (*this).negated_classes,
            ((&mut (*_a0).negated_classes).bind_rvalue(),),
        );
        Constructor::construct(&raw mut (*this).cache, ((&mut (*_a0).cache).bind_rvalue(),));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__ {
    pub kind: std___cpp2rust_regex_matcher_kind,
    pub flags: std_regex_constants_syntax_option_type,
    pub character: i32,
    pub negated: bool,
    pub characters: CxxVector<i32>,
    pub range_firsts: CxxVector<i32>,
    pub range_lasts: CxxVector<i32>,
    pub equivalences:
        CxxVector<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    pub classes: u32,
    pub negated_classes: CxxVector<u32>,
    pub cache: CxxVector<bool>,
}
impl std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__ {
    pub unsafe fn translate(
        this: LvalueRef<Const<Self>>,
        mut c: i32,
        traits: LvalueRef<Const<std_regex_traits_wchar_t_>>,
    ) -> i32 {
        let this = this.as_ptr() as *const std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__;
        let traits = traits.as_ptr() as *const std_regex_traits_wchar_t_;
        if (({
            let _a: std_regex_constants_syntax_option_type = (*this).flags;
            operator_bitand_71(_a, 1 as std_regex_constants_syntax_option_type)
        }) as u32)
            != (0_u32)
        {
            return std_regex_traits_wchar_t_::translate_nocase(
                LvalueRef::bind(&raw const (*traits)),
                c,
            );
        }
        if (({
            let _a: std_regex_constants_syntax_option_type = (*this).flags;
            operator_bitand_71(_a, 8 as std_regex_constants_syntax_option_type)
        }) as u32)
            != (0_u32)
        {
            return std_regex_traits_wchar_t_::translate(LvalueRef::bind(&raw const (*traits)), c);
        }
        return c;
    }
    pub unsafe fn in_range(
        this: LvalueRef<Const<Self>>,
        mut i: usize,
        mut c: i32,
        traits: LvalueRef<Const<std_regex_traits_wchar_t_>>,
    ) -> bool {
        let this = this.as_ptr() as *const std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__;
        let traits = traits.as_ptr() as *const std_regex_traits_wchar_t_;
        let first: i32 = *((*this).range_firsts).element(i);
        let last: i32 = *((*this).range_lasts).element(i);
        if (({
            let _a: std_regex_constants_syntax_option_type = (*this).flags;
            operator_bitand_71(_a, 1 as std_regex_constants_syntax_option_type)
        }) as u32)
            != (0_u32)
        {
            let lower: i32 = std___cpp2rust_regex_ctype::to_lower_5(c);
            let upper: i32 = std___cpp2rust_regex_ctype::to_upper_6(c);
            return (((first) <= (lower)) && ((lower) <= (last)))
                || (((first) <= (upper)) && ((upper) <= (last)));
        }
        if (({
            let _a: std_regex_constants_syntax_option_type = (*this).flags;
            operator_bitand_71(_a, 8 as std_regex_constants_syntax_option_type)
        }) as u32)
            != (0_u32)
        {
            object!(
                from,
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
                |from| {
                    temporary!(__tmp_75: CxxAllocator<i32> = ZeroInitialization::zero_init());
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_11(from, 1_usize , first , LvalueRef::bind(temporary!(__tmp_75 = CxxAllocator::zero_init() ) ))
                }
            );
            object!(
                to,
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
                |to| {
                    temporary!(__tmp_76: CxxAllocator<i32> = ZeroInitialization::zero_init());
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_11(to, 1_usize , last , LvalueRef::bind(temporary!(__tmp_76 = CxxAllocator::zero_init() ) ))
                }
            );
            object!(
                text,
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
                |text| {
                    temporary!(__tmp_77: CxxAllocator<i32> = ZeroInitialization::zero_init());
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_11(text, 1_usize , c , LvalueRef::bind(temporary!(__tmp_77 = CxxAllocator::zero_init() ) ))
                }
            );
            object!(
                key,
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
                |key| ({
                    let __object = &raw const (*traits);
                    let _first: *const i32  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_25 ( LvalueRef::bind(&raw const text ) , ) ;
                    let _last: *const i32  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::end_27 ( LvalueRef::bind(&raw const text ) , ) ;
                    std_regex_traits_wchar_t_::transform_5_const_wchar_t_ptr(
                        LvalueRef::bind(__object),
                        key,
                        _first,
                        _last,
                    )
                })
            );
            return {
                temporary!(__tmp_78: std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ = ZeroInitialization::zero_init());
                temporary!(__tmp_79: std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ = ZeroInitialization::zero_init());
                ({
                    temporary!(__tmp_78, {
                        let __object = &raw const (*traits);
                        let _first: *const i32  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_25 ( LvalueRef::bind(&raw const from ) , ) ;
                        let _last: *const i32  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::end_27 ( LvalueRef::bind(&raw const from ) , ) ;
                        std_regex_traits_wchar_t_::transform_5_const_wchar_t_ptr(
                            LvalueRef::bind(__object),
                            &raw mut __tmp_78,
                            _first,
                            _last,
                        )
                    });
                    operator_le_14(LvalueRef::bind(&mut __tmp_78), LvalueRef::bind(&key))
                }) && ({
                    let _a: *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__  = & key ;
                    temporary!(__tmp_79, {
                        let __object = &raw const (*traits);
                        let _first: *const i32  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_25 ( LvalueRef::bind(&raw const to ) , ) ;
                        let _last: *const i32  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::end_27 ( LvalueRef::bind(&raw const to ) , ) ;
                        std_regex_traits_wchar_t_::transform_5_const_wchar_t_ptr(
                            LvalueRef::bind(__object),
                            &raw mut __tmp_79,
                            _first,
                            _last,
                        )
                    });
                    operator_le_14(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_79))
                })
            };
        }
        return ((first) <= (c)) && ((c) <= (last));
    }
    pub unsafe fn in_bracket(
        this: LvalueRef<Const<Self>>,
        mut c: i32,
        traits: LvalueRef<Const<std_regex_traits_wchar_t_>>,
    ) -> bool {
        let this = this.as_ptr() as *const std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__;
        let traits = traits.as_ptr() as *const std_regex_traits_wchar_t_;
        let translated: i32 = std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__::translate(
            LvalueRef::bind(this),
            c,
            LvalueRef::bind(traits),
        );
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (((*this).characters).size()) {
                'for_body: {
                    if ((*((*this).characters).element(i)) as i32) == (translated) {
                        return true;
                    }
                }
                i.prefix_inc();
            }
        }
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (((*this).range_firsts).size()) {
                'for_body: {
                    if std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__::in_range(
                        LvalueRef::bind(this),
                        i,
                        c,
                        LvalueRef::bind(traits),
                    ) {
                        return true;
                    }
                }
                i.prefix_inc();
            }
        }
        if std_regex_traits_wchar_t_::isctype(
            LvalueRef::bind(&raw const (*traits)),
            c,
            (*this).classes,
        ) {
            return true;
        }
        if !(((*this).equivalences).empty()) {
            object!(
                text,
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
                |text| {
                    temporary!(__tmp_80: CxxAllocator<i32> = ZeroInitialization::zero_init());
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_11(text, 1_usize , c , LvalueRef::bind(temporary!(__tmp_80 = CxxAllocator::zero_init() ) ))
                }
            );
            object!(
                key,
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
                |key| ({
                    let __object = &raw const (*traits);
                    let _first: *const i32  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_25 ( LvalueRef::bind(&raw const text ) , ) ;
                    let _last: *const i32  = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::end_27 ( LvalueRef::bind(&raw const text ) , ) ;
                    std_regex_traits_wchar_t_::transform_primary_6_const_wchar_t_ptr(
                        LvalueRef::bind(__object),
                        key,
                        _first,
                        _last,
                    )
                })
            );
            {
                let mut i: usize = 0_usize;
                'loop_: while (i) < (((*this).equivalences).size()) {
                    'for_body: {
                        if {
                            let _a: *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__  = & (*(( * this ) . equivalences ).element( i  )) ;
                            operator_eq_13(LvalueRef::bind(_a), LvalueRef::bind(&key))
                        } {
                            return true;
                        }
                    }
                    i.prefix_inc();
                }
            }
        }
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (((*this).negated_classes).size()) {
                'for_body: {
                    if !(std_regex_traits_wchar_t_::isctype(
                        LvalueRef::bind(&raw const (*traits)),
                        c,
                        *((*this).negated_classes).element(i),
                    )) {
                        return true;
                    }
                }
                i.prefix_inc();
            }
        }
        return false;
    }
    pub unsafe fn ends_line_11(mut c: i32) -> bool {
        return ((c) == (10 as i32)) || ((c) == (13 as i32)) || ((c) == (8232)) || ((c) == (8233));
    }
    pub unsafe fn matches(
        this: LvalueRef<Const<Self>>,
        mut c: i32,
        traits: LvalueRef<Const<std_regex_traits_wchar_t_>>,
    ) -> bool {
        let this = this.as_ptr() as *const std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__;
        let traits = traits.as_ptr() as *const std_regex_traits_wchar_t_;
        if ((*this).kind) == (std___cpp2rust_regex_matcher_kind_character) {
            return (std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__::translate(
                LvalueRef::bind(this),
                c,
                LvalueRef::bind(traits),
            )) == ((*this).character);
        }
        if ((*this).kind) == (std___cpp2rust_regex_matcher_kind_any_ecma) {
            return !(std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__::ends_line_11(c));
        }
        if ((*this).kind) == (std___cpp2rust_regex_matcher_kind_any_posix) {
            return (c) != (0_i32);
        }
        if !(((*this).cache).empty()) {
            return (*((*this).cache).element((c as u8) as usize)) as bool;
        }
        return (std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__::in_bracket(
            LvalueRef::bind(this),
            c,
            LvalueRef::bind(traits),
        ) as i32)
            != ((*this).negated as i32);
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__;
        (&raw mut (*this).kind).write((*_a0).kind);
        (&raw mut (*this).flags).write((*_a0).flags);
        (&raw mut (*this).character).write((*_a0).character);
        (&raw mut (*this).negated).write((*_a0).negated);
        Constructor::construct(
            &raw mut (*this).characters,
            ((&(*_a0).characters).bind_lvalue_const(),),
        );
        Constructor::construct(
            &raw mut (*this).range_firsts,
            ((&(*_a0).range_firsts).bind_lvalue_const(),),
        );
        Constructor::construct(
            &raw mut (*this).range_lasts,
            ((&(*_a0).range_lasts).bind_lvalue_const(),),
        );
        Constructor::construct(
            &raw mut (*this).equivalences,
            ((&(*_a0).equivalences).bind_lvalue_const(),),
        );
        (&raw mut (*this).classes).write((*_a0).classes);
        Constructor::construct(
            &raw mut (*this).negated_classes,
            ((&(*_a0).negated_classes).bind_lvalue_const(),),
        );
        Constructor::construct(
            &raw mut (*this).cache,
            ((&(*_a0).cache).bind_lvalue_const(),),
        );
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__;
        (&raw mut (*this).kind).write((*_a0).kind);
        (&raw mut (*this).flags).write((*_a0).flags);
        (&raw mut (*this).character).write((*_a0).character);
        (&raw mut (*this).negated).write((*_a0).negated);
        Constructor::construct(
            &raw mut (*this).characters,
            ((&mut (*_a0).characters).bind_rvalue(),),
        );
        Constructor::construct(
            &raw mut (*this).range_firsts,
            ((&mut (*_a0).range_firsts).bind_rvalue(),),
        );
        Constructor::construct(
            &raw mut (*this).range_lasts,
            ((&mut (*_a0).range_lasts).bind_rvalue(),),
        );
        Constructor::construct(
            &raw mut (*this).equivalences,
            ((&mut (*_a0).equivalences).bind_rvalue(),),
        );
        (&raw mut (*this).classes).write((*_a0).classes);
        Constructor::construct(
            &raw mut (*this).negated_classes,
            ((&mut (*_a0).negated_classes).bind_rvalue(),),
        );
        Constructor::construct(&raw mut (*this).cache, ((&mut (*_a0).cache).bind_rvalue(),));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_regex_automaton_std_regex_traits_char__ {
    pub flags: std_regex_constants_syntax_option_type,
    pub subexpressions: usize,
    pub states: CxxVector<std___cpp2rust_regex_state>,
    pub matchers: CxxVector<std___cpp2rust_regex_matcher_std_regex_traits_char__>,
    pub traits: std_regex_traits_char_,
}
impl std___cpp2rust_regex_automaton_std_regex_traits_char__ {
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_regex_automaton_std_regex_traits_char__>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std___cpp2rust_regex_automaton_std_regex_traits_char__;
        (&raw mut (*this).flags).write((*_a0).flags);
        (&raw mut (*this).subexpressions).write((*_a0).subexpressions);
        Constructor::construct(
            &raw mut (*this).states,
            ((&mut (*_a0).states).bind_rvalue(),),
        );
        Constructor::construct(
            &raw mut (*this).matchers,
            ((&mut (*_a0).matchers).bind_rvalue(),),
        );
        (&raw mut (*this).traits).write((*_a0).traits);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std___cpp2rust_regex_automaton_std_regex_traits_wchar_t__ {
    pub flags: std_regex_constants_syntax_option_type,
    pub subexpressions: usize,
    pub states: CxxVector<std___cpp2rust_regex_state>,
    pub matchers: CxxVector<std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__>,
    pub traits: std_regex_traits_wchar_t_,
}
impl std___cpp2rust_regex_automaton_std_regex_traits_wchar_t__ {
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<Const<std___cpp2rust_regex_automaton_std_regex_traits_wchar_t__>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std___cpp2rust_regex_automaton_std_regex_traits_wchar_t__;
        (&raw mut (*this).flags).write((*_a0).flags);
        (&raw mut (*this).subexpressions).write((*_a0).subexpressions);
        Constructor::construct(
            &raw mut (*this).states,
            ((&(*_a0).states).bind_lvalue_const(),),
        );
        Constructor::construct(
            &raw mut (*this).matchers,
            ((&(*_a0).matchers).bind_lvalue_const(),),
        );
        (&raw mut (*this).traits).write((*_a0).traits);
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_regex_automaton_std_regex_traits_wchar_t__>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std___cpp2rust_regex_automaton_std_regex_traits_wchar_t__;
        (&raw mut (*this).flags).write((*_a0).flags);
        (&raw mut (*this).subexpressions).write((*_a0).subexpressions);
        Constructor::construct(
            &raw mut (*this).states,
            ((&mut (*_a0).states).bind_rvalue(),),
        );
        Constructor::construct(
            &raw mut (*this).matchers,
            ((&mut (*_a0).matchers).bind_rvalue(),),
        );
        (&raw mut (*this).traits).write((*_a0).traits);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_basic_regex_char__std_regex_traits_char__ {
    flags_: std_regex_constants_syntax_option_type,
    traits_: std_regex_traits_char_,
    automaton_: std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___,
}
impl std_basic_regex_char__std_regex_traits_char__ {
    pub unsafe fn constructor_4(
        this: *mut Self,
        other: LvalueRef<Const<std_basic_regex_char__std_regex_traits_char__>>,
    ) {
        let other = other.as_ptr() as *const std_basic_regex_char__std_regex_traits_char__;
        (&raw mut (*this).flags_).write((*other).flags_);
        (&raw mut (*this).traits_).write((*other).traits_);
        std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___::constructor_9(
            &raw mut (*this).automaton_,
            LvalueRef::bind(&(*other).automaton_),
        );
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        other: RvalueRef<std_basic_regex_char__std_regex_traits_char__>,
    ) {
        let other = other.as_ptr() as *mut std_basic_regex_char__std_regex_traits_char__;
        (&raw mut (*this).flags_).write((*other).flags_);
        (&raw mut (*this).traits_).write((*other).traits_);
        std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___::constructor_11(
            &raw mut (*this).automaton_,
            RvalueRef::bind(&mut (*other).automaton_),
        );
    }
    pub unsafe fn __cpp2rust_automaton(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___>>
    {
        let this = this.as_ptr() as *const std_basic_regex_char__std_regex_traits_char__;
        return LvalueRef::bind(&(*this).automaton_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_basic_regex_wchar_t__std_regex_traits_wchar_t__ {
    flags_: std_regex_constants_syntax_option_type,
    traits_: std_regex_traits_wchar_t_,
    automaton_: std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___,
}
impl std_basic_regex_wchar_t__std_regex_traits_wchar_t__ {
    pub unsafe fn constructor_4(
        this: *mut Self,
        other: LvalueRef<Const<std_basic_regex_wchar_t__std_regex_traits_wchar_t__>>,
    ) {
        let other = other.as_ptr() as *const std_basic_regex_wchar_t__std_regex_traits_wchar_t__;
        (&raw mut (*this).flags_).write((*other).flags_);
        (&raw mut (*this).traits_).write((*other).traits_);
        std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___::constructor_9(
            &raw mut (*this).automaton_,
            LvalueRef::bind(&(*other).automaton_),
        );
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        other: RvalueRef<std_basic_regex_wchar_t__std_regex_traits_wchar_t__>,
    ) {
        let other = other.as_ptr() as *mut std_basic_regex_wchar_t__std_regex_traits_wchar_t__;
        (&raw mut (*this).flags_).write((*other).flags_);
        (&raw mut (*this).traits_).write((*other).traits_);
        std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___::constructor_11(
            &raw mut (*this).automaton_,
            RvalueRef::bind(&mut (*other).automaton_),
        );
    }
    pub unsafe fn __cpp2rust_automaton(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___>>
    {
        let this = this.as_ptr() as *const std_basic_regex_wchar_t__std_regex_traits_wchar_t__;
        return LvalueRef::bind(&(*this).automaton_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_sub_match_const_char_ptr_ {
    pub first: *const libc::c_char,
    pub second: *const libc::c_char,
    pub matched: bool,
}
impl std_sub_match_const_char_ptr_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std_sub_match_const_char_ptr_ {
    fn default() -> Self {
        unsafe {
            std_sub_match_const_char_ptr_ {
                first: std::ptr::null(),
                second: std::ptr::null(),
                matched: false,
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_sub_match_const_wchar_t_ptr_ {
    pub first: *const i32,
    pub second: *const i32,
    pub matched: bool,
}
impl std_sub_match_const_wchar_t_ptr_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std_sub_match_const_wchar_t_ptr_ {
    fn default() -> Self {
        unsafe {
            std_sub_match_const_wchar_t_ptr_ {
                first: std::ptr::null(),
                second: std::ptr::null(),
                matched: false,
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___ {
    pub first: RandomAccessIterator<libc::c_char>,
    pub second: RandomAccessIterator<libc::c_char>,
    pub matched: bool,
}
impl std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).first).write(RandomAccessIterator::default());
        (&raw mut (*this).second).write(RandomAccessIterator::default());
        (&raw mut (*this).matched).write(false);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_regex_iterator_const_char_ptr__char__std_regex_traits_char__ {
    begin_: *const libc::c_char,
    end_: *const libc::c_char,
    regex_: *const std_basic_regex_char__std_regex_traits_char__,
    flags_: std_regex_constants_match_flag_type,
    match__: std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___,
}
impl std_regex_iterator_const_char_ptr__char__std_regex_traits_char__ {
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<
        Const<std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___>,
    > {
        let this = this.as_ptr()
            as *const std_regex_iterator_const_char_ptr__char__std_regex_traits_char__;
        return LvalueRef::bind(&(*this).match__);
    }
    pub unsafe fn operator_inc_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_regex_iterator_const_char_ptr__char__std_regex_traits_char__> {
        let this =
            this.as_ptr() as *mut std_regex_iterator_const_char_ptr__char__std_regex_traits_char__;
        if ! ( ( * ((std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___ :: operator_index ( LvalueRef::bind(&raw const ( * this ) . match__ ) , 0_usize , ) ).as_ptr() as *const std_sub_match_const_char_ptr_ ) ) . matched ) { return LvalueRef ::bind ( & mut ( * this ) ) ;
}
        let previous : *const libc::c_char = ( * ((std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___ :: operator_index ( LvalueRef::bind(&raw const ( * this ) . match__ ) , 0_usize , ) ).as_ptr() as *const std_sub_match_const_char_ptr_ ) ) . second ;
        let mut start: *const libc::c_char = previous;
        if   ( ( * ((std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___ :: operator_index ( LvalueRef::bind(&raw const ( * this ) . match__ ) , 0_usize , ) ).as_ptr() as *const std_sub_match_const_char_ptr_ ) ) . first ) == ( ( * ((std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___ :: operator_index ( LvalueRef::bind(&raw const ( * this ) . match__ ) , 0_usize , ) ).as_ptr() as *const std_sub_match_const_char_ptr_ ) ) . second )   { if   ( start ) == ( ( * this ) . end_ )   { ( * this ) . regex_ = std::ptr::null() ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} if   { let _last: *const libc::c_char  = ( * this ) . end_ ; let _results: *mut std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___  = & mut ( * this ) . match__ ; let _re: *const std_basic_regex_char__std_regex_traits_char__  = & ( * ( * this ) . regex_ ) ; let _flags: std_regex_constants_match_flag_type  =   { let _a: std_regex_constants_match_flag_type  =   { let _a: std_regex_constants_match_flag_type  = ( * this ) . flags_ ; operator_bitor_82 ( _a ,  32 as std_regex_constants_match_flag_type   , ) }   ; operator_bitor_82 ( _a ,  64 as std_regex_constants_match_flag_type   , ) }   ; regex_search_126 ( start , _last , LvalueRef ::bind ( _results ) , LvalueRef ::bind ( _re ) , _flags , ) }   { std_regex_iterator_const_char_ptr__char__std_regex_traits_char__::extend_prefix ( LvalueRef::bind(this ) , previous , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} start .prefix_inc() ;
}
        ({
            let _a: *mut std_regex_constants_match_flag_type = &mut (*this).flags_;
            operator_bitor_assign_85(
                LvalueRef::bind(_a),
                128 as std_regex_constants_match_flag_type,
            )
        });
        if {
            let _last: *const libc::c_char = (*this).end_;
            let _results: *mut std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___  = & mut ( * this ) . match__ ;
            let _re: *const std_basic_regex_char__std_regex_traits_char__ = &(*(*this).regex_);
            let _flags: std_regex_constants_match_flag_type = (*this).flags_;
            regex_search_126(
                start,
                _last,
                LvalueRef::bind(_results),
                LvalueRef::bind(_re),
                _flags,
            )
        } {
            std_regex_iterator_const_char_ptr__char__std_regex_traits_char__::extend_prefix(
                LvalueRef::bind(this),
                previous,
            );
        } else {
            (*this).regex_ = std::ptr::null();
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_9(
        this: LvalueRef<Self>,
        __return: *mut std_regex_iterator_const_char_ptr__char__std_regex_traits_char__,
        mut _a0: i32,
    ) {
        let this =
            this.as_ptr() as *mut std_regex_iterator_const_char_ptr__char__std_regex_traits_char__;
        let old: *mut std_regex_iterator_const_char_ptr__char__std_regex_traits_char__ =
            __return as *mut std_regex_iterator_const_char_ptr__char__std_regex_traits_char__;
        __return.write((*this).clone());
        let _returned_old = ::libcc2rs::ReturnGuard::new({
            let __object = __return;
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.add(0)));
            }
        });
        std_regex_iterator_const_char_ptr__char__std_regex_traits_char__::operator_inc_8(
            LvalueRef::bind(&raw mut (*this)),
        );
        _returned_old.release();
        return;
    }
    unsafe fn extend_prefix(this: LvalueRef<Self>, mut previous: *const libc::c_char) {
        let this =
            this.as_ptr() as *mut std_regex_iterator_const_char_ptr__char__std_regex_traits_char__;
        (*this).match__.prefix_.first = previous;
        (*this).match__.prefix_.matched =
            ((*this).match__.prefix_.first) != ((*this).match__.prefix_.second);
        (*this).match__.begin_ = (*this).begin_;
    }
    pub unsafe fn constructor_6(
        this: *mut Self,
        _a0: RvalueRef<std_regex_iterator_const_char_ptr__char__std_regex_traits_char__>,
    ) {
        let _a0 =
            _a0.as_ptr() as *mut std_regex_iterator_const_char_ptr__char__std_regex_traits_char__;
        (&raw mut (*this).begin_).write((*_a0).begin_);
        (&raw mut (*this).end_).write((*_a0).end_);
        (&raw mut (*this).regex_).write((*_a0).regex_);
        (&raw mut (*this).flags_).write((*_a0).flags_);
        std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___::constructor_5(&raw mut (*this).match__, RvalueRef::bind(& mut ( * _a0 ) . match__ )) ;
    }
}
impl IteratorTraits for std_regex_iterator_const_char_ptr__char__std_regex_traits_char__ {
    type DifferenceType = isize;
    type ValueType =
        std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___;
    type Pointer =
        *const std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___;
    type Reference = LvalueRef<
        Const<std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___>,
    >;
    type IteratorCategory = ForwardIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_regex_iterator_const_wchar_t_ptr__wchar_t__std_regex_traits_wchar_t__ {
    begin_: *const i32,
    end_: *const i32,
    regex_: *const std_basic_regex_wchar_t__std_regex_traits_wchar_t__,
    flags_: std_regex_constants_match_flag_type,
    match__: std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___,
}
impl std_regex_iterator_const_wchar_t_ptr__wchar_t__std_regex_traits_wchar_t__ {
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<
        Const<
            std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___,
        >,
    > {
        let this = this.as_ptr()
            as *const std_regex_iterator_const_wchar_t_ptr__wchar_t__std_regex_traits_wchar_t__;
        return LvalueRef::bind(&(*this).match__);
    }
    pub unsafe fn operator_inc_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_regex_iterator_const_wchar_t_ptr__wchar_t__std_regex_traits_wchar_t__> {
        let this = this.as_ptr()
            as *mut std_regex_iterator_const_wchar_t_ptr__wchar_t__std_regex_traits_wchar_t__;
        if ! ( ( * ((std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___ :: operator_index ( LvalueRef::bind(&raw const ( * this ) . match__ ) , 0_usize , ) ).as_ptr() as *const std_sub_match_const_wchar_t_ptr_ ) ) . matched ) { return LvalueRef ::bind ( & mut ( * this ) ) ;
}
        let previous : *const i32 = ( * ((std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___ :: operator_index ( LvalueRef::bind(&raw const ( * this ) . match__ ) , 0_usize , ) ).as_ptr() as *const std_sub_match_const_wchar_t_ptr_ ) ) . second ;
        let mut start: *const i32 = previous;
        if   ( ( * ((std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___ :: operator_index ( LvalueRef::bind(&raw const ( * this ) . match__ ) , 0_usize , ) ).as_ptr() as *const std_sub_match_const_wchar_t_ptr_ ) ) . first ) == ( ( * ((std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___ :: operator_index ( LvalueRef::bind(&raw const ( * this ) . match__ ) , 0_usize , ) ).as_ptr() as *const std_sub_match_const_wchar_t_ptr_ ) ) . second )   { if   ( start ) == ( ( * this ) . end_ )   { ( * this ) . regex_ = std::ptr::null() ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} if   { let _last: *const i32  = ( * this ) . end_ ; let _results: *mut std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___  = & mut ( * this ) . match__ ; let _re: *const std_basic_regex_wchar_t__std_regex_traits_wchar_t__  = & ( * ( * this ) . regex_ ) ; let _flags: std_regex_constants_match_flag_type  =   { let _a: std_regex_constants_match_flag_type  =   { let _a: std_regex_constants_match_flag_type  = ( * this ) . flags_ ; operator_bitor_82 ( _a ,  32 as std_regex_constants_match_flag_type   , ) }   ; operator_bitor_82 ( _a ,  64 as std_regex_constants_match_flag_type   , ) }   ; regex_search_127 ( start , _last , LvalueRef ::bind ( _results ) , LvalueRef ::bind ( _re ) , _flags , ) }   { std_regex_iterator_const_wchar_t_ptr__wchar_t__std_regex_traits_wchar_t__::extend_prefix ( LvalueRef::bind(this ) , previous , ) ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} start .prefix_inc() ;
}
        ({
            let _a: *mut std_regex_constants_match_flag_type = &mut (*this).flags_;
            operator_bitor_assign_85(
                LvalueRef::bind(_a),
                128 as std_regex_constants_match_flag_type,
            )
        });
        if {
            let _last: *const i32 = (*this).end_;
            let _results: *mut std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___  = & mut ( * this ) . match__ ;
            let _re: *const std_basic_regex_wchar_t__std_regex_traits_wchar_t__ =
                &(*(*this).regex_);
            let _flags: std_regex_constants_match_flag_type = (*this).flags_;
            regex_search_127(
                start,
                _last,
                LvalueRef::bind(_results),
                LvalueRef::bind(_re),
                _flags,
            )
        } {
            std_regex_iterator_const_wchar_t_ptr__wchar_t__std_regex_traits_wchar_t__::extend_prefix ( LvalueRef::bind(this ) , previous , ) ;
        } else {
            (*this).regex_ = std::ptr::null();
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_9(
        this: LvalueRef<Self>,
        __return: *mut std_regex_iterator_const_wchar_t_ptr__wchar_t__std_regex_traits_wchar_t__,
        mut _a0: i32,
    ) {
        let this = this.as_ptr()
            as *mut std_regex_iterator_const_wchar_t_ptr__wchar_t__std_regex_traits_wchar_t__;
        let old: *mut std_regex_iterator_const_wchar_t_ptr__wchar_t__std_regex_traits_wchar_t__ =
            __return
                as *mut std_regex_iterator_const_wchar_t_ptr__wchar_t__std_regex_traits_wchar_t__;
        __return.write((*this).clone());
        let _returned_old = ::libcc2rs::ReturnGuard::new({
            let __object = __return;
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.add(0)));
            }
        });
        std_regex_iterator_const_wchar_t_ptr__wchar_t__std_regex_traits_wchar_t__::operator_inc_8(
            LvalueRef::bind(&raw mut (*this)),
        );
        _returned_old.release();
        return;
    }
    unsafe fn extend_prefix(this: LvalueRef<Self>, mut previous: *const i32) {
        let this = this.as_ptr()
            as *mut std_regex_iterator_const_wchar_t_ptr__wchar_t__std_regex_traits_wchar_t__;
        (*this).match__.prefix_.first = previous;
        (*this).match__.prefix_.matched =
            ((*this).match__.prefix_.first) != ((*this).match__.prefix_.second);
        (*this).match__.begin_ = (*this).begin_;
    }
    pub unsafe fn constructor_6(
        this: *mut Self,
        _a0: RvalueRef<std_regex_iterator_const_wchar_t_ptr__wchar_t__std_regex_traits_wchar_t__>,
    ) {
        let _a0 = _a0.as_ptr()
            as *mut std_regex_iterator_const_wchar_t_ptr__wchar_t__std_regex_traits_wchar_t__;
        (&raw mut (*this).begin_).write((*_a0).begin_);
        (&raw mut (*this).end_).write((*_a0).end_);
        (&raw mut (*this).regex_).write((*_a0).regex_);
        (&raw mut (*this).flags_).write((*_a0).flags_);
        std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___::constructor_5(&raw mut (*this).match__, RvalueRef::bind(& mut ( * _a0 ) . match__ )) ;
    }
}
impl IteratorTraits for std_regex_iterator_const_wchar_t_ptr__wchar_t__std_regex_traits_wchar_t__ {
    type DifferenceType = isize;
    type ValueType =
        std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___;
    type Pointer = *const std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___ ;
    type Reference = LvalueRef<
        Const<
            std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___,
        >,
    >;
    type IteratorCategory = ForwardIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_regex_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____char__std_regex_traits_char__ { begin_ : RandomAccessIterator<libc::c_char> , end_ : RandomAccessIterator<libc::c_char> , regex_ : *const std_basic_regex_char__std_regex_traits_char__ , flags_ : std_regex_constants_match_flag_type , match__ : std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____ , }
impl std_regex_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____char__std_regex_traits_char__ { pub unsafe fn operator_deref ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____ >> { let this =  this.as_ptr() as *const std_regex_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____char__std_regex_traits_char__  ; return LvalueRef ::bind ( & ( * this ) . match__ ) ;
} pub unsafe fn operator_inc_8 ( this: LvalueRef<Self> , ) -> LvalueRef<std_regex_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____char__std_regex_traits_char__ > { let this =  this.as_ptr() as *mut std_regex_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____char__std_regex_traits_char__  ; if ! ( ( * ((std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____ :: operator_index ( LvalueRef::bind(&raw const ( * this ) . match__ ) , 0_usize , ) ).as_ptr() as *const std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___ ) ) . matched ) { return LvalueRef ::bind ( & mut ( * this ) ) ;
} object!(previous,  RandomAccessIterator<libc::c_char>  , |previous| Constructor::construct( previous , ((& ( * ((std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____ :: operator_index ( LvalueRef::bind(&raw const ( * this ) . match__ ) , 0_usize , ) ).as_ptr() as *const std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___ ) ) . second ).bind_lvalue_const(),)) ); ;
;
object!(start,  RandomAccessIterator<libc::c_char>  , |start| Constructor::construct( start , ((& previous ).bind_lvalue_const(),)) ); ;
;
if Cpp17EqualityComparable::is_equal((& ( * ((std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____ :: operator_index ( LvalueRef::bind(&raw const ( * this ) . match__ ) , 0_usize , ) ).as_ptr() as *const std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___ ) ) . first ).bind_lvalue_const(), (& ( * ((std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____ :: operator_index ( LvalueRef::bind(&raw const ( * this ) . match__ ) , 0_usize , ) ).as_ptr() as *const std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___ ) ) . second ).bind_lvalue_const()) { if Cpp17EqualityComparable::is_equal((& mut start ).bind_lvalue_const(), (& mut ( * this ) . end_ ).bind_lvalue_const()) { ( * this ) . regex_ = std::ptr::null() ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} if { temporary!(__tmp_81: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());temporary!(__tmp_82: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());  { temporary!(__tmp_81, Constructor::construct( &raw mut __tmp_81 , ((& mut start ).bind_lvalue_const(),)) ); temporary!(__tmp_82, Constructor::construct( &raw mut __tmp_82 , ((& mut ( * this ) . end_ ).bind_lvalue_const(),)) ); let _results: *mut std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____  = & mut ( * this ) . match__ ; let _re: *const std_basic_regex_char__std_regex_traits_char__  = & ( * ( * this ) . regex_ ) ; let _flags: std_regex_constants_match_flag_type  =   { let _a: std_regex_constants_match_flag_type  =   { let _a: std_regex_constants_match_flag_type  = ( * this ) . flags_ ; operator_bitor_82 ( _a ,  32 as std_regex_constants_match_flag_type   , ) }   ; operator_bitor_82 ( _a ,  64 as std_regex_constants_match_flag_type   , ) }   ; regex_search_128 ( ParameterObject::bind(& mut __tmp_81) , ParameterObject::bind(& mut __tmp_82) , LvalueRef ::bind ( _results ) , LvalueRef ::bind ( _re ) , _flags , ) }   } { { temporary!(__tmp_83: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());  { temporary!(__tmp_83, Constructor::construct( &raw mut __tmp_83 , ((& previous ).bind_lvalue_const(),)) ); std_regex_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____char__std_regex_traits_char__::extend_prefix ( LvalueRef::bind(this ) , ParameterObject::bind(& mut __tmp_83) , ) }   } ;
return LvalueRef ::bind ( & mut ( * this ) ) ;
} PrefixIncrement::prefix_increment((& mut start ).bind_lvalue()).as_ptr() ;
} ( { let _a: *mut std_regex_constants_match_flag_type  = & mut ( * this ) . flags_ ; operator_bitor_assign_85 ( LvalueRef ::bind ( _a ) ,  128 as std_regex_constants_match_flag_type   , ) } ) ;
if { temporary!(__tmp_84: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());temporary!(__tmp_85: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());  { temporary!(__tmp_84, Constructor::construct( &raw mut __tmp_84 , ((& mut start ).bind_lvalue_const(),)) ); temporary!(__tmp_85, Constructor::construct( &raw mut __tmp_85 , ((& mut ( * this ) . end_ ).bind_lvalue_const(),)) ); let _results: *mut std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____  = & mut ( * this ) . match__ ; let _re: *const std_basic_regex_char__std_regex_traits_char__  = & ( * ( * this ) . regex_ ) ; let _flags: std_regex_constants_match_flag_type  = ( * this ) . flags_ ; regex_search_128 ( ParameterObject::bind(& mut __tmp_84) , ParameterObject::bind(& mut __tmp_85) , LvalueRef ::bind ( _results ) , LvalueRef ::bind ( _re ) , _flags , ) }   } { { temporary!(__tmp_86: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());  { temporary!(__tmp_86, Constructor::construct( &raw mut __tmp_86 , ((& previous ).bind_lvalue_const(),)) ); std_regex_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____char__std_regex_traits_char__::extend_prefix ( LvalueRef::bind(this ) , ParameterObject::bind(& mut __tmp_86) , ) }   } ;
} else { ( * this ) . regex_ = std::ptr::null() ;
} return LvalueRef ::bind ( & mut ( * this ) ) ;
} pub unsafe fn operator_post_inc_9 ( this: LvalueRef<Self> , __return: *mut std_regex_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____char__std_regex_traits_char__ , mut _a0 : i32 , ) { let this =  this.as_ptr() as *mut std_regex_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____char__std_regex_traits_char__  ; let old: *mut std_regex_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____char__std_regex_traits_char__  = __return as *mut std_regex_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____char__std_regex_traits_char__ ; __return .write ( ( * this ) .clone() ) ;
; let _returned_old = ::libcc2rs::ReturnGuard::new({ let __object = __return; move || { Destructible::destroy(ReferenceBinding::bind_lvalue(__object.add(0))); } }) ;
;
std_regex_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____char__std_regex_traits_char__ :: operator_inc_8 ( LvalueRef::bind(&raw mut ( * this ) ) , ) ;
_returned_old.release(); return ;
;
} unsafe fn extend_prefix ( this: LvalueRef<Self> , previous : ParameterObject<RandomAccessIterator<libc::c_char> > , ) { let previous =  previous.as_ptr() as *mut RandomAccessIterator<libc::c_char>  ; let this =  this.as_ptr() as *mut std_regex_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____char__std_regex_traits_char__  ; CopyAssignable::copy_assign((& mut ( * this ) . match__ . prefix_ . first ).bind_lvalue(), (previous ).bind_lvalue_const()).as_ptr() ;
( * this ) . match__ . prefix_ . matched = NotEqualComparable::is_not_equal((& mut ( * this ) . match__ . prefix_ . first ).bind_lvalue_const(), (& mut ( * this ) . match__ . prefix_ . second ).bind_lvalue_const()) ;
CopyAssignable::copy_assign((& mut ( * this ) . match__ . begin_ ).bind_lvalue(), (& mut ( * this ) . begin_ ).bind_lvalue_const()).as_ptr() ;
} pub unsafe fn constructor_6(this: *mut Self, _a0: RvalueRef<std_regex_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____char__std_regex_traits_char__ >, ) { let _a0 =  _a0.as_ptr() as *mut std_regex_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____char__std_regex_traits_char__  ; Constructor::construct( &raw mut (*this).begin_ , ((& mut ( * _a0 ) . begin_ ).bind_rvalue(),)) ;
Constructor::construct( &raw mut (*this).end_ , ((& mut ( * _a0 ) . end_ ).bind_rvalue(),)) ;
(&raw mut (*this).regex_).write(( * _a0 ) . regex_ ); (&raw mut (*this).flags_).write(( * _a0 ) . flags_ ); std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____::constructor_5(&raw mut (*this).match__, RvalueRef::bind(& mut ( * _a0 ) . match__ )) ;
} }
impl IteratorTraits for std_regex_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____char__std_regex_traits_char__ { type DifferenceType = isize ; type ValueType = std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____ ; type Pointer = *const std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____ ; type Reference = LvalueRef<Const<std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____ >>; type IteratorCategory = ForwardIteratorTag ; }
pub unsafe fn __cpp2rust_regex_run_129(
    mut first: *const libc::c_char,
    mut last: *const libc::c_char,
    results: LvalueRef<
        std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___,
    >,
    re: LvalueRef<Const<std_basic_regex_char__std_regex_traits_char__>>,
    mut flags: std_regex_constants_match_flag_type,
    mut whole: bool,
) -> bool {
    let results = results.as_ptr()
        as *mut std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___;
    let re = re.as_ptr() as *const std_basic_regex_char__std_regex_traits_char__;
    if {
        let _p: *const std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ =
            (std_basic_regex_char__std_regex_traits_char__::__cpp2rust_automaton(LvalueRef::bind(
                &raw const (*re),
            )))
            .as_ptr()
                as *const std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___;
        operator_eq_33(LvalueRef::bind(_p), std::ptr::null_mut())
    } {
        return false;
    }
    let automaton : *const std___cpp2rust_regex_automaton_std_regex_traits_char__ = & ( * ((std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_deref ( LvalueRef::bind(&raw const ( * ((std_basic_regex_char__std_regex_traits_char__::__cpp2rust_automaton ( LvalueRef::bind(&raw const ( * re ) ) , ) ).as_ptr() as *const std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ ) ) ) , ) ).as_ptr() as *mut std___cpp2rust_regex_automaton_std_regex_traits_char__ ) ) ;
    object!(
        executor,
        std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::constructor_1(
            first,
            last,
            LvalueRef::bind(automaton),
            flags
        )
    );
    if !(if whole {
        std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::match_(
            LvalueRef::bind(&raw mut executor),
        )
    } else {
        std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::search(
            LvalueRef::bind(&raw mut executor),
        )
    }) {
        std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___::reset(
            LvalueRef::bind(&raw mut (*results)),
            first,
            last,
            0_usize,
        );
        return false;
    }
    std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___::reset(
        LvalueRef::bind(&raw mut (*results)),
        first,
        last,
        (*automaton).subexpressions,
    );
    {
        let mut i: usize = 0_usize;
        'loop_: while (i) < ((*automaton).subexpressions) {
            'for_body: {
                if (*(executor.results).element(i)).matched {
                    let mut match_: std_sub_match_const_char_ptr_ =
                        <std_sub_match_const_char_ptr_>::default();
                    match_.first = next_130(first, (*(executor.results).element(i)).first as isize);
                    match_.second =
                        next_130(first, (*(executor.results).element(i)).second as isize);
                    match_.matched = true;
                    (*((*results).matches_).element(i)) = match_;
                }
            }
            i.prefix_inc();
        }
    }
    if whole {
        (*results).prefix_.first = first;
        (*results).prefix_.second = first;
    } else {
        (*results).prefix_.first = first;
        (*results).prefix_.second = (*((*results).matches_).element(0_usize)).first;
        (*results).prefix_.matched = ((*results).prefix_.first) != ((*results).prefix_.second);
        (*results).suffix_.first = (*((*results).matches_).element(0_usize)).second;
        (*results).suffix_.matched = ((*results).suffix_.first) != ((*results).suffix_.second);
    }
    return true;
}
pub unsafe fn __cpp2rust_regex_run_131(
    mut first: *const i32,
    mut last: *const i32,
    results: LvalueRef<
        std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___,
    >,
    re: LvalueRef<Const<std_basic_regex_wchar_t__std_regex_traits_wchar_t__>>,
    mut flags: std_regex_constants_match_flag_type,
    mut whole: bool,
) -> bool {
    let results =  results.as_ptr() as *mut std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___  ;
    let re = re.as_ptr() as *const std_basic_regex_wchar_t__std_regex_traits_wchar_t__;
    if {
        let _p: *const std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___ =
            (std_basic_regex_wchar_t__std_regex_traits_wchar_t__::__cpp2rust_automaton(
                LvalueRef::bind(&raw const (*re)),
            ))
            .as_ptr()
                as *const std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___;
        operator_eq_34(LvalueRef::bind(_p), std::ptr::null_mut())
    } {
        return false;
    }
    let automaton : *const std___cpp2rust_regex_automaton_std_regex_traits_wchar_t__ = & ( * ((std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___ :: operator_deref ( LvalueRef::bind(&raw const ( * ((std_basic_regex_wchar_t__std_regex_traits_wchar_t__::__cpp2rust_automaton ( LvalueRef::bind(&raw const ( * re ) ) , ) ).as_ptr() as *const std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_wchar_t___ ) ) ) , ) ).as_ptr() as *mut std___cpp2rust_regex_automaton_std_regex_traits_wchar_t__ ) ) ;
    object!(
        executor,
        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::constructor_1(
            first,
            last,
            LvalueRef::bind(automaton),
            flags
        )
    );
    if !(if whole {
        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::match_(
            LvalueRef::bind(&raw mut executor),
        )
    } else {
        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::search(
            LvalueRef::bind(&raw mut executor),
        )
    }) {
        std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___::reset ( LvalueRef::bind(&raw mut ( * results ) ) , first , last , 0_usize , ) ;
        return false;
    }
    std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___::reset(
        LvalueRef::bind(&raw mut (*results)),
        first,
        last,
        (*automaton).subexpressions,
    );
    {
        let mut i: usize = 0_usize;
        'loop_: while (i) < ((*automaton).subexpressions) {
            'for_body: {
                if (*(executor.results).element(i)).matched {
                    let mut match_: std_sub_match_const_wchar_t_ptr_ =
                        <std_sub_match_const_wchar_t_ptr_>::default();
                    match_.first = next_132(first, (*(executor.results).element(i)).first as isize);
                    match_.second =
                        next_132(first, (*(executor.results).element(i)).second as isize);
                    match_.matched = true;
                    (*((*results).matches_).element(i)) = match_;
                }
            }
            i.prefix_inc();
        }
    }
    if whole {
        (*results).prefix_.first = first;
        (*results).prefix_.second = first;
    } else {
        (*results).prefix_.first = first;
        (*results).prefix_.second = (*((*results).matches_).element(0_usize)).first;
        (*results).prefix_.matched = ((*results).prefix_.first) != ((*results).prefix_.second);
        (*results).suffix_.first = (*((*results).matches_).element(0_usize)).second;
        (*results).suffix_.matched = ((*results).suffix_.first) != ((*results).suffix_.second);
    }
    return true;
}
pub unsafe fn __cpp2rust_regex_run_133(
    first: ParameterObject<RandomAccessIterator<libc::c_char>>,
    last: ParameterObject<RandomAccessIterator<libc::c_char>>,
    results: LvalueRef<std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____ >,
    re: LvalueRef<Const<std_basic_regex_char__std_regex_traits_char__>>,
    mut flags: std_regex_constants_match_flag_type,
    mut whole: bool,
) -> bool {
    let first = first.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
    let last = last.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
    let results =  results.as_ptr() as *mut std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____  ;
    let re = re.as_ptr() as *const std_basic_regex_char__std_regex_traits_char__;
    if {
        let _p: *const std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ =
            (std_basic_regex_char__std_regex_traits_char__::__cpp2rust_automaton(LvalueRef::bind(
                &raw const (*re),
            )))
            .as_ptr()
                as *const std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___;
        operator_eq_33(LvalueRef::bind(_p), std::ptr::null_mut())
    } {
        return false;
    }
    let automaton : *const std___cpp2rust_regex_automaton_std_regex_traits_char__ = & ( * ((std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ :: operator_deref ( LvalueRef::bind(&raw const ( * ((std_basic_regex_char__std_regex_traits_char__::__cpp2rust_automaton ( LvalueRef::bind(&raw const ( * re ) ) , ) ).as_ptr() as *const std_shared_ptr_std___cpp2rust_regex_automaton_std_regex_traits_char___ ) ) ) , ) ).as_ptr() as *mut std___cpp2rust_regex_automaton_std_regex_traits_char__ ) ) ;
    object!(executor,  std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__  , |executor| { temporary!(__tmp_87: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());temporary!(__tmp_88: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::constructor_1(executor, ParameterObject::bind(temporary!(__tmp_87, Constructor::construct( &raw mut __tmp_87 , ((first ).bind_lvalue_const(),)) )) , ParameterObject::bind(temporary!(__tmp_88, Constructor::construct( &raw mut __tmp_88 , ((last ).bind_lvalue_const(),)) )) , LvalueRef::bind(automaton ), flags )  });
    if !(if whole {
        std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::match_ ( LvalueRef::bind(&raw mut executor ) , )
    } else {
        std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::search ( LvalueRef::bind(&raw mut executor ) , )
    }) {
        {
            temporary!(__tmp_89: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_90: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_89,
                    Constructor::construct(&raw mut __tmp_89, ((first).bind_lvalue_const(),))
                );
                temporary!(
                    __tmp_90,
                    Constructor::construct(&raw mut __tmp_90, ((last).bind_lvalue_const(),))
                );
                std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____::reset ( LvalueRef::bind(&raw mut ( * results ) ) , ParameterObject::bind(& mut __tmp_89) , ParameterObject::bind(& mut __tmp_90) , 0_usize , )
            }
        };
        return false;
    }
    {
        temporary!(__tmp_91: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_92: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_91,
                Constructor::construct(&raw mut __tmp_91, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_92,
                Constructor::construct(&raw mut __tmp_92, ((last).bind_lvalue_const(),))
            );
            std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____::reset ( LvalueRef::bind(&raw mut ( * results ) ) , ParameterObject::bind(& mut __tmp_91) , ParameterObject::bind(& mut __tmp_92) , ( * automaton ) . subexpressions , )
        }
    };
    {
        let mut i: usize = 0_usize;
        'loop_: while (i) < ((*automaton).subexpressions) {
            'for_body: {
                if (*(executor.results).element(i)).matched {
                    object!(match_, std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___::constructor_1());
                    {
                        temporary!(__tmp_94: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
                        temporary!(__tmp_93: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
                        MoveAssignable::move_assign(
                            (&mut match_.first).bind_lvalue(),
                            (temporary!(__tmp_93, {
                                temporary!(
                                    __tmp_94,
                                    Constructor::construct(
                                        &raw mut __tmp_94,
                                        ((first).bind_lvalue_const(),)
                                    )
                                );
                                next_134(
                                    &raw mut __tmp_93,
                                    ParameterObject::bind(&mut __tmp_94),
                                    (*(executor.results).element(i)).first as isize,
                                )
                            }))
                            .bind_rvalue(),
                        )
                        .as_ptr()
                    };
                    {
                        temporary!(__tmp_96: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
                        temporary!(__tmp_95: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
                        MoveAssignable::move_assign(
                            (&mut match_.second).bind_lvalue(),
                            (temporary!(__tmp_95, {
                                temporary!(
                                    __tmp_96,
                                    Constructor::construct(
                                        &raw mut __tmp_96,
                                        ((first).bind_lvalue_const(),)
                                    )
                                );
                                next_134(
                                    &raw mut __tmp_95,
                                    ParameterObject::bind(&mut __tmp_96),
                                    (*(executor.results).element(i)).second as isize,
                                )
                            }))
                            .bind_rvalue(),
                        )
                        .as_ptr()
                    };
                    match_.matched = true;
                    (*((*results).matches_).element(i)) = (match_).clone();
                }
            }
            i.prefix_inc();
        }
    }
    if whole {
        CopyAssignable::copy_assign(
            (&mut (*results).prefix_.first).bind_lvalue(),
            (first).bind_lvalue_const(),
        )
        .as_ptr();
        CopyAssignable::copy_assign(
            (&mut (*results).prefix_.second).bind_lvalue(),
            (first).bind_lvalue_const(),
        )
        .as_ptr();
    } else {
        CopyAssignable::copy_assign(
            (&mut (*results).prefix_.first).bind_lvalue(),
            (first).bind_lvalue_const(),
        )
        .as_ptr();
        CopyAssignable::copy_assign(
            (&mut (*results).prefix_.second).bind_lvalue(),
            (&mut (*((*results).matches_).element(0_usize)).first).bind_lvalue_const(),
        )
        .as_ptr();
        (*results).prefix_.matched = NotEqualComparable::is_not_equal(
            (&mut (*results).prefix_.first).bind_lvalue_const(),
            (&mut (*results).prefix_.second).bind_lvalue_const(),
        );
        CopyAssignable::copy_assign(
            (&mut (*results).suffix_.first).bind_lvalue(),
            (&mut (*((*results).matches_).element(0_usize)).second).bind_lvalue_const(),
        )
        .as_ptr();
        (*results).suffix_.matched = NotEqualComparable::is_not_equal(
            (&mut (*results).suffix_.first).bind_lvalue_const(),
            (&mut (*results).suffix_.second).bind_lvalue_const(),
        );
    }
    return true;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___ {
    ready_: bool,
    begin_: *const libc::c_char,
    matches_: CxxVector<std_sub_match_const_char_ptr_>,
    prefix_: std_sub_match_const_char_ptr_,
    suffix_: std_sub_match_const_char_ptr_,
    unmatched_: std_sub_match_const_char_ptr_,
}
impl std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___ {
    pub unsafe fn operator_index(
        this: LvalueRef<Const<Self>>,
        mut i: usize,
    ) -> LvalueRef<Const<std_sub_match_const_char_ptr_>> {
        let this =  this.as_ptr() as *const std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___  ;
        return LvalueRef::bind(if (i) < (((*this).matches_).size()) {
            &(*((*this).matches_).element(i)) as *const std_sub_match_const_char_ptr_
        } else {
            &(*this).unmatched_ as *const std_sub_match_const_char_ptr_
        });
    }
    unsafe fn reset(
        this: LvalueRef<Self>,
        mut first: *const libc::c_char,
        mut last: *const libc::c_char,
        mut count: usize,
    ) {
        let this = this.as_ptr()
            as *mut std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___;
        (*this).ready_ = true;
        (*this).begin_ = first;
        (*this).unmatched_.first = last;
        (*this).unmatched_.second = last;
        (*this).unmatched_.matched = false;
        CxxVector::assign_fill(
            (&mut (*this).matches_).bind_lvalue(),
            count,
            (&mut (*this).unmatched_).bind_lvalue_const(),
        );
        (*this).prefix_ = (*this).unmatched_;
        (*this).suffix_ = (*this).unmatched_;
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<
            std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___,
        >,
    ) {
        let _a0 = _a0.as_ptr()
            as *mut std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___;
        (&raw mut (*this).ready_).write((*_a0).ready_);
        (&raw mut (*this).begin_).write((*_a0).begin_);
        Constructor::construct(
            &raw mut (*this).matches_,
            ((&mut (*_a0).matches_).bind_rvalue(),),
        );
        (&raw mut (*this).prefix_).write((*_a0).prefix_);
        (&raw mut (*this).suffix_).write((*_a0).suffix_);
        (&raw mut (*this).unmatched_).write((*_a0).unmatched_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___ {
    ready_: bool,
    begin_: *const i32,
    matches_: CxxVector<std_sub_match_const_wchar_t_ptr_>,
    prefix_: std_sub_match_const_wchar_t_ptr_,
    suffix_: std_sub_match_const_wchar_t_ptr_,
    unmatched_: std_sub_match_const_wchar_t_ptr_,
}
impl std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___ {
    pub unsafe fn operator_index(
        this: LvalueRef<Const<Self>>,
        mut i: usize,
    ) -> LvalueRef<Const<std_sub_match_const_wchar_t_ptr_>> {
        let this =  this.as_ptr() as *const std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___  ;
        return LvalueRef::bind(if (i) < (((*this).matches_).size()) {
            &(*((*this).matches_).element(i)) as *const std_sub_match_const_wchar_t_ptr_
        } else {
            &(*this).unmatched_ as *const std_sub_match_const_wchar_t_ptr_
        });
    }
    unsafe fn reset(
        this: LvalueRef<Self>,
        mut first: *const i32,
        mut last: *const i32,
        mut count: usize,
    ) {
        let this =  this.as_ptr() as *mut std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___  ;
        (*this).ready_ = true;
        (*this).begin_ = first;
        (*this).unmatched_.first = last;
        (*this).unmatched_.second = last;
        (*this).unmatched_.matched = false;
        CxxVector::assign_fill(
            (&mut (*this).matches_).bind_lvalue(),
            count,
            (&mut (*this).unmatched_).bind_lvalue_const(),
        );
        (*this).prefix_ = (*this).unmatched_;
        (*this).suffix_ = (*this).unmatched_;
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: RvalueRef<
            std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___,
        >,
    ) {
        let _a0 =  _a0.as_ptr() as *mut std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___  ;
        (&raw mut (*this).ready_).write((*_a0).ready_);
        (&raw mut (*this).begin_).write((*_a0).begin_);
        Constructor::construct(
            &raw mut (*this).matches_,
            ((&mut (*_a0).matches_).bind_rvalue(),),
        );
        (&raw mut (*this).prefix_).write((*_a0).prefix_);
        (&raw mut (*this).suffix_).write((*_a0).suffix_);
        (&raw mut (*this).unmatched_).write((*_a0).unmatched_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____
{
    ready_: bool,
    begin_: RandomAccessIterator<libc::c_char>,
    matches_: CxxVector<
        std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
    >,
    prefix_: std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
    suffix_: std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
    unmatched_: std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
}
impl std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____ { pub unsafe fn operator_index ( this: LvalueRef<Const<Self>> , mut i : usize , ) -> LvalueRef<Const<std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___ >> { let this =  this.as_ptr() as *const std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____  ; return LvalueRef ::bind ( if   ( i ) < ( (( * this ) . matches_ ).size() )   {   & (*(( * this ) . matches_ ).element( i  )) as *const std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___   } else {   & ( * this ) . unmatched_ as *const std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___   } ) ;
} unsafe fn reset ( this: LvalueRef<Self> , first : ParameterObject<RandomAccessIterator<libc::c_char> > , last : ParameterObject<RandomAccessIterator<libc::c_char> > , mut count : usize , ) { let first =  first.as_ptr() as *mut RandomAccessIterator<libc::c_char>  ; let last =  last.as_ptr() as *mut RandomAccessIterator<libc::c_char>  ; let this =  this.as_ptr() as *mut std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____  ; ( * this ) . ready_ = true ;
CopyAssignable::copy_assign((& mut ( * this ) . begin_ ).bind_lvalue(), (first ).bind_lvalue_const()).as_ptr() ;
CopyAssignable::copy_assign((& mut ( * this ) . unmatched_ . first ).bind_lvalue(), (last ).bind_lvalue_const()).as_ptr() ;
CopyAssignable::copy_assign((& mut ( * this ) . unmatched_ . second ).bind_lvalue(), (last ).bind_lvalue_const()).as_ptr() ;
( * this ) . unmatched_ . matched = false ;
CxxVector::assign_fill((& mut ( * this ) . matches_ ).bind_lvalue(),  count  , (& mut ( * this ) . unmatched_ ).bind_lvalue_const()) ;
( * this ) . prefix_ = (( * this ) . unmatched_ ).clone() ;
( * this ) . suffix_ = (( * this ) . unmatched_ ).clone() ;
} pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____ >, ) { let _a0 =  _a0.as_ptr() as *mut std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____  ; (&raw mut (*this).ready_).write(( * _a0 ) . ready_ ); Constructor::construct( &raw mut (*this).begin_ , ((& mut ( * _a0 ) . begin_ ).bind_rvalue(),)) ;
Constructor::construct( &raw mut (*this).matches_ , ((& mut ( * _a0 ) . matches_ ).bind_rvalue(),)) ;
(&raw mut (*this).prefix_).write(( * _a0 ) . prefix_ .clone() ); (&raw mut (*this).suffix_).write(( * _a0 ) . suffix_ .clone() ); (&raw mut (*this).unmatched_).write(( * _a0 ) . unmatched_ .clone() ); } }
pub type std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind = i32;
pub const std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind_repeat: std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind = 0;
pub const std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind_lazy_repeat: std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind = 1;
pub const std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind_restore_repeat: std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind = 2;
pub const std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind_alternative: std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind = 3;
pub const std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind_merge:
    std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind = 4;
pub const std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind_subexpr_begin: std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind = 5;
pub const std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind_subexpr_end: std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind = 6;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture {
    pub first: i64,
    pub second: i64,
    pub matched: bool,
}
impl std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture {
                first: 0_i64,
                second: 0_i64,
                matched: false,
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame {
    pub kind: std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind,
    pub id: i64,
    pub current: i64,
    pub position: i64,
    pub count: i32,
    pub flag: bool,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, CopyAssignable, MoveAssignable)]
pub struct std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__ {
    pub results:
        CxxVector<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture>,
    automaton_: *const std___cpp2rust_regex_automaton_std_regex_traits_char__,
    first_: *const libc::c_char,
    text_: Vec<libc::c_char>,
    begin_: i64,
    end_: i64,
    current_: i64,
    captures_:
        CxxVector<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture>,
    flags_: std_regex_constants_match_flag_type,
    whole_: bool,
    found_: bool,
    longest_: i64,
    repeat_position_: CxxVector<i64>,
    repeat_count_: CxxVector<i32>,
    frames_: CxxVector<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame>,
}
impl std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut first: *const libc::c_char,
        mut last: *const libc::c_char,
        automaton: LvalueRef<Const<std___cpp2rust_regex_automaton_std_regex_traits_char__>>,
        mut flags: std_regex_constants_match_flag_type,
    ) {
        let automaton =
            automaton.as_ptr() as *const std___cpp2rust_regex_automaton_std_regex_traits_char__;
        Constructor::construct(&raw mut (*this).results, ((*automaton).subexpressions,));
        (&raw mut (*this).automaton_).write(automaton);
        (&raw mut (*this).first_).write(first);
        (&raw mut (*this).text_).write(vec![0]);
        (&raw mut (*this).begin_).write(0_i64);
        (&raw mut (*this).end_).write(distance_135(first, last) as i64);
        (&raw mut (*this).current_).write(0_i64);
        Constructor::construct(&raw mut (*this).captures_, ((*automaton).subexpressions,));
        (&raw mut (*this).flags_).write(flags);
        (&raw mut (*this).whole_).write(false);
        (&raw mut (*this).found_).write(false);
        (&raw mut (*this).longest_).write(-1_i32 as i64);
        Constructor::construct(
            &raw mut (*this).repeat_position_,
            (((*automaton).states).size(),),
        );
        Constructor::construct(
            &raw mut (*this).repeat_count_,
            (((*automaton).states).size(),),
        );
        Constructor::construct(&raw mut (*this).frames_, ());
        if (({
            let _a: std_regex_constants_match_flag_type = flags;
            operator_bitand_81(_a, 128 as std_regex_constants_match_flag_type)
        }) as u32)
            != (0_u32)
        {
            {
                let _a: *mut std_regex_constants_match_flag_type = &mut (*this).flags_;
                operator_bitand_assign_84(LvalueRef::bind(_a), {
                    let _a: std_regex_constants_match_flag_type = {
                        let _a: std_regex_constants_match_flag_type =
                            1 as std_regex_constants_match_flag_type;
                        operator_bitor_82(_a, 4 as std_regex_constants_match_flag_type)
                    };
                    operator_bitnot_83(_a)
                })
            };
        }
        std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::load_4(
            LvalueRef::bind(this),
            last,
            RandomAccessIteratorTag,
        );
    }
    pub unsafe fn match_(this: LvalueRef<Self>) -> bool {
        let this = this.as_ptr()
            as *mut std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__;
        (*this).whole_ = true;
        return std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::run(
            LvalueRef::bind(this),
            0_i64,
        );
    }
    pub unsafe fn search(this: LvalueRef<Self>) -> bool {
        let this = this.as_ptr()
            as *mut std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__;
        if std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::run(
            LvalueRef::bind(this),
            0_i64,
        ) {
            return true;
        }
        if (({
            let _a: std_regex_constants_match_flag_type = (*this).flags_;
            operator_bitand_81(_a, 64 as std_regex_constants_match_flag_type)
        }) as u32)
            != (0_u32)
        {
            return false;
        }
        ({
            let _a: *mut std_regex_constants_match_flag_type = &mut (*this).flags_;
            operator_bitor_assign_85(
                LvalueRef::bind(_a),
                128 as std_regex_constants_match_flag_type,
            )
        });
        'loop_: while ((*this).begin_) != ((*this).end_) {
            (*this).begin_.prefix_inc();
            if std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::run(
                LvalueRef::bind(this),
                0_i64,
            ) {
                return true;
            }
        }
        return false;
    }
    unsafe fn load_4(
        this: LvalueRef<Self>,
        mut _a0: *const libc::c_char,
        mut _a1: RandomAccessIteratorTag,
    ) {
        let this = this.as_ptr()
            as *mut std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__;
    }
    unsafe fn at_6(
        this: LvalueRef<Const<Self>>,
        mut position: i64,
        mut _a1: RandomAccessIteratorTag,
    ) -> libc::c_char {
        let this = this.as_ptr()
            as *const std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__;
        return *(*this).first_.offset((position) as isize);
    }
    unsafe fn at_8(this: LvalueRef<Const<Self>>, mut position: i64) -> libc::c_char {
        let this = this.as_ptr()
            as *const std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__;
        return std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::at_6(
            LvalueRef::bind(this),
            position,
            RandomAccessIteratorTag,
        );
    }
    unsafe fn previous(this: LvalueRef<Const<Self>>) -> libc::c_char {
        let this = this.as_ptr()
            as *const std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__;
        if ((*this).current_) > (0_i64) {
            return {
                let _position: i64 = ((*this).current_) - (1_i64);
                std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::at_8(
                    LvalueRef::bind(this),
                    _position,
                )
            };
        }
        let mut it: *const libc::c_char = (*this).first_;
        it.prefix_dec();
        return *it;
    }
    unsafe fn run(this: LvalueRef<Self>, mut start: i64) -> bool {
        let this = this.as_ptr()
            as *mut std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__;
        (*this).current_ = (*this).begin_;
        (*this).found_ = false;
        (*this).longest_ = -1_i32 as i64;
        CopyAssignable::copy_assign(
            (&mut (*this).captures_).bind_lvalue(),
            (&mut (*this).results).bind_lvalue_const(),
        )
        .as_ptr();
        std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::visit(
            LvalueRef::bind(this),
            start,
        );
        return (*this).found_;
    }
    unsafe fn visit(this: LvalueRef<Self>, mut id: i64) {
        let this = this.as_ptr()
            as *mut std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__;
        let base: usize = ((*this).frames_).size();
        'loop_: while true {
            'loop_: while (id) >= (0_i64) {
                id = std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::step(
                    LvalueRef::bind(this),
                    id,
                );
            }
            if (((*this).frames_).size()) == (base) {
                return;
            }
            let last: std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame =
                *((*this).frames_).back();
            CxxVector::pop_back((&mut (*this).frames_).bind_lvalue());
            (*this).current_ = last.current;
            id = std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::resume(
                LvalueRef::bind(this),
                LvalueRef::bind(&last),
            );
        }
    }
    unsafe fn push(
        this: LvalueRef<Self>,
        mut kind: std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind,
        mut id: i64,
        mut position: i64,
        mut count: i32,
        mut flag: bool,
    ) {
        let this = this.as_ptr()
            as *mut std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__;
        let mut f: std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame =
            <std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame>::default(
            );
        f.kind = kind;
        f.id = id;
        f.current = (*this).current_;
        f.position = position;
        f.count = count;
        f.flag = flag;
        CxxVector::push_back((&mut (*this).frames_).bind_lvalue(), f);
    }
    unsafe fn step(this: LvalueRef<Self>, mut id: i64) -> i64 {
        let this = this.as_ptr()
            as *mut std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__;
        let state: std___cpp2rust_regex_state =
            *((*(*this).automaton_).states).element(id as usize);
        'switch: {
            match { state.opcode } {
                __v if __v == std___cpp2rust_regex_opcode_match => {
                    if (((*this).current_) == ((*this).end_))
                        || (!({
                            let __object =
                                &raw const (*((*(*this).automaton_).matchers).element(state.index));
                            let _c: libc::c_char = {
                                let _position: i64 = (*this).current_;
                                std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::at_8 ( LvalueRef::bind(( this ) .cast_const() ) , _position , )
                            };
                            let _traits: *const std_regex_traits_char_ =
                                &(*(*this).automaton_).traits;
                            std___cpp2rust_regex_matcher_std_regex_traits_char__::matches(
                                LvalueRef::bind(__object),
                                _c,
                                LvalueRef::bind(_traits),
                            )
                        }))
                    {
                        return -1_i32 as i64;
                    }
                    (*this).current_.prefix_inc();
                    return state.next;
                }
                __v if __v == std___cpp2rust_regex_opcode_repeat => {
                    if state.negated {
                        std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::push ( LvalueRef::bind(this ) , std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind_lazy_repeat , id , 0_i64 , 0 , false , ) ;
                        return state.next;
                    }
                    return if std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::may_repeat ( LvalueRef::bind(this ) , id , std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind_repeat , ) { state . alt } else { state . next } ;
                }
                __v if __v == std___cpp2rust_regex_opcode_alternative => {
                    std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::push ( LvalueRef::bind(this ) , std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind_alternative , id , 0_i64 , 0 , false , ) ;
                    return state.alt;
                }
                __v if __v == std___cpp2rust_regex_opcode_subexpr_begin => {
                    {
                        let __object = this;
                        let _id: i64 = state.index as i64;
                        let _position: i64 = (*((*this).captures_).element(state.index)).first;
                        std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::push ( LvalueRef::bind(__object) , std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind_subexpr_begin , _id , _position , 0 , false , )
                    };
                    (*((*this).captures_).element(state.index)).first = (*this).current_;
                    return state.next;
                }
                __v if __v == std___cpp2rust_regex_opcode_subexpr_end => {
                    {
                        let __object = this;
                        let _id: i64 = state.index as i64;
                        let _position: i64 = (*((*this).captures_).element(state.index)).second;
                        let _flag: bool = (*((*this).captures_).element(state.index)).matched;
                        std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::push ( LvalueRef::bind(__object) , std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind_subexpr_end , _id , _position , 0 , _flag , )
                    };
                    (*((*this).captures_).element(state.index)).second = (*this).current_;
                    (*((*this).captures_).element(state.index)).matched = true;
                    return state.next;
                }
                __v if __v == std___cpp2rust_regex_opcode_line_begin => {
                    return if std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::at_line_begin ( LvalueRef::bind(( this ) .cast_const() ) , ) { state . next } else {   - 1_i32 as i64   } ;
                }
                __v if __v == std___cpp2rust_regex_opcode_line_end => {
                    return if std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::at_line_end ( LvalueRef::bind(( this ) .cast_const() ) , ) { state . next } else {   - 1_i32 as i64   } ;
                }
                __v if __v == std___cpp2rust_regex_opcode_word_boundary => {
                    return if   (   std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::at_word_boundary ( LvalueRef::bind(( this ) .cast_const() ) , ) as i32   ) != (   state . negated as i32   )   { state . next } else {   - 1_i32 as i64   } ;
                }
                __v if __v == std___cpp2rust_regex_opcode_lookahead => {
                    return if   (   std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::look_ahead ( LvalueRef::bind(this ) , state . alt , ) as i32   ) != (   state . negated as i32   )   { state . next } else {   - 1_i32 as i64   } ;
                }
                __v if __v == std___cpp2rust_regex_opcode_backref => {
                    return if {
                        let __object = this;
                        let _group: *const std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture  = & (*(( * this ) . captures_ ).element( state . index  )) ;
                        std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::match_back_reference ( LvalueRef::bind(__object) , LvalueRef ::bind ( _group ) , )
                    } {
                        state.next
                    } else {
                        -1_i32 as i64
                    };
                }
                __v if __v == std___cpp2rust_regex_opcode_accept => {
                    std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::accept(
                        LvalueRef::bind(this),
                    );
                    return -1_i32 as i64;
                }
                _ => {
                    return state.next;
                }
            }
        };
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn resume(
        this: LvalueRef<Self>,
        last: LvalueRef<
            Const<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame>,
        >,
    ) -> i64 {
        let this = this.as_ptr()
            as *mut std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__;
        let last = last.as_ptr()
            as *const std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame;
        'switch: {
            match { ( * last ) . kind  } { __v if __v == std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind_repeat  => { (*(( * this ) . repeat_position_ ).element(   ( * last ) . id as usize    )) = ( * last ) . position ;
(*(( * this ) . repeat_count_ ).element(   ( * last ) . id as usize    )) = ( * last ) . count ;
return if ( * this ) . found_ {   - 1_i32 as i64   } else { (*(( * ( * this ) . automaton_ ) . states ).element(   ( * last ) . id as usize    )) . next } ;
}, __v if __v == std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind_lazy_repeat  => { return if ( ! ( ( * this ) . found_ ) ) && ( std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::may_repeat ( LvalueRef::bind(this ) , ( * last ) . id , std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind_restore_repeat , ) ) { (*(( * ( * this ) . automaton_ ) . states ).element(   ( * last ) . id as usize    )) . alt } else {   - 1_i32 as i64   } ;
}, __v if __v == std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind_restore_repeat  => { (*(( * this ) . repeat_position_ ).element(   ( * last ) . id as usize    )) = ( * last ) . position ;
(*(( * this ) . repeat_count_ ).element(   ( * last ) . id as usize    )) = ( * last ) . count ;
return   - 1_i32 as i64   ;
}, __v if __v == std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind_alternative  => { if   (   (   { let _a: std_regex_constants_syntax_option_type  = ( * ( * this ) . automaton_ ) . flags ; operator_bitand_71 ( _a ,  16 as std_regex_constants_syntax_option_type   , ) }   ) as u32   ) != ( 0_u32 )   { return if ( * this ) . found_ {   - 1_i32 as i64   } else { (*(( * ( * this ) . automaton_ ) . states ).element(   ( * last ) . id as usize    )) . next } ;
} ( { let _flag: bool  = ( * this ) . found_ ; std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::push ( LvalueRef::bind(this ) , std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind_merge , ( * last ) . id , 0_i64 , 0 , _flag , ) } ) ;
( * this ) . found_ = false ;
return (*(( * ( * this ) . automaton_ ) . states ).element(   ( * last ) . id as usize    )) . next ;
}, __v if __v == std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind_merge  => { ( * this ) . found_ = ( ( * this ) . found_ ) || ( ( * last ) . flag ) ;
return   - 1_i32 as i64   ;
}, __v if __v == std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind_subexpr_begin  => { (*(( * this ) . captures_ ).element(   ( * last ) . id as usize    )) . first = ( * last ) . position ;
return   - 1_i32 as i64   ;
}, _ => { (*(( * this ) . captures_ ).element(   ( * last ) . id as usize    )) . second = ( * last ) . position ;
(*(( * this ) . captures_ ).element(   ( * last ) . id as usize    )) . matched = ( * last ) . flag ;
return   - 1_i32 as i64   ;
}, }
        };
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn may_repeat(
        this: LvalueRef<Self>,
        mut id: i64,
        mut kind: std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame_kind,
    ) -> bool {
        let this = this.as_ptr()
            as *mut std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__;
        let position: i64 = *((*this).repeat_position_).element(id as usize);
        let count: i32 = *((*this).repeat_count_).element(id as usize);
        let moved: bool = ((count) == (0)) || ((position) != ((*this).current_));
        if (!(moved)) && ((count) >= (2)) {
            return false;
        }
        std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::push(
            LvalueRef::bind(this),
            kind,
            id,
            position,
            count,
            false,
        );
        (*((*this).repeat_position_).element(id as usize)) = (*this).current_;
        (*((*this).repeat_count_).element(id as usize)) = if moved { 1 } else { (count) + (1) };
        return true;
    }
    unsafe fn match_back_reference(
        this: LvalueRef<Self>,
        group: LvalueRef<
            Const<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture>,
        >,
    ) -> bool {
        let this = this.as_ptr()
            as *mut std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__;
        let group = group.as_ptr()
            as *const std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture;
        if !((*group).matched) {
            return false;
        }
        let length: i64 = ((*group).second) - ((*group).first);
        if (length) > (((*this).end_) - ((*this).current_)) {
            return false;
        }
        let icase: bool = (({
            let _a: std_regex_constants_syntax_option_type = (*(*this).automaton_).flags;
            operator_bitand_71(_a, 1 as std_regex_constants_syntax_option_type)
        }) as u32)
            != (0_u32);
        {
            let mut i: i64 = 0_i64;
            'loop_: while (i) < (length) {
                'for_body: {
                    let a: libc::c_char =
                        std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::at_8(
                            LvalueRef::bind((this).cast_const()),
                            ((*group).first) + (i),
                        );
                    let b: libc::c_char = {
                        let _position: i64 = ((*this).current_) + (i);
                        std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::at_8(
                            LvalueRef::bind((this).cast_const()),
                            _position,
                        )
                    };
                    if if icase {
                        (std_regex_traits_char_::translate_nocase(
                            LvalueRef::bind(&raw const (*(*this).automaton_).traits),
                            a,
                        ) as i32)
                            != (std_regex_traits_char_::translate_nocase(
                                LvalueRef::bind(&raw const (*(*this).automaton_).traits),
                                b,
                            ) as i32)
                    } else {
                        (a as i32) != (b as i32)
                    } {
                        return false;
                    }
                }
                i.prefix_inc();
            }
        }
        (*this).current_ += length;
        return true;
    }
    unsafe fn accept(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__;
        if (((*this).whole_) && (((*this).current_) != ((*this).end_)))
            || ((((*this).current_) == ((*this).begin_))
                && ((({
                    let _a: std_regex_constants_match_flag_type = (*this).flags_;
                    operator_bitand_81(_a, 32 as std_regex_constants_match_flag_type)
                }) as u32)
                    != (0_u32)))
        {
            return;
        }
        (*this).found_ = true;
        if (({
            let _a: std_regex_constants_syntax_option_type = (*(*this).automaton_).flags;
            operator_bitand_71(_a, 16 as std_regex_constants_syntax_option_type)
        }) as u32)
            != (0_u32)
        {
            CopyAssignable::copy_assign(
                (&mut (*this).results).bind_lvalue(),
                (&mut (*this).captures_).bind_lvalue_const(),
            )
            .as_ptr();
        } else if ((*this).longest_) < ((*this).current_) {
            (*this).longest_ = (*this).current_;
            CopyAssignable::copy_assign(
                (&mut (*this).results).bind_lvalue(),
                (&mut (*this).captures_).bind_lvalue_const(),
            )
            .as_ptr();
        }
    }
    unsafe fn look_ahead(this: LvalueRef<Self>, mut start: i64) -> bool {
        let this = this.as_ptr()
            as *mut std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__;
        object!(
            results_before,
            CxxVector<
                std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture,
            >,
            |results_before| Constructor::construct(
                results_before,
                ((&mut (*this).results).bind_lvalue_const(),)
            )
        );
        object!(
            captures_before,
            CxxVector<
                std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture,
            >,
            |captures_before| Constructor::construct(
                captures_before,
                ((&mut (*this).captures_).bind_lvalue_const(),)
            )
        );
        object!(repeat_position, CxxVector<i64>, |repeat_position| {
            Constructor::construct(repeat_position, (((*this).repeat_position_).size(),))
        });
        object!(repeat_count, CxxVector<i32>, |repeat_count| {
            Constructor::construct(repeat_count, (((*this).repeat_count_).size(),))
        });
        object!(
            repeat_position_before,
            CxxVector<i64>,
            |repeat_position_before| Constructor::construct(
                repeat_position_before,
                ((&mut (*this).repeat_position_).bind_lvalue_const(),)
            )
        );
        object!(repeat_count_before, CxxVector<i32>, |repeat_count_before| {
            Constructor::construct(
                repeat_count_before,
                ((&mut (*this).repeat_count_).bind_lvalue_const(),),
            )
        });
        let begin: i64 = (*this).begin_;
        let current: i64 = (*this).current_;
        let longest: i64 = (*this).longest_;
        let whole: bool = (*this).whole_;
        let found: bool = (*this).found_;
        (*this).begin_ = (*this).current_;
        (*this).whole_ = false;
        CopyAssignable::copy_assign(
            (&mut (*this).results).bind_lvalue(),
            (&mut (*this).captures_).bind_lvalue_const(),
        )
        .as_ptr();
        CopyAssignable::copy_assign(
            (&mut (*this).repeat_position_).bind_lvalue(),
            (&repeat_position).bind_lvalue_const(),
        )
        .as_ptr();
        CopyAssignable::copy_assign(
            (&mut (*this).repeat_count_).bind_lvalue(),
            (&repeat_count).bind_lvalue_const(),
        )
        .as_ptr();
        let matches: bool =
            std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::run(
                LvalueRef::bind(this),
                start,
            );
        CopyAssignable::copy_assign(
            (&mut (*this).captures_).bind_lvalue(),
            (&captures_before).bind_lvalue_const(),
        )
        .as_ptr();
        if matches {
            {
                let mut i: usize = 0_usize;
                'loop_: while (i) < (((*this).results).size()) {
                    'for_body: {
                        if (*((*this).results).element(i)).matched {
                            (*((*this).captures_).element(i)) = *((*this).results).element(i);
                        }
                    }
                    i.prefix_inc();
                }
            }
        }
        CopyAssignable::copy_assign(
            (&mut (*this).results).bind_lvalue(),
            (&results_before).bind_lvalue_const(),
        )
        .as_ptr();
        CopyAssignable::copy_assign(
            (&mut (*this).repeat_position_).bind_lvalue(),
            (&repeat_position_before).bind_lvalue_const(),
        )
        .as_ptr();
        CopyAssignable::copy_assign(
            (&mut (*this).repeat_count_).bind_lvalue(),
            (&repeat_count_before).bind_lvalue_const(),
        )
        .as_ptr();
        (*this).begin_ = begin;
        (*this).current_ = current;
        (*this).longest_ = longest;
        (*this).whole_ = whole;
        (*this).found_ = found;
        return matches;
    }
    unsafe fn is_multiline(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr()
            as *const std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__;
        return ((({
            let _a: std_regex_constants_syntax_option_type = (*(*this).automaton_).flags;
            operator_bitand_71(_a, 16 as std_regex_constants_syntax_option_type)
        }) as u32)
            != (0_u32))
            && ((({
                let _a: std_regex_constants_syntax_option_type = (*(*this).automaton_).flags;
                operator_bitand_71(_a, 2048 as std_regex_constants_syntax_option_type)
            }) as u32)
                != (0_u32));
    }
    unsafe fn ends_line(mut c: libc::c_char) -> bool {
        return ((c as i32) == (('\n' as libc::c_char) as i32))
            || ((c as i32) == (('\r' as libc::c_char) as i32));
    }
    unsafe fn at_line_begin(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr()
            as *const std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__;
        if ((*this).current_) == ((*this).begin_) {
            if (({
                let _a: std_regex_constants_match_flag_type = (*this).flags_;
                operator_bitand_81(_a, 1 as std_regex_constants_match_flag_type)
            }) as u32)
                != (0_u32)
            {
                return false;
            }
            if (({
                let _a: std_regex_constants_match_flag_type = (*this).flags_;
                operator_bitand_81(_a, 128 as std_regex_constants_match_flag_type)
            }) as u32)
                == (0_u32)
            {
                return true;
            }
        }
        return (std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::is_multiline(
            LvalueRef::bind(this),
        ))
            && (std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::ends_line(
                std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::previous(
                    LvalueRef::bind(this),
                ),
            ));
    }
    unsafe fn at_line_end(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr()
            as *const std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__;
        if ((*this).current_) == ((*this).end_) {
            return (({
                let _a: std_regex_constants_match_flag_type = (*this).flags_;
                operator_bitand_81(_a, 2 as std_regex_constants_match_flag_type)
            }) as u32)
                == (0_u32);
        }
        return (std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::is_multiline(
            LvalueRef::bind(this),
        ))
            && (std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::ends_line(
                {
                    let _position: i64 = (*this).current_;
                    std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::at_8(
                        LvalueRef::bind(this),
                        _position,
                    )
                },
            ));
    }
    unsafe fn is_word(this: LvalueRef<Const<Self>>, mut c: libc::c_char) -> bool {
        let this = this.as_ptr()
            as *const std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__;
        let name: [libc::c_char; 1] = [('w' as libc::c_char) as libc::c_char];
        return {
            let __object = &raw const (*(*this).automaton_).traits;
            let _mask: u32 = {
                let _first: *const libc::c_char = name.as_ptr();
                let _last: *const libc::c_char = name.as_ptr().offset((1) as isize);
                std_regex_traits_char_::lookup_classname_8_const_char_ptr(
                    LvalueRef::bind(&raw const (*(*this).automaton_).traits),
                    _first,
                    _last,
                    false,
                )
            };
            std_regex_traits_char_::isctype(LvalueRef::bind(__object), c, _mask)
        };
    }
    unsafe fn at_word_boundary(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr()
            as *const std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__;
        if ((((*this).current_) == ((*this).begin_))
            && ((({
                let _a: std_regex_constants_match_flag_type = (*this).flags_;
                operator_bitand_81(_a, 4 as std_regex_constants_match_flag_type)
            }) as u32)
                != (0_u32)))
            || ((((*this).current_) == ((*this).end_))
                && ((({
                    let _a: std_regex_constants_match_flag_type = (*this).flags_;
                    operator_bitand_81(_a, 8 as std_regex_constants_match_flag_type)
                }) as u32)
                    != (0_u32)))
        {
            return false;
        }
        let left: bool = ((((*this).current_) != ((*this).begin_))
            || ((({
                let _a: std_regex_constants_match_flag_type = (*this).flags_;
                operator_bitand_81(_a, 128 as std_regex_constants_match_flag_type)
            }) as u32)
                != (0_u32)))
            && ({
                let __object = this;
                let _c: libc::c_char =
                    std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::previous(
                        LvalueRef::bind(this),
                    );
                std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::is_word(
                    LvalueRef::bind(__object),
                    _c,
                )
            });
        let right: bool = (((*this).current_) != ((*this).end_))
            && ({
                let __object = this;
                let _c: libc::c_char = {
                    let _position: i64 = (*this).current_;
                    std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::at_8(
                        LvalueRef::bind(this),
                        _position,
                    )
                };
                std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__::is_word(
                    LvalueRef::bind(__object),
                    _c,
                )
            });
        return (left as i32) != (right as i32);
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__>,
    ) {
        let _a0 = _a0.as_ptr()
            as *mut std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char__;
        Constructor::construct(
            &raw mut (*this).results,
            ((&mut (*_a0).results).bind_rvalue(),),
        );
        (&raw mut (*this).automaton_).write((*_a0).automaton_);
        (&raw mut (*this).first_).write((*_a0).first_);
        (&raw mut (*this).text_).write(std::mem::replace(&mut (*_a0).text_, vec![0]));
        (&raw mut (*this).begin_).write((*_a0).begin_);
        (&raw mut (*this).end_).write((*_a0).end_);
        (&raw mut (*this).current_).write((*_a0).current_);
        Constructor::construct(
            &raw mut (*this).captures_,
            ((&mut (*_a0).captures_).bind_rvalue(),),
        );
        (&raw mut (*this).flags_).write((*_a0).flags_);
        (&raw mut (*this).whole_).write((*_a0).whole_);
        (&raw mut (*this).found_).write((*_a0).found_);
        (&raw mut (*this).longest_).write((*_a0).longest_);
        Constructor::construct(
            &raw mut (*this).repeat_position_,
            ((&mut (*_a0).repeat_position_).bind_rvalue(),),
        );
        Constructor::construct(
            &raw mut (*this).repeat_count_,
            ((&mut (*_a0).repeat_count_).bind_rvalue(),),
        );
        Constructor::construct(
            &raw mut (*this).frames_,
            ((&mut (*_a0).frames_).bind_rvalue(),),
        );
    }
}
pub type std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind =
    i32;
pub const std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind_repeat: std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind = 0;
pub const std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind_lazy_repeat: std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind = 1;
pub const std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind_restore_repeat: std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind = 2;
pub const std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind_alternative: std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind = 3;
pub const std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind_merge: std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind = 4;
pub const std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind_subexpr_begin: std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind = 5;
pub const std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind_subexpr_end: std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind = 6;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture {
    pub first: i64,
    pub second: i64,
    pub matched: bool,
}
impl std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default
    for std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture
{
    fn default() -> Self {
        unsafe {
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture {
                first: 0_i64,
                second: 0_i64,
                matched: false,
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame {
    pub kind:
        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind,
    pub id: i64,
    pub current: i64,
    pub position: i64,
    pub count: i32,
    pub flag: bool,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
pub struct std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__ {
    pub results: CxxVector<
        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
    >,
    automaton_: *const std___cpp2rust_regex_automaton_std_regex_traits_wchar_t__,
    first_: *const i32,
    text_: std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
    begin_: i64,
    end_: i64,
    current_: i64,
    captures_: CxxVector<
        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
    >,
    flags_: std_regex_constants_match_flag_type,
    whole_: bool,
    found_: bool,
    longest_: i64,
    repeat_position_: CxxVector<i64>,
    repeat_count_: CxxVector<i32>,
    frames_: CxxVector<
        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame,
    >,
}
impl std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__ {
    pub unsafe fn constructor_1(
        this: *mut Self,
        mut first: *const i32,
        mut last: *const i32,
        automaton: LvalueRef<Const<std___cpp2rust_regex_automaton_std_regex_traits_wchar_t__>>,
        mut flags: std_regex_constants_match_flag_type,
    ) {
        let automaton =
            automaton.as_ptr() as *const std___cpp2rust_regex_automaton_std_regex_traits_wchar_t__;
        Constructor::construct(&raw mut (*this).results, ((*automaton).subexpressions,));
        (&raw mut (*this).automaton_).write(automaton);
        (&raw mut (*this).first_).write(first);
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1(
            &raw mut (*this).text_,
        );
        (&raw mut (*this).begin_).write(0_i64);
        (&raw mut (*this).end_).write(distance_136(first, last) as i64);
        (&raw mut (*this).current_).write(0_i64);
        Constructor::construct(&raw mut (*this).captures_, ((*automaton).subexpressions,));
        (&raw mut (*this).flags_).write(flags);
        (&raw mut (*this).whole_).write(false);
        (&raw mut (*this).found_).write(false);
        (&raw mut (*this).longest_).write(-1_i32 as i64);
        Constructor::construct(
            &raw mut (*this).repeat_position_,
            (((*automaton).states).size(),),
        );
        Constructor::construct(
            &raw mut (*this).repeat_count_,
            (((*automaton).states).size(),),
        );
        Constructor::construct(&raw mut (*this).frames_, ());
        if (({
            let _a: std_regex_constants_match_flag_type = flags;
            operator_bitand_81(_a, 128 as std_regex_constants_match_flag_type)
        }) as u32)
            != (0_u32)
        {
            {
                let _a: *mut std_regex_constants_match_flag_type = &mut (*this).flags_;
                operator_bitand_assign_84(LvalueRef::bind(_a), {
                    let _a: std_regex_constants_match_flag_type = {
                        let _a: std_regex_constants_match_flag_type =
                            1 as std_regex_constants_match_flag_type;
                        operator_bitor_82(_a, 4 as std_regex_constants_match_flag_type)
                    };
                    operator_bitnot_83(_a)
                })
            };
        }
        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::load_4(
            LvalueRef::bind(this),
            last,
            RandomAccessIteratorTag,
        );
    }
    pub unsafe fn match_(this: LvalueRef<Self>) -> bool {
        let this = this.as_ptr()
            as *mut std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__;
        (*this).whole_ = true;
        return std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::run(
            LvalueRef::bind(this),
            0_i64,
        );
    }
    pub unsafe fn search(this: LvalueRef<Self>) -> bool {
        let this = this.as_ptr()
            as *mut std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__;
        if std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::run(
            LvalueRef::bind(this),
            0_i64,
        ) {
            return true;
        }
        if (({
            let _a: std_regex_constants_match_flag_type = (*this).flags_;
            operator_bitand_81(_a, 64 as std_regex_constants_match_flag_type)
        }) as u32)
            != (0_u32)
        {
            return false;
        }
        ({
            let _a: *mut std_regex_constants_match_flag_type = &mut (*this).flags_;
            operator_bitor_assign_85(
                LvalueRef::bind(_a),
                128 as std_regex_constants_match_flag_type,
            )
        });
        'loop_: while ((*this).begin_) != ((*this).end_) {
            (*this).begin_.prefix_inc();
            if std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::run(
                LvalueRef::bind(this),
                0_i64,
            ) {
                return true;
            }
        }
        return false;
    }
    unsafe fn load_4(this: LvalueRef<Self>, mut _a0: *const i32, mut _a1: RandomAccessIteratorTag) {
        let this = this.as_ptr()
            as *mut std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__;
    }
    unsafe fn at_6(
        this: LvalueRef<Const<Self>>,
        mut position: i64,
        mut _a1: RandomAccessIteratorTag,
    ) -> i32 {
        let this = this.as_ptr()
            as *const std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__;
        return *(*this).first_.offset((position) as isize);
    }
    unsafe fn at_8(this: LvalueRef<Const<Self>>, mut position: i64) -> i32 {
        let this = this.as_ptr()
            as *const std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__;
        return std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::at_6(
            LvalueRef::bind(this),
            position,
            RandomAccessIteratorTag,
        );
    }
    unsafe fn previous(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr()
            as *const std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__;
        if ((*this).current_) > (0_i64) {
            return {
                let _position: i64 = ((*this).current_) - (1_i64);
                std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::at_8(
                    LvalueRef::bind(this),
                    _position,
                )
            };
        }
        let mut it: *const i32 = (*this).first_;
        it.prefix_dec();
        return *it;
    }
    unsafe fn run(this: LvalueRef<Self>, mut start: i64) -> bool {
        let this = this.as_ptr()
            as *mut std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__;
        (*this).current_ = (*this).begin_;
        (*this).found_ = false;
        (*this).longest_ = -1_i32 as i64;
        CopyAssignable::copy_assign(
            (&mut (*this).captures_).bind_lvalue(),
            (&mut (*this).results).bind_lvalue_const(),
        )
        .as_ptr();
        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::visit(
            LvalueRef::bind(this),
            start,
        );
        return (*this).found_;
    }
    unsafe fn visit(this: LvalueRef<Self>, mut id: i64) {
        let this = this.as_ptr()
            as *mut std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__;
        let base: usize = ((*this).frames_).size();
        'loop_: while true {
            'loop_: while (id) >= (0_i64) {
                id = std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::step ( LvalueRef::bind(this ) , id , ) ;
            }
            if (((*this).frames_).size()) == (base) {
                return;
            }
            let last : std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame =  *(( * this ) . frames_ ).back()  ;
            CxxVector::pop_back((&mut (*this).frames_).bind_lvalue());
            (*this).current_ = last.current;
            id =
                std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::resume(
                    LvalueRef::bind(this),
                    LvalueRef::bind(&last),
                );
        }
    }
    unsafe fn push(
        this: LvalueRef<Self>,
        mut kind : std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind,
        mut id: i64,
        mut position: i64,
        mut count: i32,
        mut flag: bool,
    ) {
        let this = this.as_ptr()
            as *mut std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__;
        let mut f : std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame = <std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame >::default() ;
        f.kind = kind;
        f.id = id;
        f.current = (*this).current_;
        f.position = position;
        f.count = count;
        f.flag = flag;
        CxxVector::push_back((&mut (*this).frames_).bind_lvalue(), f);
    }
    unsafe fn step(this: LvalueRef<Self>, mut id: i64) -> i64 {
        let this = this.as_ptr()
            as *mut std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__;
        let state: std___cpp2rust_regex_state =
            *((*(*this).automaton_).states).element(id as usize);
        'switch: {
            match { state.opcode } {
                __v if __v == std___cpp2rust_regex_opcode_match => {
                    if (((*this).current_) == ((*this).end_))
                        || (!({
                            let __object =
                                &raw const (*((*(*this).automaton_).matchers).element(state.index));
                            let _c: i32 = {
                                let _position: i64 = (*this).current_;
                                std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::at_8 ( LvalueRef::bind(( this ) .cast_const() ) , _position , )
                            };
                            let _traits: *const std_regex_traits_wchar_t_ =
                                &(*(*this).automaton_).traits;
                            std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__::matches(
                                LvalueRef::bind(__object),
                                _c,
                                LvalueRef::bind(_traits),
                            )
                        }))
                    {
                        return -1_i32 as i64;
                    }
                    (*this).current_.prefix_inc();
                    return state.next;
                }
                __v if __v == std___cpp2rust_regex_opcode_repeat => {
                    if state.negated {
                        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::push ( LvalueRef::bind(this ) , std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind_lazy_repeat , id , 0_i64 , 0 , false , ) ;
                        return state.next;
                    }
                    return if std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::may_repeat ( LvalueRef::bind(this ) , id , std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind_repeat , ) { state . alt } else { state . next } ;
                }
                __v if __v == std___cpp2rust_regex_opcode_alternative => {
                    std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::push ( LvalueRef::bind(this ) , std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind_alternative , id , 0_i64 , 0 , false , ) ;
                    return state.alt;
                }
                __v if __v == std___cpp2rust_regex_opcode_subexpr_begin => {
                    {
                        let __object = this;
                        let _id: i64 = state.index as i64;
                        let _position: i64 = (*((*this).captures_).element(state.index)).first;
                        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::push ( LvalueRef::bind(__object) , std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind_subexpr_begin , _id , _position , 0 , false , )
                    };
                    (*((*this).captures_).element(state.index)).first = (*this).current_;
                    return state.next;
                }
                __v if __v == std___cpp2rust_regex_opcode_subexpr_end => {
                    {
                        let __object = this;
                        let _id: i64 = state.index as i64;
                        let _position: i64 = (*((*this).captures_).element(state.index)).second;
                        let _flag: bool = (*((*this).captures_).element(state.index)).matched;
                        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::push ( LvalueRef::bind(__object) , std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind_subexpr_end , _id , _position , 0 , _flag , )
                    };
                    (*((*this).captures_).element(state.index)).second = (*this).current_;
                    (*((*this).captures_).element(state.index)).matched = true;
                    return state.next;
                }
                __v if __v == std___cpp2rust_regex_opcode_line_begin => {
                    return if std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::at_line_begin ( LvalueRef::bind(( this ) .cast_const() ) , ) { state . next } else {   - 1_i32 as i64   } ;
                }
                __v if __v == std___cpp2rust_regex_opcode_line_end => {
                    return if std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::at_line_end ( LvalueRef::bind(( this ) .cast_const() ) , ) { state . next } else {   - 1_i32 as i64   } ;
                }
                __v if __v == std___cpp2rust_regex_opcode_word_boundary => {
                    return if   (   std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::at_word_boundary ( LvalueRef::bind(( this ) .cast_const() ) , ) as i32   ) != (   state . negated as i32   )   { state . next } else {   - 1_i32 as i64   } ;
                }
                __v if __v == std___cpp2rust_regex_opcode_lookahead => {
                    return if   (   std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::look_ahead ( LvalueRef::bind(this ) , state . alt , ) as i32   ) != (   state . negated as i32   )   { state . next } else {   - 1_i32 as i64   } ;
                }
                __v if __v == std___cpp2rust_regex_opcode_backref => {
                    return if {
                        let __object = this;
                        let _group: *const std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture  = & (*(( * this ) . captures_ ).element( state . index  )) ;
                        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::match_back_reference ( LvalueRef::bind(__object) , LvalueRef ::bind ( _group ) , )
                    } {
                        state.next
                    } else {
                        -1_i32 as i64
                    };
                }
                __v if __v == std___cpp2rust_regex_opcode_accept => {
                    std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::accept ( LvalueRef::bind(this ) , ) ;
                    return -1_i32 as i64;
                }
                _ => {
                    return state.next;
                }
            }
        };
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn resume(
        this: LvalueRef<Self>,
        last: LvalueRef<
            Const<
                std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame,
            >,
        >,
    ) -> i64 {
        let this = this.as_ptr()
            as *mut std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__;
        let last =  last.as_ptr() as *const std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame  ;
        'switch: {
            match { ( * last ) . kind  } { __v if __v == std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind_repeat  => { (*(( * this ) . repeat_position_ ).element(   ( * last ) . id as usize    )) = ( * last ) . position ;
(*(( * this ) . repeat_count_ ).element(   ( * last ) . id as usize    )) = ( * last ) . count ;
return if ( * this ) . found_ {   - 1_i32 as i64   } else { (*(( * ( * this ) . automaton_ ) . states ).element(   ( * last ) . id as usize    )) . next } ;
}, __v if __v == std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind_lazy_repeat  => { return if ( ! ( ( * this ) . found_ ) ) && ( std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::may_repeat ( LvalueRef::bind(this ) , ( * last ) . id , std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind_restore_repeat , ) ) { (*(( * ( * this ) . automaton_ ) . states ).element(   ( * last ) . id as usize    )) . alt } else {   - 1_i32 as i64   } ;
}, __v if __v == std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind_restore_repeat  => { (*(( * this ) . repeat_position_ ).element(   ( * last ) . id as usize    )) = ( * last ) . position ;
(*(( * this ) . repeat_count_ ).element(   ( * last ) . id as usize    )) = ( * last ) . count ;
return   - 1_i32 as i64   ;
}, __v if __v == std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind_alternative  => { if   (   (   { let _a: std_regex_constants_syntax_option_type  = ( * ( * this ) . automaton_ ) . flags ; operator_bitand_71 ( _a ,  16 as std_regex_constants_syntax_option_type   , ) }   ) as u32   ) != ( 0_u32 )   { return if ( * this ) . found_ {   - 1_i32 as i64   } else { (*(( * ( * this ) . automaton_ ) . states ).element(   ( * last ) . id as usize    )) . next } ;
} ( { let _flag: bool  = ( * this ) . found_ ; std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::push ( LvalueRef::bind(this ) , std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind_merge , ( * last ) . id , 0_i64 , 0 , _flag , ) } ) ;
( * this ) . found_ = false ;
return (*(( * ( * this ) . automaton_ ) . states ).element(   ( * last ) . id as usize    )) . next ;
}, __v if __v == std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind_merge  => { ( * this ) . found_ = ( ( * this ) . found_ ) || ( ( * last ) . flag ) ;
return   - 1_i32 as i64   ;
}, __v if __v == std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind_subexpr_begin  => { (*(( * this ) . captures_ ).element(   ( * last ) . id as usize    )) . first = ( * last ) . position ;
return   - 1_i32 as i64   ;
}, _ => { (*(( * this ) . captures_ ).element(   ( * last ) . id as usize    )) . second = ( * last ) . position ;
(*(( * this ) . captures_ ).element(   ( * last ) . id as usize    )) . matched = ( * last ) . flag ;
return   - 1_i32 as i64   ;
}, }
        };
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn may_repeat(
        this: LvalueRef<Self>,
        mut id: i64,
        mut kind : std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame_kind,
    ) -> bool {
        let this = this.as_ptr()
            as *mut std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__;
        let position: i64 = *((*this).repeat_position_).element(id as usize);
        let count: i32 = *((*this).repeat_count_).element(id as usize);
        let moved: bool = ((count) == (0)) || ((position) != ((*this).current_));
        if (!(moved)) && ((count) >= (2)) {
            return false;
        }
        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::push(
            LvalueRef::bind(this),
            kind,
            id,
            position,
            count,
            false,
        );
        (*((*this).repeat_position_).element(id as usize)) = (*this).current_;
        (*((*this).repeat_count_).element(id as usize)) = if moved { 1 } else { (count) + (1) };
        return true;
    }
    unsafe fn match_back_reference(
        this: LvalueRef<Self>,
        group: LvalueRef<
            Const<
                std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
            >,
        >,
    ) -> bool {
        let this = this.as_ptr()
            as *mut std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__;
        let group =  group.as_ptr() as *const std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture  ;
        if !((*group).matched) {
            return false;
        }
        let length: i64 = ((*group).second) - ((*group).first);
        if (length) > (((*this).end_) - ((*this).current_)) {
            return false;
        }
        let icase: bool = (({
            let _a: std_regex_constants_syntax_option_type = (*(*this).automaton_).flags;
            operator_bitand_71(_a, 1 as std_regex_constants_syntax_option_type)
        }) as u32)
            != (0_u32);
        {
            let mut i: i64 = 0_i64;
            'loop_: while (i) < (length) {
                'for_body: {
                    let a : i32 = std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::at_8 ( LvalueRef::bind(( this ) .cast_const() ) ,   ( ( * group ) . first ) + ( i )   , ) ;
                    let b: i32 = {
                        let _position: i64 = ((*this).current_) + (i);
                        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::at_8 ( LvalueRef::bind(( this ) .cast_const() ) , _position , )
                    };
                    if if icase {
                        (std_regex_traits_wchar_t_::translate_nocase(
                            LvalueRef::bind(&raw const (*(*this).automaton_).traits),
                            a,
                        )) != (std_regex_traits_wchar_t_::translate_nocase(
                            LvalueRef::bind(&raw const (*(*this).automaton_).traits),
                            b,
                        ))
                    } else {
                        (a) != (b)
                    } {
                        return false;
                    }
                }
                i.prefix_inc();
            }
        }
        (*this).current_ += length;
        return true;
    }
    unsafe fn accept(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__;
        if (((*this).whole_) && (((*this).current_) != ((*this).end_)))
            || ((((*this).current_) == ((*this).begin_))
                && ((({
                    let _a: std_regex_constants_match_flag_type = (*this).flags_;
                    operator_bitand_81(_a, 32 as std_regex_constants_match_flag_type)
                }) as u32)
                    != (0_u32)))
        {
            return;
        }
        (*this).found_ = true;
        if (({
            let _a: std_regex_constants_syntax_option_type = (*(*this).automaton_).flags;
            operator_bitand_71(_a, 16 as std_regex_constants_syntax_option_type)
        }) as u32)
            != (0_u32)
        {
            CopyAssignable::copy_assign(
                (&mut (*this).results).bind_lvalue(),
                (&mut (*this).captures_).bind_lvalue_const(),
            )
            .as_ptr();
        } else if ((*this).longest_) < ((*this).current_) {
            (*this).longest_ = (*this).current_;
            CopyAssignable::copy_assign(
                (&mut (*this).results).bind_lvalue(),
                (&mut (*this).captures_).bind_lvalue_const(),
            )
            .as_ptr();
        }
    }
    unsafe fn look_ahead(this: LvalueRef<Self>, mut start: i64) -> bool {
        let this = this.as_ptr()
            as *mut std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__;
        object!(
            results_before,
            CxxVector<
                std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
            >,
            |results_before| Constructor::construct(
                results_before,
                ((&mut (*this).results).bind_lvalue_const(),)
            )
        );
        object!(
            captures_before,
            CxxVector<
                std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
            >,
            |captures_before| Constructor::construct(
                captures_before,
                ((&mut (*this).captures_).bind_lvalue_const(),)
            )
        );
        object!(repeat_position, CxxVector<i64>, |repeat_position| {
            Constructor::construct(repeat_position, (((*this).repeat_position_).size(),))
        });
        object!(repeat_count, CxxVector<i32>, |repeat_count| {
            Constructor::construct(repeat_count, (((*this).repeat_count_).size(),))
        });
        object!(
            repeat_position_before,
            CxxVector<i64>,
            |repeat_position_before| Constructor::construct(
                repeat_position_before,
                ((&mut (*this).repeat_position_).bind_lvalue_const(),)
            )
        );
        object!(repeat_count_before, CxxVector<i32>, |repeat_count_before| {
            Constructor::construct(
                repeat_count_before,
                ((&mut (*this).repeat_count_).bind_lvalue_const(),),
            )
        });
        let begin: i64 = (*this).begin_;
        let current: i64 = (*this).current_;
        let longest: i64 = (*this).longest_;
        let whole: bool = (*this).whole_;
        let found: bool = (*this).found_;
        (*this).begin_ = (*this).current_;
        (*this).whole_ = false;
        CopyAssignable::copy_assign(
            (&mut (*this).results).bind_lvalue(),
            (&mut (*this).captures_).bind_lvalue_const(),
        )
        .as_ptr();
        CopyAssignable::copy_assign(
            (&mut (*this).repeat_position_).bind_lvalue(),
            (&repeat_position).bind_lvalue_const(),
        )
        .as_ptr();
        CopyAssignable::copy_assign(
            (&mut (*this).repeat_count_).bind_lvalue(),
            (&repeat_count).bind_lvalue_const(),
        )
        .as_ptr();
        let matches: bool =
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::run(
                LvalueRef::bind(this),
                start,
            );
        CopyAssignable::copy_assign(
            (&mut (*this).captures_).bind_lvalue(),
            (&captures_before).bind_lvalue_const(),
        )
        .as_ptr();
        if matches {
            {
                let mut i: usize = 0_usize;
                'loop_: while (i) < (((*this).results).size()) {
                    'for_body: {
                        if (*((*this).results).element(i)).matched {
                            (*((*this).captures_).element(i)) = *((*this).results).element(i);
                        }
                    }
                    i.prefix_inc();
                }
            }
        }
        CopyAssignable::copy_assign(
            (&mut (*this).results).bind_lvalue(),
            (&results_before).bind_lvalue_const(),
        )
        .as_ptr();
        CopyAssignable::copy_assign(
            (&mut (*this).repeat_position_).bind_lvalue(),
            (&repeat_position_before).bind_lvalue_const(),
        )
        .as_ptr();
        CopyAssignable::copy_assign(
            (&mut (*this).repeat_count_).bind_lvalue(),
            (&repeat_count_before).bind_lvalue_const(),
        )
        .as_ptr();
        (*this).begin_ = begin;
        (*this).current_ = current;
        (*this).longest_ = longest;
        (*this).whole_ = whole;
        (*this).found_ = found;
        return matches;
    }
    unsafe fn is_multiline(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr()
            as *const std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__;
        return ((({
            let _a: std_regex_constants_syntax_option_type = (*(*this).automaton_).flags;
            operator_bitand_71(_a, 16 as std_regex_constants_syntax_option_type)
        }) as u32)
            != (0_u32))
            && ((({
                let _a: std_regex_constants_syntax_option_type = (*(*this).automaton_).flags;
                operator_bitand_71(_a, 2048 as std_regex_constants_syntax_option_type)
            }) as u32)
                != (0_u32));
    }
    unsafe fn ends_line(mut c: i32) -> bool {
        return ((c) == (('\n' as libc::c_char) as i32))
            || ((c) == (('\r' as libc::c_char) as i32));
    }
    unsafe fn at_line_begin(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr()
            as *const std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__;
        if ((*this).current_) == ((*this).begin_) {
            if (({
                let _a: std_regex_constants_match_flag_type = (*this).flags_;
                operator_bitand_81(_a, 1 as std_regex_constants_match_flag_type)
            }) as u32)
                != (0_u32)
            {
                return false;
            }
            if (({
                let _a: std_regex_constants_match_flag_type = (*this).flags_;
                operator_bitand_81(_a, 128 as std_regex_constants_match_flag_type)
            }) as u32)
                == (0_u32)
            {
                return true;
            }
        }
        return ( std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::is_multiline ( LvalueRef::bind(this ) , ) ) && ( std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::ends_line ( std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::previous ( LvalueRef::bind(this ) , ) , ) ) ;
    }
    unsafe fn at_line_end(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr()
            as *const std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__;
        if ((*this).current_) == ((*this).end_) {
            return (({
                let _a: std_regex_constants_match_flag_type = (*this).flags_;
                operator_bitand_81(_a, 2 as std_regex_constants_match_flag_type)
            }) as u32)
                == (0_u32);
        }
        return ( std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::is_multiline ( LvalueRef::bind(this ) , ) ) && ( std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::ends_line (   { let _position: i64  = ( * this ) . current_ ; std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::at_8 ( LvalueRef::bind(this ) , _position , ) }   , ) ) ;
    }
    unsafe fn is_word(this: LvalueRef<Const<Self>>, mut c: i32) -> bool {
        let this = this.as_ptr()
            as *const std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__;
        let name: [i32; 1] = [('w' as libc::c_char) as i32];
        return {
            let __object = &raw const (*(*this).automaton_).traits;
            let _mask: u32 = {
                let _first: *const i32 = name.as_ptr();
                let _last: *const i32 = name.as_ptr().offset((1) as isize);
                std_regex_traits_wchar_t_::lookup_classname_8_const_wchar_t_ptr(
                    LvalueRef::bind(&raw const (*(*this).automaton_).traits),
                    _first,
                    _last,
                    false,
                )
            };
            std_regex_traits_wchar_t_::isctype(LvalueRef::bind(__object), c, _mask)
        };
    }
    unsafe fn at_word_boundary(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr()
            as *const std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__;
        if ((((*this).current_) == ((*this).begin_))
            && ((({
                let _a: std_regex_constants_match_flag_type = (*this).flags_;
                operator_bitand_81(_a, 4 as std_regex_constants_match_flag_type)
            }) as u32)
                != (0_u32)))
            || ((((*this).current_) == ((*this).end_))
                && ((({
                    let _a: std_regex_constants_match_flag_type = (*this).flags_;
                    operator_bitand_81(_a, 8 as std_regex_constants_match_flag_type)
                }) as u32)
                    != (0_u32)))
        {
            return false;
        }
        let left: bool = ((((*this).current_) != ((*this).begin_))
            || ((({
                let _a: std_regex_constants_match_flag_type = (*this).flags_;
                operator_bitand_81(_a, 128 as std_regex_constants_match_flag_type)
            }) as u32)
                != (0_u32)))
            && ({
                let __object = this;
                let _c: i32  = std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::previous ( LvalueRef::bind(this ) , ) ;
                std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::is_word(
                    LvalueRef::bind(__object),
                    _c,
                )
            });
        let right: bool = (((*this).current_) != ((*this).end_))
            && ({
                let __object = this;
                let _c: i32 = {
                    let _position: i64 = (*this).current_;
                    std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::at_8 ( LvalueRef::bind(this ) , _position , )
                };
                std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__::is_word(
                    LvalueRef::bind(__object),
                    _c,
                )
            });
        return (left as i32) != (right as i32);
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        _a0: LvalueRef<
            Const<std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__>,
        >,
    ) {
        let _a0 = _a0.as_ptr()
            as *const std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__;
        Constructor::construct(
            &raw mut (*this).results,
            ((&(*_a0).results).bind_lvalue_const(),),
        );
        (&raw mut (*this).automaton_).write((*_a0).automaton_);
        (&raw mut (*this).first_).write((*_a0).first_);
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_3(
            &raw mut (*this).text_,
            LvalueRef::bind(&(*_a0).text_),
        );
        (&raw mut (*this).begin_).write((*_a0).begin_);
        (&raw mut (*this).end_).write((*_a0).end_);
        (&raw mut (*this).current_).write((*_a0).current_);
        Constructor::construct(
            &raw mut (*this).captures_,
            ((&(*_a0).captures_).bind_lvalue_const(),),
        );
        (&raw mut (*this).flags_).write((*_a0).flags_);
        (&raw mut (*this).whole_).write((*_a0).whole_);
        (&raw mut (*this).found_).write((*_a0).found_);
        (&raw mut (*this).longest_).write((*_a0).longest_);
        Constructor::construct(
            &raw mut (*this).repeat_position_,
            ((&(*_a0).repeat_position_).bind_lvalue_const(),),
        );
        Constructor::construct(
            &raw mut (*this).repeat_count_,
            ((&(*_a0).repeat_count_).bind_lvalue_const(),),
        );
        Constructor::construct(
            &raw mut (*this).frames_,
            ((&(*_a0).frames_).bind_lvalue_const(),),
        );
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__>,
    ) {
        let _a0 = _a0.as_ptr()
            as *mut std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t__;
        Constructor::construct(
            &raw mut (*this).results,
            ((&mut (*_a0).results).bind_rvalue(),),
        );
        (&raw mut (*this).automaton_).write((*_a0).automaton_);
        (&raw mut (*this).first_).write((*_a0).first_);
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_4(
            &raw mut (*this).text_,
            RvalueRef::bind(&mut (*_a0).text_),
        );
        (&raw mut (*this).begin_).write((*_a0).begin_);
        (&raw mut (*this).end_).write((*_a0).end_);
        (&raw mut (*this).current_).write((*_a0).current_);
        Constructor::construct(
            &raw mut (*this).captures_,
            ((&mut (*_a0).captures_).bind_rvalue(),),
        );
        (&raw mut (*this).flags_).write((*_a0).flags_);
        (&raw mut (*this).whole_).write((*_a0).whole_);
        (&raw mut (*this).found_).write((*_a0).found_);
        (&raw mut (*this).longest_).write((*_a0).longest_);
        Constructor::construct(
            &raw mut (*this).repeat_position_,
            ((&mut (*_a0).repeat_position_).bind_rvalue(),),
        );
        Constructor::construct(
            &raw mut (*this).repeat_count_,
            ((&mut (*_a0).repeat_count_).bind_rvalue(),),
        );
        Constructor::construct(
            &raw mut (*this).frames_,
            ((&mut (*_a0).frames_).bind_rvalue(),),
        );
    }
}
pub type std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind =
    i32;
pub const std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind_repeat: std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind = 0;
pub const std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind_lazy_repeat: std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind = 1;
pub const std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind_restore_repeat: std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind = 2;
pub const std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind_alternative: std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind = 3;
pub const std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind_merge: std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind = 4;
pub const std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind_subexpr_begin: std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind = 5;
pub const std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind_subexpr_end: std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind = 6;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture
{
    pub first: i64,
    pub second: i64,
    pub matched: bool,
}
impl std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } }
impl Default for std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture { fn default() -> Self { unsafe { std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture { first : 0_i64 , second : 0_i64 , matched : false , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame { pub kind : std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind , pub id : i64 , pub current : i64 , pub position : i64 , pub count : i32 , pub flag : bool , }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, CopyAssignable, MoveAssignable)]
pub struct std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__ { pub results : CxxVector<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture> , automaton_ : *const std___cpp2rust_regex_automaton_std_regex_traits_char__ , first_ : RandomAccessIterator<libc::c_char> , text_ : Vec<libc::c_char> , begin_ : i64 , end_ : i64 , current_ : i64 , captures_ : CxxVector<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture> , flags_ : std_regex_constants_match_flag_type , whole_ : bool , found_ : bool , longest_ : i64 , repeat_position_ : CxxVector<i64> , repeat_count_ : CxxVector<i32> , frames_ : CxxVector<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame> , }
impl std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__ { pub unsafe fn constructor_1(this: *mut Self, first: ParameterObject<RandomAccessIterator<libc::c_char> >, last: ParameterObject<RandomAccessIterator<libc::c_char> >, automaton: LvalueRef<Const<std___cpp2rust_regex_automaton_std_regex_traits_char__ >>, mut flags: std_regex_constants_match_flag_type , ) { let first =  first.as_ptr() as *mut RandomAccessIterator<libc::c_char>  ; let last =  last.as_ptr() as *mut RandomAccessIterator<libc::c_char>  ; let automaton =  automaton.as_ptr() as *const std___cpp2rust_regex_automaton_std_regex_traits_char__  ; Constructor::construct( &raw mut (*this).results , ( ( * automaton ) . subexpressions  ,)) ;
(&raw mut (*this).automaton_).write(automaton ); Constructor::construct( &raw mut (*this).first_ , ((first ).bind_lvalue_const(),)) ;
(&raw mut (*this).text_).write(vec![0] ); (&raw mut (*this).begin_).write(0_i64 ); { temporary!(__tmp_97: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());temporary!(__tmp_98: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());(&raw mut (*this).end_).write(  ( { temporary!(__tmp_97, Constructor::construct( &raw mut __tmp_97 , ((first ).bind_lvalue_const(),)) ); temporary!(__tmp_98, Constructor::construct( &raw mut __tmp_98 , ((last ).bind_lvalue_const(),)) ); distance_137 ( ParameterObject::bind(& mut __tmp_97) , ParameterObject::bind(& mut __tmp_98) , ) } ) as i64   ); } (&raw mut (*this).current_).write(0_i64 ); Constructor::construct( &raw mut (*this).captures_ , ( ( * automaton ) . subexpressions  ,)) ;
(&raw mut (*this).flags_).write(flags ); (&raw mut (*this).whole_).write(false ); (&raw mut (*this).found_).write(false ); (&raw mut (*this).longest_).write(  - 1_i32 as i64   ); Constructor::construct( &raw mut (*this).repeat_position_ , ( (( * automaton ) . states ).size()  ,)) ;
Constructor::construct( &raw mut (*this).repeat_count_ , ( (( * automaton ) . states ).size()  ,)) ;
Constructor::construct( &raw mut (*this).frames_ , ()) ;
if   (   (   { let _a: std_regex_constants_match_flag_type  = flags ; operator_bitand_81 ( _a ,  128 as std_regex_constants_match_flag_type   , ) }   ) as u32   ) != ( 0_u32 )   {   { let _a: *mut std_regex_constants_match_flag_type  = & mut ( * this ) . flags_ ; operator_bitand_assign_84 ( LvalueRef ::bind ( _a ) ,   { let _a: std_regex_constants_match_flag_type  =     { let _a: std_regex_constants_match_flag_type  =  1 as std_regex_constants_match_flag_type   ; operator_bitor_82 ( _a ,  4 as std_regex_constants_match_flag_type   , ) }     ; operator_bitnot_83 ( _a , ) }   , ) }   ;
} { temporary!(__tmp_99: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());  { temporary!(__tmp_99, Constructor::construct( &raw mut __tmp_99 , ((last ).bind_lvalue_const(),)) ); std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::load_4 ( LvalueRef::bind(this ) , ParameterObject::bind(& mut __tmp_99) , RandomAccessIteratorTag , ) }   } ;
} pub unsafe fn match_ ( this: LvalueRef<Self> , ) -> bool { let this =  this.as_ptr() as *mut std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__  ; ( * this ) . whole_ = true ;
return std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::run ( LvalueRef::bind(this ) , 0_i64 , ) ;
} pub unsafe fn search ( this: LvalueRef<Self> , ) -> bool { let this =  this.as_ptr() as *mut std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__  ; if std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::run ( LvalueRef::bind(this ) , 0_i64 , ) { return true ;
} if   (   (   { let _a: std_regex_constants_match_flag_type  = ( * this ) . flags_ ; operator_bitand_81 ( _a ,  64 as std_regex_constants_match_flag_type   , ) }   ) as u32   ) != ( 0_u32 )   { return false ;
} ( { let _a: *mut std_regex_constants_match_flag_type  = & mut ( * this ) . flags_ ; operator_bitor_assign_85 ( LvalueRef ::bind ( _a ) ,  128 as std_regex_constants_match_flag_type   , ) } ) ;
'loop_: while   ( ( * this ) . begin_ ) != ( ( * this ) . end_ )   { ( * this ) . begin_ .prefix_inc() ;
if std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::run ( LvalueRef::bind(this ) , 0_i64 , ) { return true ;
} } return false ;
} unsafe fn load_4 ( this: LvalueRef<Self> , _a0 : ParameterObject<RandomAccessIterator<libc::c_char> > , mut _a1 : RandomAccessIteratorTag , ) { let _a0 =  _a0.as_ptr() as *mut RandomAccessIterator<libc::c_char>  ; let this =  this.as_ptr() as *mut std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__  ; } unsafe fn at_6 ( this: LvalueRef<Const<Self>> , mut position : i64 , mut _a1 : RandomAccessIteratorTag , ) -> libc::c_char { let this =  this.as_ptr() as *const std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__  ; return   * Subscripting::subscripting((& ( * this ) . first_ ).bind_lvalue_const(), (&(  position as isize   )).bind_lvalue_const()).as_ptr()   ;
} unsafe fn at_8 ( this: LvalueRef<Const<Self>> , mut position : i64 , ) -> libc::c_char { let this =  this.as_ptr() as *const std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__  ; return std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::at_6 ( LvalueRef::bind(this ) , position , RandomAccessIteratorTag , ) ;
} unsafe fn previous ( this: LvalueRef<Const<Self>> , ) -> libc::c_char { let this =  this.as_ptr() as *const std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__  ; if   ( ( * this ) . current_ ) > ( 0_i64 )   { return   { let _position: i64  =   ( ( * this ) . current_ ) - ( 1_i64 )   ; std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::at_8 ( LvalueRef::bind(this ) , _position , ) }   ;
} object!(it,  RandomAccessIterator<libc::c_char>  , |it| Constructor::construct( it , ((& ( * this ) . first_ ).bind_lvalue_const(),)) ); ;
;
PrefixDecrement::prefix_decrement((& mut it ).bind_lvalue()).as_ptr() ;
return   * ((Indirection::indirection((& mut it ).bind_lvalue_const())).as_ptr() as *const libc::c_char )   ;
} unsafe fn run ( this: LvalueRef<Self> , mut start : i64 , ) -> bool { let this =  this.as_ptr() as *mut std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__  ; ( * this ) . current_ = ( * this ) . begin_ ;
( * this ) . found_ = false ;
( * this ) . longest_ =   - 1_i32 as i64   ;
CopyAssignable::copy_assign((& mut ( * this ) . captures_ ).bind_lvalue(), (& mut ( * this ) . results ).bind_lvalue_const()).as_ptr() ;
std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::visit ( LvalueRef::bind(this ) , start , ) ;
return ( * this ) . found_ ;
} unsafe fn visit ( this: LvalueRef<Self> , mut id : i64 , ) { let this =  this.as_ptr() as *mut std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__  ; let base : usize = (( * this ) . frames_ ).size() ;
;
;
'loop_: while true { 'loop_: while   ( id ) >= ( 0_i64 )   { id = std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::step ( LvalueRef::bind(this ) , id , ) ;
} if   ( (( * this ) . frames_ ).size() ) == ( base )   { ;
return ;
;
} let last : std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame =  *(( * this ) . frames_ ).back()  ;
;
;
CxxVector::pop_back((& mut ( * this ) . frames_ ).bind_lvalue()) ;
( * this ) . current_ = last . current ;
id = std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::resume ( LvalueRef::bind(this ) , LvalueRef ::bind ( & last ) , ) ;
} } unsafe fn push ( this: LvalueRef<Self> , mut kind : std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind , mut id : i64 , mut position : i64 , mut count : i32 , mut flag : bool , ) { let this =  this.as_ptr() as *mut std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__  ; let mut f : std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame = <std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame >::default() ;
;
;
f . kind = kind ;
f . id = id ;
f . current = ( * this ) . current_ ;
f . position = position ;
f . count = count ;
f . flag = flag ;
CxxVector::push_back((& mut ( * this ) . frames_ ).bind_lvalue(),  f  ) ;
} unsafe fn step ( this: LvalueRef<Self> , mut id : i64 , ) -> i64 { let this =  this.as_ptr() as *mut std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__  ; let state : std___cpp2rust_regex_state =  *(( * ( * this ) . automaton_ ) . states ).element(   id as usize    )  ;
;
;
'switch: { match { state . opcode  } { __v if __v == std___cpp2rust_regex_opcode_match  => { if (   ( ( * this ) . current_ ) == ( ( * this ) . end_ )   ) || ( ! (   { let __object = &raw const (*(( * ( * this ) . automaton_ ) . matchers ).element( state . index  )) ; let _c: libc::c_char  =   { let _position: i64  = ( * this ) . current_ ; std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::at_8 ( LvalueRef::bind(( this ) .cast_const() ) , _position , ) }   ; let _traits: *const std_regex_traits_char_  = & ( * ( * this ) . automaton_ ) . traits ; std___cpp2rust_regex_matcher_std_regex_traits_char__::matches ( LvalueRef::bind(__object) , _c , LvalueRef ::bind ( _traits ) , ) }   ) ) { return   - 1_i32 as i64   ;
} ( * this ) . current_ .prefix_inc() ;
return state . next ;
}, __v if __v == std___cpp2rust_regex_opcode_repeat  => { if state . negated { std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::push ( LvalueRef::bind(this ) , std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind_lazy_repeat , id , 0_i64 , 0 , false , ) ;
return state . next ;
} return if std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::may_repeat ( LvalueRef::bind(this ) , id , std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind_repeat , ) { state . alt } else { state . next } ;
}, __v if __v == std___cpp2rust_regex_opcode_alternative  => { std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::push ( LvalueRef::bind(this ) , std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind_alternative , id , 0_i64 , 0 , false , ) ;
return state . alt ;
}, __v if __v == std___cpp2rust_regex_opcode_subexpr_begin  => {   { let __object = this ; let _id: i64  =   state . index as i64   ; let _position: i64  = (*(( * this ) . captures_ ).element( state . index  )) . first ; std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::push ( LvalueRef::bind(__object) , std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind_subexpr_begin , _id , _position , 0 , false , ) }   ;
(*(( * this ) . captures_ ).element( state . index  )) . first = ( * this ) . current_ ;
return state . next ;
}, __v if __v == std___cpp2rust_regex_opcode_subexpr_end  => {   { let __object = this ; let _id: i64  =   state . index as i64   ; let _position: i64  = (*(( * this ) . captures_ ).element( state . index  )) . second ; let _flag: bool  = (*(( * this ) . captures_ ).element( state . index  )) . matched ; std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::push ( LvalueRef::bind(__object) , std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind_subexpr_end , _id , _position , 0 , _flag , ) }   ;
(*(( * this ) . captures_ ).element( state . index  )) . second = ( * this ) . current_ ;
(*(( * this ) . captures_ ).element( state . index  )) . matched = true ;
return state . next ;
}, __v if __v == std___cpp2rust_regex_opcode_line_begin  => { return if std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::at_line_begin ( LvalueRef::bind(( this ) .cast_const() ) , ) { state . next } else {   - 1_i32 as i64   } ;
}, __v if __v == std___cpp2rust_regex_opcode_line_end  => { return if std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::at_line_end ( LvalueRef::bind(( this ) .cast_const() ) , ) { state . next } else {   - 1_i32 as i64   } ;
}, __v if __v == std___cpp2rust_regex_opcode_word_boundary  => { return if   (   std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::at_word_boundary ( LvalueRef::bind(( this ) .cast_const() ) , ) as i32   ) != (   state . negated as i32   )   { state . next } else {   - 1_i32 as i64   } ;
}, __v if __v == std___cpp2rust_regex_opcode_lookahead  => { return if   (   std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::look_ahead ( LvalueRef::bind(this ) , state . alt , ) as i32   ) != (   state . negated as i32   )   { state . next } else {   - 1_i32 as i64   } ;
}, __v if __v == std___cpp2rust_regex_opcode_backref  => { return if   { let __object = this ; let _group: *const std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture  = & (*(( * this ) . captures_ ).element( state . index  )) ; std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::match_back_reference ( LvalueRef::bind(__object) , LvalueRef ::bind ( _group ) , ) }   { state . next } else {   - 1_i32 as i64   } ;
}, __v if __v == std___cpp2rust_regex_opcode_accept  => { std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::accept ( LvalueRef::bind(this ) , ) ;
return   - 1_i32 as i64   ;
}, _ => { return state . next ;
}, } } ;
panic!("ub: non-void function does not return a value") } unsafe fn resume ( this: LvalueRef<Self> , last: LvalueRef<Const<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame >>, ) -> i64 { let this =  this.as_ptr() as *mut std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__  ; let last =  last.as_ptr() as *const std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame  ; 'switch: { match { ( * last ) . kind  } { __v if __v == std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind_repeat  => { (*(( * this ) . repeat_position_ ).element(   ( * last ) . id as usize    )) = ( * last ) . position ;
(*(( * this ) . repeat_count_ ).element(   ( * last ) . id as usize    )) = ( * last ) . count ;
return if ( * this ) . found_ {   - 1_i32 as i64   } else { (*(( * ( * this ) . automaton_ ) . states ).element(   ( * last ) . id as usize    )) . next } ;
}, __v if __v == std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind_lazy_repeat  => { return if ( ! ( ( * this ) . found_ ) ) && ( std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::may_repeat ( LvalueRef::bind(this ) , ( * last ) . id , std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind_restore_repeat , ) ) { (*(( * ( * this ) . automaton_ ) . states ).element(   ( * last ) . id as usize    )) . alt } else {   - 1_i32 as i64   } ;
}, __v if __v == std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind_restore_repeat  => { (*(( * this ) . repeat_position_ ).element(   ( * last ) . id as usize    )) = ( * last ) . position ;
(*(( * this ) . repeat_count_ ).element(   ( * last ) . id as usize    )) = ( * last ) . count ;
return   - 1_i32 as i64   ;
}, __v if __v == std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind_alternative  => { if   (   (   { let _a: std_regex_constants_syntax_option_type  = ( * ( * this ) . automaton_ ) . flags ; operator_bitand_71 ( _a ,  16 as std_regex_constants_syntax_option_type   , ) }   ) as u32   ) != ( 0_u32 )   { return if ( * this ) . found_ {   - 1_i32 as i64   } else { (*(( * ( * this ) . automaton_ ) . states ).element(   ( * last ) . id as usize    )) . next } ;
} ( { let _flag: bool  = ( * this ) . found_ ; std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::push ( LvalueRef::bind(this ) , std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind_merge , ( * last ) . id , 0_i64 , 0 , _flag , ) } ) ;
( * this ) . found_ = false ;
return (*(( * ( * this ) . automaton_ ) . states ).element(   ( * last ) . id as usize    )) . next ;
}, __v if __v == std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind_merge  => { ( * this ) . found_ = ( ( * this ) . found_ ) || ( ( * last ) . flag ) ;
return   - 1_i32 as i64   ;
}, __v if __v == std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind_subexpr_begin  => { (*(( * this ) . captures_ ).element(   ( * last ) . id as usize    )) . first = ( * last ) . position ;
return   - 1_i32 as i64   ;
}, _ => { (*(( * this ) . captures_ ).element(   ( * last ) . id as usize    )) . second = ( * last ) . position ;
(*(( * this ) . captures_ ).element(   ( * last ) . id as usize    )) . matched = ( * last ) . flag ;
return   - 1_i32 as i64   ;
}, } } ;
panic!("ub: non-void function does not return a value") } unsafe fn may_repeat ( this: LvalueRef<Self> , mut id : i64 , mut kind : std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame_kind , ) -> bool { let this =  this.as_ptr() as *mut std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__  ; let position : i64 =  *(( * this ) . repeat_position_ ).element(   id as usize    )  ;
;
;
let count : i32 =  *(( * this ) . repeat_count_ ).element(   id as usize    )  ;
;
;
let moved : bool = (   ( count ) == ( 0 )   ) || (   ( position ) != ( ( * this ) . current_ )   ) ;
;
;
if ( ! ( moved ) ) && (   ( count ) >= ( 2 )   ) { return false ;
} std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::push ( LvalueRef::bind(this ) , kind , id , position , count , false , ) ;
(*(( * this ) . repeat_position_ ).element(   id as usize    )) = ( * this ) . current_ ;
(*(( * this ) . repeat_count_ ).element(   id as usize    )) = if moved { 1 } else {   ( count ) + ( 1 )   } ;
return true ;
} unsafe fn match_back_reference ( this: LvalueRef<Self> , group: LvalueRef<Const<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture >>, ) -> bool { let this =  this.as_ptr() as *mut std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__  ; let group =  group.as_ptr() as *const std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture  ; if ! ( ( * group ) . matched ) { return false ;
} let length : i64 =   ( ( * group ) . second ) - ( ( * group ) . first )   ;
;
;
if   ( length ) > (   ( ( * this ) . end_ ) - ( ( * this ) . current_ )   )   { return false ;
} let icase : bool =   (   (   { let _a: std_regex_constants_syntax_option_type  = ( * ( * this ) . automaton_ ) . flags ; operator_bitand_71 ( _a ,  1 as std_regex_constants_syntax_option_type   , ) }   ) as u32   ) != ( 0_u32 )   ;
;
;
{ let mut i : i64 = 0_i64 ;
;
;
'loop_: while   ( i ) < ( length )   { 'for_body: { let a : libc::c_char = std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::at_8 ( LvalueRef::bind(( this ) .cast_const() ) ,   ( ( * group ) . first ) + ( i )   , ) ;
;
;
let b : libc::c_char =   { let _position: i64  =   ( ( * this ) . current_ ) + ( i )   ; std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::at_8 ( LvalueRef::bind(( this ) .cast_const() ) , _position , ) }   ;
;
;
if if icase {   (   std_regex_traits_char_::translate_nocase ( LvalueRef::bind(&raw const ( * ( * this ) . automaton_ ) . traits ) , a , ) as i32   ) != (   std_regex_traits_char_::translate_nocase ( LvalueRef::bind(&raw const ( * ( * this ) . automaton_ ) . traits ) , b , ) as i32   )   } else {   (   a as i32   ) != (   b as i32   )   } { return false ;
} } i .prefix_inc() ;
} } ( * this ) . current_ += length ;
return true ;
} unsafe fn accept ( this: LvalueRef<Self> , ) { let this =  this.as_ptr() as *mut std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__  ; if (   ( ( * this ) . whole_ ) && (   ( ( * this ) . current_ ) != ( ( * this ) . end_ )   )   ) || (   (   ( ( * this ) . current_ ) == ( ( * this ) . begin_ )   ) && (   (   (   { let _a: std_regex_constants_match_flag_type  = ( * this ) . flags_ ; operator_bitand_81 ( _a ,  32 as std_regex_constants_match_flag_type   , ) }   ) as u32   ) != ( 0_u32 )   )   ) { ;
return ;
;
} ( * this ) . found_ = true ;
if   (   (   { let _a: std_regex_constants_syntax_option_type  = ( * ( * this ) . automaton_ ) . flags ; operator_bitand_71 ( _a ,  16 as std_regex_constants_syntax_option_type   , ) }   ) as u32   ) != ( 0_u32 )   { CopyAssignable::copy_assign((& mut ( * this ) . results ).bind_lvalue(), (& mut ( * this ) . captures_ ).bind_lvalue_const()).as_ptr() ;
} else if   ( ( * this ) . longest_ ) < ( ( * this ) . current_ )   { ( * this ) . longest_ = ( * this ) . current_ ;
CopyAssignable::copy_assign((& mut ( * this ) . results ).bind_lvalue(), (& mut ( * this ) . captures_ ).bind_lvalue_const()).as_ptr() ;
} } unsafe fn look_ahead ( this: LvalueRef<Self> , mut start : i64 , ) -> bool { let this =  this.as_ptr() as *mut std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__  ; object!(results_before,  CxxVector<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture>  , |results_before| Constructor::construct( results_before , ((& mut ( * this ) . results ).bind_lvalue_const(),)) ); ;
;
object!(captures_before,  CxxVector<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture>  , |captures_before| Constructor::construct( captures_before , ((& mut ( * this ) . captures_ ).bind_lvalue_const(),)) ); ;
;
object!(repeat_position,  CxxVector<i64>  , |repeat_position| Constructor::construct( repeat_position , ( (( * this ) . repeat_position_ ).size()  ,)) ); ;
;
object!(repeat_count,  CxxVector<i32>  , |repeat_count| Constructor::construct( repeat_count , ( (( * this ) . repeat_count_ ).size()  ,)) ); ;
;
object!(repeat_position_before,  CxxVector<i64>  , |repeat_position_before| Constructor::construct( repeat_position_before , ((& mut ( * this ) . repeat_position_ ).bind_lvalue_const(),)) ); ;
;
object!(repeat_count_before,  CxxVector<i32>  , |repeat_count_before| Constructor::construct( repeat_count_before , ((& mut ( * this ) . repeat_count_ ).bind_lvalue_const(),)) ); ;
;
let begin : i64 = ( * this ) . begin_ ;
;
;
let current : i64 = ( * this ) . current_ ;
;
;
let longest : i64 = ( * this ) . longest_ ;
;
;
let whole : bool = ( * this ) . whole_ ;
;
;
let found : bool = ( * this ) . found_ ;
;
;
( * this ) . begin_ = ( * this ) . current_ ;
( * this ) . whole_ = false ;
CopyAssignable::copy_assign((& mut ( * this ) . results ).bind_lvalue(), (& mut ( * this ) . captures_ ).bind_lvalue_const()).as_ptr() ;
CopyAssignable::copy_assign((& mut ( * this ) . repeat_position_ ).bind_lvalue(), (& repeat_position ).bind_lvalue_const()).as_ptr() ;
CopyAssignable::copy_assign((& mut ( * this ) . repeat_count_ ).bind_lvalue(), (& repeat_count ).bind_lvalue_const()).as_ptr() ;
let matches : bool = std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::run ( LvalueRef::bind(this ) , start , ) ;
;
;
CopyAssignable::copy_assign((& mut ( * this ) . captures_ ).bind_lvalue(), (& captures_before ).bind_lvalue_const()).as_ptr() ;
if matches { { let mut i : usize = 0_usize ;
;
;
'loop_: while   ( i ) < ( (( * this ) . results ).size() )   { 'for_body: { if (*(( * this ) . results ).element( i  )) . matched { (*(( * this ) . captures_ ).element( i  )) =  *(( * this ) . results ).element( i  )  ;
} } i .prefix_inc() ;
} } } CopyAssignable::copy_assign((& mut ( * this ) . results ).bind_lvalue(), (& results_before ).bind_lvalue_const()).as_ptr() ;
CopyAssignable::copy_assign((& mut ( * this ) . repeat_position_ ).bind_lvalue(), (& repeat_position_before ).bind_lvalue_const()).as_ptr() ;
CopyAssignable::copy_assign((& mut ( * this ) . repeat_count_ ).bind_lvalue(), (& repeat_count_before ).bind_lvalue_const()).as_ptr() ;
( * this ) . begin_ = begin ;
( * this ) . current_ = current ;
( * this ) . longest_ = longest ;
( * this ) . whole_ = whole ;
( * this ) . found_ = found ;
return matches ;
} unsafe fn is_multiline ( this: LvalueRef<Const<Self>> , ) -> bool { let this =  this.as_ptr() as *const std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__  ; return (   (   (   { let _a: std_regex_constants_syntax_option_type  = ( * ( * this ) . automaton_ ) . flags ; operator_bitand_71 ( _a ,  16 as std_regex_constants_syntax_option_type   , ) }   ) as u32   ) != ( 0_u32 )   ) && (   (   (   { let _a: std_regex_constants_syntax_option_type  = ( * ( * this ) . automaton_ ) . flags ; operator_bitand_71 ( _a ,  2048 as std_regex_constants_syntax_option_type   , ) }   ) as u32   ) != ( 0_u32 )   ) ;
} unsafe fn ends_line ( mut c : libc::c_char , ) -> bool { return (   (   c as i32   ) == (   ( '\n' as libc::c_char ) as i32   )   ) || (   (   c as i32   ) == (   ( '\r' as libc::c_char ) as i32   )   ) ;
} unsafe fn at_line_begin ( this: LvalueRef<Const<Self>> , ) -> bool { let this =  this.as_ptr() as *const std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__  ; if   ( ( * this ) . current_ ) == ( ( * this ) . begin_ )   { if   (   (   { let _a: std_regex_constants_match_flag_type  = ( * this ) . flags_ ; operator_bitand_81 ( _a ,  1 as std_regex_constants_match_flag_type   , ) }   ) as u32   ) != ( 0_u32 )   { return false ;
} if   (   (   { let _a: std_regex_constants_match_flag_type  = ( * this ) . flags_ ; operator_bitand_81 ( _a ,  128 as std_regex_constants_match_flag_type   , ) }   ) as u32   ) == ( 0_u32 )   { return true ;
} } return ( std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::is_multiline ( LvalueRef::bind(this ) , ) ) && ( std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::ends_line ( std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::previous ( LvalueRef::bind(this ) , ) , ) ) ;
} unsafe fn at_line_end ( this: LvalueRef<Const<Self>> , ) -> bool { let this =  this.as_ptr() as *const std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__  ; if   ( ( * this ) . current_ ) == ( ( * this ) . end_ )   { return   (   (   { let _a: std_regex_constants_match_flag_type  = ( * this ) . flags_ ; operator_bitand_81 ( _a ,  2 as std_regex_constants_match_flag_type   , ) }   ) as u32   ) == ( 0_u32 )   ;
} return ( std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::is_multiline ( LvalueRef::bind(this ) , ) ) && ( std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::ends_line (   { let _position: i64  = ( * this ) . current_ ; std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::at_8 ( LvalueRef::bind(this ) , _position , ) }   , ) ) ;
} unsafe fn is_word ( this: LvalueRef<Const<Self>> , mut c : libc::c_char , ) -> bool { let this =  this.as_ptr() as *const std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__  ; let name : [ libc::c_char ; 1] = [   ( 'w' as libc::c_char ) as libc::c_char   , ] ;
;
;
return   { let __object = &raw const ( * ( * this ) . automaton_ ) . traits ; let _mask: u32  =   { let _first: *const libc::c_char  = name .as_ptr() ; let _last: *const libc::c_char  = name .as_ptr() . offset ( ( 1 ) as isize ) ; std_regex_traits_char_::lookup_classname_8_const_char_ptr ( LvalueRef::bind(&raw const ( * ( * this ) . automaton_ ) . traits ) , _first , _last , false , ) }   ; std_regex_traits_char_::isctype ( LvalueRef::bind(__object) , c , _mask , ) }   ;
} unsafe fn at_word_boundary ( this: LvalueRef<Const<Self>> , ) -> bool { let this =  this.as_ptr() as *const std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__  ; if (   (   ( ( * this ) . current_ ) == ( ( * this ) . begin_ )   ) && (   (   (   { let _a: std_regex_constants_match_flag_type  = ( * this ) . flags_ ; operator_bitand_81 ( _a ,  4 as std_regex_constants_match_flag_type   , ) }   ) as u32   ) != ( 0_u32 )   )   ) || (   (   ( ( * this ) . current_ ) == ( ( * this ) . end_ )   ) && (   (   (   { let _a: std_regex_constants_match_flag_type  = ( * this ) . flags_ ; operator_bitand_81 ( _a ,  8 as std_regex_constants_match_flag_type   , ) }   ) as u32   ) != ( 0_u32 )   )   ) { return false ;
} let left : bool = (   (   ( ( * this ) . current_ ) != ( ( * this ) . begin_ )   ) || (   (   (   { let _a: std_regex_constants_match_flag_type  = ( * this ) . flags_ ; operator_bitand_81 ( _a ,  128 as std_regex_constants_match_flag_type   , ) }   ) as u32   ) != ( 0_u32 )   )   ) && (   { let __object = this ; let _c: libc::c_char  = std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::previous ( LvalueRef::bind(this ) , ) ; std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::is_word ( LvalueRef::bind(__object) , _c , ) }   ) ;
;
;
let right : bool = (   ( ( * this ) . current_ ) != ( ( * this ) . end_ )   ) && (   { let __object = this ; let _c: libc::c_char  =   { let _position: i64  = ( * this ) . current_ ; std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::at_8 ( LvalueRef::bind(this ) , _position , ) }   ; std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__::is_word ( LvalueRef::bind(__object) , _c , ) }   ) ;
;
;
return   (   left as i32   ) != (   right as i32   )   ;
} pub unsafe fn constructor_4(this: *mut Self, _a0: RvalueRef<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__ >, ) { let _a0 =  _a0.as_ptr() as *mut std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char__  ; Constructor::construct( &raw mut (*this).results , ((& mut ( * _a0 ) . results ).bind_rvalue(),)) ;
(&raw mut (*this).automaton_).write(( * _a0 ) . automaton_ ); Constructor::construct( &raw mut (*this).first_ , ((& mut ( * _a0 ) . first_ ).bind_rvalue(),)) ;
(&raw mut (*this).text_).write(std::mem::replace( &mut ( * _a0 ) . text_  , vec![0]) ); (&raw mut (*this).begin_).write(( * _a0 ) . begin_ ); (&raw mut (*this).end_).write(( * _a0 ) . end_ ); (&raw mut (*this).current_).write(( * _a0 ) . current_ ); Constructor::construct( &raw mut (*this).captures_ , ((& mut ( * _a0 ) . captures_ ).bind_rvalue(),)) ;
(&raw mut (*this).flags_).write(( * _a0 ) . flags_ ); (&raw mut (*this).whole_).write(( * _a0 ) . whole_ ); (&raw mut (*this).found_).write(( * _a0 ) . found_ ); (&raw mut (*this).longest_).write(( * _a0 ) . longest_ ); Constructor::construct( &raw mut (*this).repeat_position_ , ((& mut ( * _a0 ) . repeat_position_ ).bind_rvalue(),)) ;
Constructor::construct( &raw mut (*this).repeat_count_ , ((& mut ( * _a0 ) . repeat_count_ ).bind_rvalue(),)) ;
Constructor::construct( &raw mut (*this).frames_ , ((& mut ( * _a0 ) . frames_ ).bind_rvalue(),)) ;
} }
pub unsafe fn regex_search_126(
    mut first: *const libc::c_char,
    mut last: *const libc::c_char,
    results: LvalueRef<
        std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___,
    >,
    re: LvalueRef<Const<std_basic_regex_char__std_regex_traits_char__>>,
    mut flags: std_regex_constants_match_flag_type,
) -> bool {
    let results = results.as_ptr()
        as *mut std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___;
    let re = re.as_ptr() as *const std_basic_regex_char__std_regex_traits_char__;
    return __cpp2rust_regex_run_129(
        first,
        last,
        LvalueRef::bind(results),
        LvalueRef::bind(re),
        flags,
        false,
    );
}
pub unsafe fn regex_search_127(
    mut first: *const i32,
    mut last: *const i32,
    results: LvalueRef<
        std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___,
    >,
    re: LvalueRef<Const<std_basic_regex_wchar_t__std_regex_traits_wchar_t__>>,
    mut flags: std_regex_constants_match_flag_type,
) -> bool {
    let results =  results.as_ptr() as *mut std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___  ;
    let re = re.as_ptr() as *const std_basic_regex_wchar_t__std_regex_traits_wchar_t__;
    return __cpp2rust_regex_run_131(
        first,
        last,
        LvalueRef::bind(results),
        LvalueRef::bind(re),
        flags,
        false,
    );
}
pub unsafe fn regex_search_128(
    first: ParameterObject<RandomAccessIterator<libc::c_char>>,
    last: ParameterObject<RandomAccessIterator<libc::c_char>>,
    results: LvalueRef<std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____ >,
    re: LvalueRef<Const<std_basic_regex_char__std_regex_traits_char__>>,
    mut flags: std_regex_constants_match_flag_type,
) -> bool {
    let first = first.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
    let last = last.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
    let results =  results.as_ptr() as *mut std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____  ;
    let re = re.as_ptr() as *const std_basic_regex_char__std_regex_traits_char__;
    {
        temporary!(__tmp_100: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_101: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        return {
            temporary!(
                __tmp_100,
                Constructor::construct(&raw mut __tmp_100, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_101,
                Constructor::construct(&raw mut __tmp_101, ((last).bind_lvalue_const(),))
            );
            __cpp2rust_regex_run_133(
                ParameterObject::bind(&mut __tmp_100),
                ParameterObject::bind(&mut __tmp_101),
                LvalueRef::bind(results),
                LvalueRef::bind(re),
                flags,
                false,
            )
        };
    };
}
static mut names_100: std::cell::LazyCell<[*const libc::c_char; 15]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            c"d".as_ptr(),
            c"w".as_ptr(),
            c"s".as_ptr(),
            c"alnum".as_ptr(),
            c"alpha".as_ptr(),
            c"blank".as_ptr(),
            c"cntrl".as_ptr(),
            c"digit".as_ptr(),
            c"graph".as_ptr(),
            c"lower".as_ptr(),
            c"print".as_ptr(),
            c"punct".as_ptr(),
            c"space".as_ptr(),
            c"upper".as_ptr(),
            c"xdigit".as_ptr(),
        ]
    });
static mut masks_101: std::cell::LazyCell<[u32; 15]> = std::cell::LazyCell::new(|| unsafe {
    [
        8 as u32,
        (1024 as u32) | (4096 as u32),
        32 as u32,
        1024 as u32,
        4 as u32,
        2048 as u32,
        256 as u32,
        8 as u32,
        128 as u32,
        2 as u32,
        64 as u32,
        512 as u32,
        32 as u32,
        1 as u32,
        16 as u32,
    ]
});
static mut names_102: std::cell::LazyCell<[*const libc::c_char; 15]> =
    std::cell::LazyCell::new(|| unsafe {
        [
            c"d".as_ptr(),
            c"w".as_ptr(),
            c"s".as_ptr(),
            c"alnum".as_ptr(),
            c"alpha".as_ptr(),
            c"blank".as_ptr(),
            c"cntrl".as_ptr(),
            c"digit".as_ptr(),
            c"graph".as_ptr(),
            c"lower".as_ptr(),
            c"print".as_ptr(),
            c"punct".as_ptr(),
            c"space".as_ptr(),
            c"upper".as_ptr(),
            c"xdigit".as_ptr(),
        ]
    });
static mut masks_103: std::cell::LazyCell<[u32; 15]> = std::cell::LazyCell::new(|| unsafe {
    [
        8 as u32,
        (1024 as u32) | (4096 as u32),
        32 as u32,
        1024 as u32,
        4 as u32,
        2048 as u32,
        256 as u32,
        8 as u32,
        128 as u32,
        2 as u32,
        64 as u32,
        512 as u32,
        32 as u32,
        1 as u32,
        16 as u32,
    ]
});
pub static mut preferred_separator_138: std::cell::LazyCell<libc::c_char> =
    std::cell::LazyCell::new(|| unsafe { '/' as libc::c_char });
pub type std_filesystem_path_format = u8;
pub const std_filesystem_path_format_native_format: std_filesystem_path_format = 0;
pub const std_filesystem_path_format_generic_format: std_filesystem_path_format = 1;
pub const std_filesystem_path_format_auto_format: std_filesystem_path_format = 2;
pub unsafe fn operator_div_139(
    __return: *mut std_filesystem_path,
    a: LvalueRef<Const<std_filesystem_path>>,
    b: LvalueRef<Const<std_filesystem_path>>,
) {
    let a = a.as_ptr() as *const std_filesystem_path;
    let b = b.as_ptr() as *const std_filesystem_path;
    let result: *mut std_filesystem_path = __return as *mut std_filesystem_path;
    __return.write((*a).clone());
    let _returned_result = ::libcc2rs::ReturnGuard::new({
        let __object = __return;
        move || {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__object.add(0)));
        }
    });
    std_filesystem_path::operator_div_assign(
        LvalueRef::bind(&raw mut (*result)),
        LvalueRef::bind(b),
    );
    _returned_result.release();
    return;
}
pub unsafe fn operator_eq_140(
    a: LvalueRef<Const<std_filesystem_path>>,
    b: LvalueRef<Const<std_filesystem_path>>,
) -> bool {
    let a = a.as_ptr() as *const std_filesystem_path;
    let b = b.as_ptr() as *const std_filesystem_path;
    return (std_filesystem_path::compare_58(LvalueRef::bind(&raw const (*a)), LvalueRef::bind(b)))
        == (0);
}
pub unsafe fn operator_ne_141(
    a: LvalueRef<Const<std_filesystem_path>>,
    b: LvalueRef<Const<std_filesystem_path>>,
) -> bool {
    let a = a.as_ptr() as *const std_filesystem_path;
    let b = b.as_ptr() as *const std_filesystem_path;
    return (std_filesystem_path::compare_58(LvalueRef::bind(&raw const (*a)), LvalueRef::bind(b)))
        != (0);
}
pub unsafe fn operator_lt_142(
    a: LvalueRef<Const<std_filesystem_path>>,
    b: LvalueRef<Const<std_filesystem_path>>,
) -> bool {
    let a = a.as_ptr() as *const std_filesystem_path;
    let b = b.as_ptr() as *const std_filesystem_path;
    return (std_filesystem_path::compare_58(LvalueRef::bind(&raw const (*a)), LvalueRef::bind(b)))
        < (0);
}
pub unsafe fn operator_le_143(
    a: LvalueRef<Const<std_filesystem_path>>,
    b: LvalueRef<Const<std_filesystem_path>>,
) -> bool {
    let a = a.as_ptr() as *const std_filesystem_path;
    let b = b.as_ptr() as *const std_filesystem_path;
    return (std_filesystem_path::compare_58(LvalueRef::bind(&raw const (*a)), LvalueRef::bind(b)))
        <= (0);
}
pub unsafe fn operator_gt_144(
    a: LvalueRef<Const<std_filesystem_path>>,
    b: LvalueRef<Const<std_filesystem_path>>,
) -> bool {
    let a = a.as_ptr() as *const std_filesystem_path;
    let b = b.as_ptr() as *const std_filesystem_path;
    return (std_filesystem_path::compare_58(LvalueRef::bind(&raw const (*a)), LvalueRef::bind(b)))
        > (0);
}
pub unsafe fn operator_ge_145(
    a: LvalueRef<Const<std_filesystem_path>>,
    b: LvalueRef<Const<std_filesystem_path>>,
) -> bool {
    let a = a.as_ptr() as *const std_filesystem_path;
    let b = b.as_ptr() as *const std_filesystem_path;
    return (std_filesystem_path::compare_58(LvalueRef::bind(&raw const (*a)), LvalueRef::bind(b)))
        >= (0);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign)]
pub struct std_filesystem_path {
    pathname_: Vec<libc::c_char>,
}
impl std_filesystem_path {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).pathname_).write(vec![0]);
    }
    pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std_filesystem_path>) {
        let other = other.as_ptr() as *mut std_filesystem_path;
        (&raw mut (*this).pathname_).write(std::mem::replace(&mut (*other).pathname_, vec![0]));
        {
            ((*other).pathname_).clear();
            ((*other).pathname_).push(0)
        };
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        s: RvalueRef<Vec<libc::c_char>>,
        mut _a1: std_filesystem_path_format,
    ) {
        let s = s.as_ptr() as *mut Vec<libc::c_char>;
        (&raw mut (*this).pathname_).write(std::mem::replace(&mut (*s), vec![0]));
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        s: LvalueRef<Const<Vec<libc::c_char>>>,
        mut _a1: std_filesystem_path_format,
    ) {
        let s = s.as_ptr() as *const Vec<libc::c_char>;
        (&raw mut (*this).pathname_).write((*s).clone());
    }
    pub unsafe fn constructor_6(
        this: *mut Self,
        mut s: std_basic_string_view_char__std_char_traits_char__,
        mut _a1: std_filesystem_path_format,
    ) {
        {
            temporary!(__tmp_102: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_102 = CxxAllocator::zero_init());
                basic_string_construct_146(
                    &raw mut (*this).pathname_,
                    LvalueRef::bind(&s),
                    LvalueRef::bind(&mut __tmp_102),
                )
            }
        };
    }
    pub unsafe fn constructor_7(
        this: *mut Self,
        mut s: *const libc::c_char,
        mut _a1: std_filesystem_path_format,
    ) {
        (&raw mut (*this).pathname_).write(
            std::slice::from_raw_parts(s, (0..).take_while(|&i| *(s).add(i) != 0).count() + 1)
                .to_vec(),
        );
    }
    pub unsafe fn constructor_8(
        this: *mut Self,
        mut s: *const i32,
        mut _a1: std_filesystem_path_format,
    ) {
        {
            temporary!(__tmp_104: CxxAllocator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_103: std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_103, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_10(&raw mut __tmp_103, s , LvalueRef::bind(temporary!(__tmp_104 = CxxAllocator::zero_init() ) )) );
                std_filesystem_path::__cpp2rust_encode(
                    &raw mut (*this).pathname_,
                    LvalueRef::bind(&mut __tmp_103),
                )
            }
        };
    }
    pub unsafe fn constructor_9(
        this: *mut Self,
        s: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
        mut _a1: std_filesystem_path_format,
    ) {
        let s = s.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        std_filesystem_path::__cpp2rust_encode(&raw mut (*this).pathname_, LvalueRef::bind(s));
    }
    pub unsafe fn constructor_10(
        this: *mut Self,
        mut s: std_basic_string_view_wchar_t__std_char_traits_wchar_t__,
        mut _a1: std_filesystem_path_format,
    ) {
        {
            temporary!(__tmp_106: CxxAllocator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_105: std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_105, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_14_4(&raw mut __tmp_105, LvalueRef::bind(& s ), LvalueRef::bind(temporary!(__tmp_106 = CxxAllocator::zero_init() ) )) );
                std_filesystem_path::__cpp2rust_encode(
                    &raw mut (*this).pathname_,
                    LvalueRef::bind(&mut __tmp_105),
                )
            }
        };
    }
    pub unsafe fn constructor_11(
        this: *mut Self,
        mut s: *const u16,
        mut _a1: std_filesystem_path_format,
    ) {
        std_filesystem_path::constructor_13(
            this,
            {
                let mut __v: std_basic_string_view_char16_t__std_char_traits_char16_t__ =
                    ZeroInitialization::zero_init();
                std_basic_string_view_char16_t__std_char_traits_char16_t__::constructor_4(
                    &raw mut __v,
                    s,
                );
                __v
            },
            std_filesystem_path_format_auto_format,
        );
    }
    pub unsafe fn constructor_12(
        this: *mut Self,
        s: LvalueRef<
            Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>,
        >,
        mut _a1: std_filesystem_path_format,
    ) {
        let s =  s.as_ptr() as *const std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__  ;
        std_filesystem_path::constructor_13(this, std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::to_std_basic_string_view_char16_t__std_char_traits_char16_t__ ( LvalueRef::bind(&raw const ( * s ) ) , ) , std_filesystem_path_format_auto_format ) ;
    }
    pub unsafe fn constructor_13(
        this: *mut Self,
        mut s: std_basic_string_view_char16_t__std_char_traits_char16_t__,
        mut _a1: std_filesystem_path_format,
    ) {
        (&raw mut (*this).pathname_).write(vec![0]);
        object!(wide, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1());
        {
            let mut i: usize = 0_usize;
            'loop_: while (i)
                < (std_basic_string_view_char16_t__std_char_traits_char16_t__::size(
                    LvalueRef::bind(&raw const s),
                ))
            {
                'for_body: {
                    let mut c : u32 =   ( * ((std_basic_string_view_char16_t__std_char_traits_char16_t__ :: operator_index ( LvalueRef::bind(&raw const s ) , i , ) ).as_ptr() as *const u16 ) ) as u32   ;
                    if ((c) >= (55296_u32))
                        && ((c) < (56320_u32))
                        && (((i).wrapping_add(1_usize))
                            < (std_basic_string_view_char16_t__std_char_traits_char16_t__::size(
                                LvalueRef::bind(&raw const s),
                            )))
                    {
                        c = ( ( 65536_u32 ) . wrapping_add (     (   ( c ) . wrapping_sub ( 55296_u32 )   ) << ( 10 )     ) ) . wrapping_add (   (   (   ( * ((std_basic_string_view_char16_t__std_char_traits_char16_t__ :: operator_index ( LvalueRef::bind(&raw const s ) ,   * i .prefix_inc()   , ) ).as_ptr() as *const u16 ) ) as i32   ) - ( 56320 )   ) as u32   ) ;
                    }
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back ( LvalueRef::bind(&raw mut wide ) ,   c as i32   , ) ;
                }
                i.prefix_inc();
            }
        }
        {
            temporary!(__tmp_107: Vec<libc::c_char> = ZeroInitialization::zero_init());
            {
                (*this).pathname_ = std::mem::replace(
                    &mut (*(temporary!(
                        __tmp_107,
                        std_filesystem_path::__cpp2rust_encode(
                            &raw mut __tmp_107,
                            LvalueRef::bind(&wide),
                        )
                    ))),
                    vec![0],
                );
            }
        };
    }
    pub unsafe fn constructor_14(
        this: *mut Self,
        mut s: *const u32,
        mut _a1: std_filesystem_path_format,
    ) {
        std_filesystem_path::constructor_16(
            this,
            {
                let mut __v: std_basic_string_view_char32_t__std_char_traits_char32_t__ =
                    ZeroInitialization::zero_init();
                std_basic_string_view_char32_t__std_char_traits_char32_t__::constructor_4(
                    &raw mut __v,
                    s,
                );
                __v
            },
            std_filesystem_path_format_auto_format,
        );
    }
    pub unsafe fn constructor_15(
        this: *mut Self,
        s: LvalueRef<
            Const<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>,
        >,
        mut _a1: std_filesystem_path_format,
    ) {
        let s =  s.as_ptr() as *const std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__  ;
        std_filesystem_path::constructor_16(this, std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::to_std_basic_string_view_char32_t__std_char_traits_char32_t__ ( LvalueRef::bind(&raw const ( * s ) ) , ) , std_filesystem_path_format_auto_format ) ;
    }
    pub unsafe fn constructor_16(
        this: *mut Self,
        mut s: std_basic_string_view_char32_t__std_char_traits_char32_t__,
        mut _a1: std_filesystem_path_format,
    ) {
        {
            temporary!(__tmp_109: CxxAllocator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_108: std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_108, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_12_2(&raw mut __tmp_108, std_basic_string_view_char32_t__std_char_traits_char32_t__::begin ( LvalueRef::bind(&raw const s ) , ) , std_basic_string_view_char32_t__std_char_traits_char32_t__::end ( LvalueRef::bind(&raw const s ) , ) , LvalueRef::bind(temporary!(__tmp_109 = CxxAllocator::zero_init() ) )) );
                std_filesystem_path::__cpp2rust_encode(
                    &raw mut (*this).pathname_,
                    LvalueRef::bind(&mut __tmp_108),
                )
            }
        };
    }
    pub unsafe fn operator_assign_20(
        this: LvalueRef<Self>,
        s: RvalueRef<Vec<libc::c_char>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_ptr() as *mut std_filesystem_path;
        let s = s.as_ptr() as *mut Vec<libc::c_char>;
        {
            (*this).pathname_ = std::mem::replace(&mut (*s), vec![0]);
        };
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_assign_21(
        this: LvalueRef<Self>,
        s: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_ptr() as *mut std_filesystem_path;
        let s = s.as_ptr() as *const Vec<libc::c_char>;
        {
            (*this).pathname_ = (*s).clone();
        };
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_assign_22(
        this: LvalueRef<Self>,
        mut s: *const libc::c_char,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_ptr() as *mut std_filesystem_path;
        {
            let mut __s = ::std::slice::from_raw_parts(s, libc::strlen(s)).to_vec();
            __s.push(0);
            ((*this).pathname_) = __s;
        };
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn assign_23(
        this: LvalueRef<Self>,
        s: RvalueRef<Vec<libc::c_char>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_ptr() as *mut std_filesystem_path;
        let s = s.as_ptr() as *mut Vec<libc::c_char>;
        return LvalueRef::bind(
            &mut (*((std_filesystem_path::operator_assign_20(
                LvalueRef::bind(&raw mut (*this)),
                RvalueRef::bind(s),
            ))
            .as_ptr() as *mut std_filesystem_path)),
        );
    }
    pub unsafe fn assign_24(
        this: LvalueRef<Self>,
        s: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_ptr() as *mut std_filesystem_path;
        let s = s.as_ptr() as *const Vec<libc::c_char>;
        return LvalueRef::bind(
            &mut (*((std_filesystem_path::operator_assign_21(
                LvalueRef::bind(&raw mut (*this)),
                LvalueRef::bind(s),
            ))
            .as_ptr() as *mut std_filesystem_path)),
        );
    }
    pub unsafe fn assign_25(
        this: LvalueRef<Self>,
        mut s: *const libc::c_char,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_ptr() as *mut std_filesystem_path;
        return LvalueRef::bind(
            &mut (*((std_filesystem_path::operator_assign_22(LvalueRef::bind(&raw mut (*this)), s))
                .as_ptr() as *mut std_filesystem_path)),
        );
    }
    pub unsafe fn operator_div_assign(
        this: LvalueRef<Self>,
        p: LvalueRef<Const<std_filesystem_path>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_ptr() as *mut std_filesystem_path;
        let p = p.as_ptr() as *const std_filesystem_path;
        if (std_filesystem_path::is_absolute(LvalueRef::bind(&raw const (*p))))
            || (std_filesystem_path::empty(LvalueRef::bind((this).cast_const())))
        {
            return LvalueRef::bind(
                &mut (*((assign!((*this) = *p)).as_ptr() as *mut std_filesystem_path)),
            );
        }
        if std_filesystem_path::has_filename(LvalueRef::bind((this).cast_const())) {
            {
                ((*this).pathname_).pop();
                ((*this).pathname_).push('/' as libc::c_char);
                ((*this).pathname_).push(0)
            };
        }
        {
            ((*this).pathname_).append_chars(((*p).pathname_).chars());
        };
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn append(
        this: LvalueRef<Self>,
        p: LvalueRef<Const<std_filesystem_path>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_ptr() as *mut std_filesystem_path;
        let p = p.as_ptr() as *const std_filesystem_path;
        return LvalueRef::bind(
            &mut (*((std_filesystem_path::operator_div_assign(
                LvalueRef::bind(&raw mut (*this)),
                LvalueRef::bind(p),
            ))
            .as_ptr() as *mut std_filesystem_path)),
        );
    }
    pub unsafe fn operator_add_assign_30(
        this: LvalueRef<Self>,
        p: LvalueRef<Const<std_filesystem_path>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_ptr() as *mut std_filesystem_path;
        let p = p.as_ptr() as *const std_filesystem_path;
        {
            ((*this).pathname_).append_chars(((*p).pathname_).chars());
        };
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_add_assign_31(
        this: LvalueRef<Self>,
        s: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_ptr() as *mut std_filesystem_path;
        let s = s.as_ptr() as *const Vec<libc::c_char>;
        {
            ((*this).pathname_).append_chars((*s).chars());
        };
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_add_assign_32(
        this: LvalueRef<Self>,
        mut s: std_basic_string_view_char__std_char_traits_char__,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_ptr() as *mut std_filesystem_path;
        basic_string_operator_PlusEqual_147(
            LvalueRef::bind(&mut (*this).pathname_),
            LvalueRef::bind(&s),
        );
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_add_assign_33(
        this: LvalueRef<Self>,
        mut s: *const libc::c_char,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_ptr() as *mut std_filesystem_path;
        {
            let __s = ::std::slice::from_raw_parts(s, libc::strlen(s)).to_vec();
            ((*this).pathname_).append_chars(&__s);
        };
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_add_assign_34(
        this: LvalueRef<Self>,
        mut c: libc::c_char,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_ptr() as *mut std_filesystem_path;
        {
            let mut __tmp_110 = { c };
            ((*this).pathname_).pop();
            ((*this).pathname_).push(__tmp_110);
            ((*this).pathname_).push(0)
        };
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn concat(
        this: LvalueRef<Self>,
        p: LvalueRef<Const<std_filesystem_path>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_ptr() as *mut std_filesystem_path;
        let p = p.as_ptr() as *const std_filesystem_path;
        return LvalueRef::bind(
            &mut (*((std_filesystem_path::operator_add_assign_30(
                LvalueRef::bind(&raw mut (*this)),
                LvalueRef::bind(p),
            ))
            .as_ptr() as *mut std_filesystem_path)),
        );
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_filesystem_path;
        {
            ((*this).pathname_).clear();
            ((*this).pathname_).push(0)
        };
    }
    pub unsafe fn make_preferred(this: LvalueRef<Self>) -> LvalueRef<std_filesystem_path> {
        let this = this.as_ptr() as *mut std_filesystem_path;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn remove_filename(this: LvalueRef<Self>) -> LvalueRef<std_filesystem_path> {
        let this = this.as_ptr() as *mut std_filesystem_path;
        {
            let mut __tmp_111 =
                { std_filesystem_path::filename_position(LvalueRef::bind((this).cast_const())) };
            ((*this).pathname_).replace_chars(__tmp_111, usize::MAX, &[]);
        };
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn replace_filename(
        this: LvalueRef<Self>,
        replacement: LvalueRef<Const<std_filesystem_path>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_ptr() as *mut std_filesystem_path;
        let replacement = replacement.as_ptr() as *const std_filesystem_path;
        std_filesystem_path::remove_filename(LvalueRef::bind(this));
        return LvalueRef::bind(
            &mut (*((std_filesystem_path::operator_div_assign(
                LvalueRef::bind(&raw mut (*this)),
                LvalueRef::bind(replacement),
            ))
            .as_ptr() as *mut std_filesystem_path)),
        );
    }
    pub unsafe fn replace_extension(
        this: LvalueRef<Self>,
        replacement: LvalueRef<Const<std_filesystem_path>>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_ptr() as *mut std_filesystem_path;
        let replacement = replacement.as_ptr() as *const std_filesystem_path;
        let position: usize =
            std_filesystem_path::extension_position(LvalueRef::bind((this).cast_const()));
        if (position) != (usize::MAX) {
            {
                ((*this).pathname_).replace_chars(position, usize::MAX, &[]);
            };
        }
        if (!(std_filesystem_path::empty(LvalueRef::bind(&raw const (*replacement)))))
            && (((&(*replacement)).pathname_[0_usize] as i32) != (('.' as libc::c_char) as i32))
        {
            {
                ((*this).pathname_).pop();
                ((*this).pathname_).push('.' as libc::c_char);
                ((*this).pathname_).push(0)
            };
        }
        {
            ((*this).pathname_).append_chars(((*replacement).pathname_).chars());
        };
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn swap(this: LvalueRef<Self>, other: LvalueRef<std_filesystem_path>) {
        let this = this.as_ptr() as *mut std_filesystem_path;
        let other = other.as_ptr() as *mut std_filesystem_path;
        {
            let _self_: *mut Vec<libc::c_char> = &mut (*this).pathname_;
            let _other: *mut Vec<libc::c_char> = &mut (*other).pathname_;
            basic_string_swap_148(LvalueRef::bind(_self_), LvalueRef::bind(_other))
        };
    }
    pub unsafe fn native(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Vec<libc::c_char>>> {
        let this = this.as_ptr() as *const std_filesystem_path;
        return LvalueRef::bind(&(*this).pathname_);
    }
    pub unsafe fn c_str(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_filesystem_path;
        return ((*this).pathname_).as_ptr();
    }
    pub unsafe fn to_Veclibcc_char(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *const std_filesystem_path;
        __return.write(((*this).pathname_).clone());
        return;
    }
    pub unsafe fn string(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *const std_filesystem_path;
        __return.write(((*this).pathname_).clone());
        return;
    }
    pub unsafe fn generic_string(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *const std_filesystem_path;
        __return.write({
            temporary!(__tmp_112: std_filesystem_path = ZeroInitialization::zero_init());
            std::mem::replace(
                &mut (*(temporary!(
                    __tmp_112,
                    std_filesystem_path::generic(LvalueRef::bind(this), &raw mut __tmp_112,)
                )))
                .pathname_,
                vec![0],
            )
        });
        return;
    }
    pub unsafe fn wstring(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
    ) {
        let this = this.as_ptr() as *const std_filesystem_path;
        std_filesystem_path::__cpp2rust_decode(__return, LvalueRef::bind(&(*this).pathname_));
        return;
    }
    pub unsafe fn generic_wstring(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
    ) {
        let this = this.as_ptr() as *const std_filesystem_path;
        {
            temporary!(__tmp_113: std_filesystem_path = ZeroInitialization::zero_init());
            std_filesystem_path::wstring(
                LvalueRef::bind(
                    &(*(temporary!(
                        __tmp_113,
                        std_filesystem_path::generic(LvalueRef::bind(this), &raw mut __tmp_113,)
                    ))),
                ),
                __return,
            )
        };
        return;
    }
    pub unsafe fn u16string(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
    ) {
        let this = this.as_ptr() as *const std_filesystem_path;
        let result: *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__  = __return as *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ ;
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_1(__return) ;
        let _returned_result = ::libcc2rs::ReturnGuard::new({
            let __object = __return;
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.add(0)));
            }
        });
        {
            temporary!(__tmp_114: std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ = ZeroInitialization::zero_init());
            let __range2 : *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ = temporary!(__tmp_114, std_filesystem_path::wstring ( LvalueRef::bind(this ) , &raw mut __tmp_114 , ) ) ;
            let mut __begin2 : *mut i32 = std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_24 ( LvalueRef::bind(&raw mut ( * __range2 ) ) , ) ;
            let mut __end2: *mut i32 =
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::end_26(
                    LvalueRef::bind(&raw mut (*__range2)),
                );
            'loop_: for _ in Iterator::new(
                (&mut __begin2).bind_lvalue(),
                (&mut __end2).bind_lvalue_const(),
            ) {
                let mut c: i32 = *__begin2;
                let mut code: u32 = c as u32;
                if (code) >= (65536_u32) {
                    code = (code).wrapping_sub(65536_u32);
                    std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::push_back ( LvalueRef::bind(&raw mut ( * result ) ) ,   ( ( 55296_u32 ) . wrapping_add (     ( code ) >> ( 10 )     ) ) as u16   , ) ;
                    code = (56320_u32).wrapping_add((code) & (1023_u32));
                }
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::push_back ( LvalueRef::bind(&raw mut ( * result ) ) ,   code as u16   , ) ;
            }
        }
        _returned_result.release();
        return;
    }
    pub unsafe fn generic_u16string(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
    ) {
        let this = this.as_ptr() as *const std_filesystem_path;
        {
            temporary!(__tmp_115: std_filesystem_path = ZeroInitialization::zero_init());
            std_filesystem_path::u16string(
                LvalueRef::bind(
                    &(*(temporary!(
                        __tmp_115,
                        std_filesystem_path::generic(LvalueRef::bind(this), &raw mut __tmp_115,)
                    ))),
                ),
                __return,
            )
        };
        return;
    }
    pub unsafe fn u32string(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__,
    ) {
        let this = this.as_ptr() as *const std_filesystem_path;
        object!(
            wide,
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
            |wide| std_filesystem_path::wstring(LvalueRef::bind(this), wide,)
        );
        {
            temporary!(__tmp_116: CxxAllocator<u32> = ZeroInitialization::zero_init());
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_12_1(__return, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_25 ( LvalueRef::bind(&raw const wide ) , ) , std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::end_27 ( LvalueRef::bind(&raw const wide ) , ) , LvalueRef::bind(temporary!(__tmp_116 = CxxAllocator::zero_init() ) ))
        };
        return;
    }
    pub unsafe fn generic_u32string(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__,
    ) {
        let this = this.as_ptr() as *const std_filesystem_path;
        {
            temporary!(__tmp_117: std_filesystem_path = ZeroInitialization::zero_init());
            std_filesystem_path::u32string(
                LvalueRef::bind(
                    &(*(temporary!(
                        __tmp_117,
                        std_filesystem_path::generic(LvalueRef::bind(this), &raw mut __tmp_117,)
                    ))),
                ),
                __return,
            )
        };
        return;
    }
    pub unsafe fn u8string(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *const std_filesystem_path;
        __return.write(((*this).pathname_).clone());
        return;
    }
    pub unsafe fn generic_u8string(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *const std_filesystem_path;
        __return.write({
            temporary!(__tmp_118: std_filesystem_path = ZeroInitialization::zero_init());
            std::mem::replace(
                &mut (*(temporary!(
                    __tmp_118,
                    std_filesystem_path::generic(LvalueRef::bind(this), &raw mut __tmp_118,)
                )))
                .pathname_,
                vec![0],
            )
        });
        return;
    }
    pub unsafe fn compare_59(
        this: LvalueRef<Const<Self>>,
        s: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> i32 {
        let this = this.as_ptr() as *const std_filesystem_path;
        let s = s.as_ptr() as *const Vec<libc::c_char>;
        return {
            temporary!(__tmp_119: std_filesystem_path = ZeroInitialization::zero_init());
            {
                let __object = this;
                temporary!(
                    __tmp_119,
                    std_filesystem_path::constructor_5(
                        &raw mut __tmp_119,
                        LvalueRef::bind(s),
                        std_filesystem_path_format_auto_format
                    )
                );
                std_filesystem_path::compare_58(
                    LvalueRef::bind(__object),
                    LvalueRef::bind(&mut __tmp_119),
                )
            }
        };
    }
    pub unsafe fn compare_60(
        this: LvalueRef<Const<Self>>,
        mut s: std_basic_string_view_char__std_char_traits_char__,
    ) -> i32 {
        let this = this.as_ptr() as *const std_filesystem_path;
        return {
            temporary!(__tmp_120: std_filesystem_path = ZeroInitialization::zero_init());
            {
                let __object = this;
                temporary!(
                    __tmp_120,
                    std_filesystem_path::constructor_6(
                        &raw mut __tmp_120,
                        s,
                        std_filesystem_path_format_auto_format
                    )
                );
                std_filesystem_path::compare_58(
                    LvalueRef::bind(__object),
                    LvalueRef::bind(&mut __tmp_120),
                )
            }
        };
    }
    pub unsafe fn compare_61(this: LvalueRef<Const<Self>>, mut s: *const libc::c_char) -> i32 {
        let this = this.as_ptr() as *const std_filesystem_path;
        return {
            temporary!(__tmp_121: std_filesystem_path = ZeroInitialization::zero_init());
            {
                let __object = this;
                temporary!(
                    __tmp_121,
                    std_filesystem_path::constructor_7(
                        &raw mut __tmp_121,
                        s,
                        std_filesystem_path_format_auto_format
                    )
                );
                std_filesystem_path::compare_58(
                    LvalueRef::bind(__object),
                    LvalueRef::bind(&mut __tmp_121),
                )
            }
        };
    }
    pub unsafe fn root_name(this: LvalueRef<Const<Self>>, __return: *mut std_filesystem_path) {
        let this = this.as_ptr() as *const std_filesystem_path;
        std_filesystem_path::constructor_1(__return);
        return;
    }
    pub unsafe fn root_directory(this: LvalueRef<Const<Self>>, __return: *mut std_filesystem_path) {
        let this = this.as_ptr() as *const std_filesystem_path;
        if std_filesystem_path::has_root_directory(LvalueRef::bind(this)) {
            std_filesystem_path::constructor_7(
                __return,
                c"/".as_ptr(),
                std_filesystem_path_format_auto_format,
            );
        } else {
            std_filesystem_path::constructor_1(__return);
        };
        return;
    }
    pub unsafe fn root_path(this: LvalueRef<Const<Self>>, __return: *mut std_filesystem_path) {
        let this = this.as_ptr() as *const std_filesystem_path;
        std_filesystem_path::root_directory(LvalueRef::bind(this), __return);
        return;
    }
    pub unsafe fn relative_path(this: LvalueRef<Const<Self>>, __return: *mut std_filesystem_path) {
        let this = this.as_ptr() as *const std_filesystem_path;
        {
            temporary!(__tmp_122: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_filesystem_path::constructor_4(
                __return,
                RvalueRef::bind(temporary!(
                    __tmp_122 = {
                        let mut __tmp_123 =
                            { std_filesystem_path::relative_position(LvalueRef::bind(this)) };
                        let __range = (__tmp_123)
                            ..::std::cmp::min(
                                (__tmp_123).saturating_add(usize::MAX),
                                ((*this).pathname_).len() - 1,
                            );
                        let mut __tmp1 = ((&(*this)).pathname_)[__range].to_vec();
                        __tmp1.push(0);
                        __tmp1
                    }
                )),
                std_filesystem_path_format_auto_format,
            )
        };
        return;
    }
    pub unsafe fn parent_path(this: LvalueRef<Const<Self>>, __return: *mut std_filesystem_path) {
        let this = this.as_ptr() as *const std_filesystem_path;
        if !(std_filesystem_path::has_relative_path(LvalueRef::bind(this))) {
            __return.write((*this).clone());
            return;
        }
        let mut end: usize = std_filesystem_path::filename_position(LvalueRef::bind(this));
        'loop_: while ((end) > (0_usize))
            && (((&(*this)).pathname_[(end).wrapping_sub(1_usize)] as i32)
                == (('/' as libc::c_char) as i32))
        {
            end.prefix_dec();
        }
        {
            temporary!(__tmp_124: Vec<libc::c_char> = ZeroInitialization::zero_init());
            if ((end) == (0_usize))
                && (std_filesystem_path::has_root_directory(LvalueRef::bind(this)))
            {
                std_filesystem_path::constructor_7(
                    __return,
                    c"/".as_ptr(),
                    std_filesystem_path_format_auto_format,
                );
            } else {
                std_filesystem_path::constructor_4(
                    __return,
                    RvalueRef::bind(temporary!(
                        __tmp_124 = {
                            let __range = (0_usize)
                                ..::std::cmp::min(
                                    (0_usize).saturating_add(end),
                                    ((*this).pathname_).len() - 1,
                                );
                            let mut __tmp1 = ((&(*this)).pathname_)[__range].to_vec();
                            __tmp1.push(0);
                            __tmp1
                        }
                    )),
                    std_filesystem_path_format_auto_format,
                );
            }
        };
        return;
    }
    pub unsafe fn filename(this: LvalueRef<Const<Self>>, __return: *mut std_filesystem_path) {
        let this = this.as_ptr() as *const std_filesystem_path;
        {
            temporary!(__tmp_125: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_filesystem_path::constructor_4(
                __return,
                RvalueRef::bind(temporary!(
                    __tmp_125 = {
                        let mut __tmp_126 =
                            { std_filesystem_path::filename_position(LvalueRef::bind(this)) };
                        let __range = (__tmp_126)
                            ..::std::cmp::min(
                                (__tmp_126).saturating_add(usize::MAX),
                                ((*this).pathname_).len() - 1,
                            );
                        let mut __tmp1 = ((&(*this)).pathname_)[__range].to_vec();
                        __tmp1.push(0);
                        __tmp1
                    }
                )),
                std_filesystem_path_format_auto_format,
            )
        };
        return;
    }
    pub unsafe fn stem(this: LvalueRef<Const<Self>>, __return: *mut std_filesystem_path) {
        let this = this.as_ptr() as *const std_filesystem_path;
        let start: usize = std_filesystem_path::filename_position(LvalueRef::bind(this));
        let end: usize = std_filesystem_path::extension_position(LvalueRef::bind(this));
        {
            temporary!(__tmp_127: Vec<libc::c_char> = ZeroInitialization::zero_init());
            std_filesystem_path::constructor_4(
                __return,
                RvalueRef::bind(temporary!(
                    __tmp_127 = if (end) == (usize::MAX) {
                        {
                            let __range = (start)
                                ..::std::cmp::min(
                                    (start).saturating_add(usize::MAX),
                                    ((*this).pathname_).len() - 1,
                                );
                            let mut __tmp1 = ((&(*this)).pathname_)[__range].to_vec();
                            __tmp1.push(0);
                            __tmp1
                        }
                    } else {
                        {
                            let __range = (start)
                                ..::std::cmp::min(
                                    (start).saturating_add((end).wrapping_sub(start)),
                                    ((*this).pathname_).len() - 1,
                                );
                            let mut __tmp1 = ((&(*this)).pathname_)[__range].to_vec();
                            __tmp1.push(0);
                            __tmp1
                        }
                    }
                )),
                std_filesystem_path_format_auto_format,
            )
        };
        return;
    }
    pub unsafe fn extension(this: LvalueRef<Const<Self>>, __return: *mut std_filesystem_path) {
        let this = this.as_ptr() as *const std_filesystem_path;
        let start: usize = std_filesystem_path::extension_position(LvalueRef::bind(this));
        {
            temporary!(__tmp_128: Vec<libc::c_char> = ZeroInitialization::zero_init());
            if (start) == (usize::MAX) {
                std_filesystem_path::constructor_1(__return);
            } else {
                std_filesystem_path::constructor_4(
                    __return,
                    RvalueRef::bind(temporary!(
                        __tmp_128 = {
                            let __range = (start)
                                ..::std::cmp::min(
                                    (start).saturating_add(usize::MAX),
                                    ((*this).pathname_).len() - 1,
                                );
                            let mut __tmp1 = ((&(*this)).pathname_)[__range].to_vec();
                            __tmp1.push(0);
                            __tmp1
                        }
                    )),
                    std_filesystem_path_format_auto_format,
                );
            }
        };
        return;
    }
    pub unsafe fn empty(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_path;
        return ((*this).pathname_).len() <= 1;
    }
    pub unsafe fn has_root_name(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_path;
        return false;
    }
    pub unsafe fn has_root_directory(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_path;
        return (!(((*this).pathname_).len() <= 1))
            && (((&(*this)).pathname_[0_usize] as i32) == (('/' as libc::c_char) as i32));
    }
    pub unsafe fn has_root_path(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_path;
        return std_filesystem_path::has_root_directory(LvalueRef::bind(this));
    }
    pub unsafe fn has_relative_path(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_path;
        return (std_filesystem_path::relative_position(LvalueRef::bind(this)))
            != (((*this).pathname_).len() - 1);
    }
    pub unsafe fn has_parent_path(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_path;
        return {
            temporary!(__tmp_129: std_filesystem_path = ZeroInitialization::zero_init());
            !(std_filesystem_path::empty(LvalueRef::bind(
                &(*(temporary!(
                    __tmp_129,
                    std_filesystem_path::parent_path(LvalueRef::bind(this), &raw mut __tmp_129,)
                ))),
            )))
        };
    }
    pub unsafe fn has_filename(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_path;
        return (std_filesystem_path::filename_position(LvalueRef::bind(this)))
            != (((*this).pathname_).len() - 1);
    }
    pub unsafe fn has_stem(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_path;
        return std_filesystem_path::has_filename(LvalueRef::bind(this));
    }
    pub unsafe fn has_extension(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_path;
        return (std_filesystem_path::extension_position(LvalueRef::bind(this))) != (usize::MAX);
    }
    pub unsafe fn is_absolute(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_path;
        return std_filesystem_path::has_root_directory(LvalueRef::bind(this));
    }
    pub unsafe fn is_relative(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_path;
        return !(std_filesystem_path::has_root_directory(LvalueRef::bind(this)));
    }
    pub unsafe fn lexically_proximate(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_filesystem_path,
        base: LvalueRef<Const<std_filesystem_path>>,
    ) {
        let this = this.as_ptr() as *const std_filesystem_path;
        let base = base.as_ptr() as *const std_filesystem_path;
        object!(result, std_filesystem_path, |result| {
            std_filesystem_path::lexically_relative(
                LvalueRef::bind(this),
                result,
                LvalueRef::bind(base),
            )
        });
        __return.write(
            (*if std_filesystem_path::empty(LvalueRef::bind(&raw const result)) {
                &(*this) as *const std_filesystem_path
            } else {
                &result as *const std_filesystem_path
            })
            .clone(),
        );
        return;
    }
    pub unsafe fn __cpp2rust_quoted(
        this: LvalueRef<Const<Self>>,
        __return: *mut Vec<libc::c_char>,
    ) {
        let this = this.as_ptr() as *const std_filesystem_path;
        let mut result: Vec<libc::c_char> = vec!['\"' as libc::c_char; (1_usize) as usize]
            .iter()
            .cloned()
            .chain(std::iter::once(0))
            .collect::<Vec<_>>();
        let _dtor_result = DestroyGuard::new(&raw mut result);
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < (((*this).pathname_).len() - 1) {
                'for_body: {
                    if (((&(*this)).pathname_[i] as i32) == (('\"' as libc::c_char) as i32))
                        || (((&(*this)).pathname_[i] as i32) == (('\\' as libc::c_char) as i32))
                    {
                        {
                            (result).pop();
                            (result).push('\\' as libc::c_char);
                            (result).push(0)
                        };
                    }
                    {
                        let mut __tmp_130 = { (&(*this)).pathname_[i] };
                        (result).pop();
                        (result).push(__tmp_130);
                        (result).push(0)
                    };
                }
                i.prefix_inc();
            }
        }
        {
            (result).pop();
            (result).push('\"' as libc::c_char);
            (result).push(0)
        };
        __return.write(std::mem::replace(&mut result, vec![0]));
        return;
    }
    unsafe fn filename_position(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_filesystem_path;
        let separator: usize = ((*this).pathname_).rfind_chars(&['/' as libc::c_char], usize::MAX);
        return if (separator) == (usize::MAX) {
            0_usize
        } else {
            (separator).wrapping_add(1_usize)
        };
    }
    unsafe fn extension_position(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_filesystem_path;
        let start: usize = std_filesystem_path::filename_position(LvalueRef::bind(this));
        let dot: usize = ((*this).pathname_).rfind_chars(&['.' as libc::c_char], usize::MAX);
        if ((dot) == (usize::MAX))
            || ((dot) <= (start))
            || (((dot) == ((start).wrapping_add(1_usize)))
                && (((&(*this)).pathname_[start] as i32) == (('.' as libc::c_char) as i32))
                && (((dot).wrapping_add(1_usize)) == (((*this).pathname_).len() - 1)))
        {
            return usize::MAX;
        }
        return dot;
    }
    unsafe fn relative_position(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_filesystem_path;
        let mut position: usize = 0_usize;
        'loop_: while ((position) < (((*this).pathname_).len() - 1))
            && (((&(*this)).pathname_[position] as i32) == (('/' as libc::c_char) as i32))
        {
            position.prefix_inc();
        }
        return position;
    }
    unsafe fn __cpp2rust_encode(
        __return: *mut Vec<libc::c_char>,
        s: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
    ) {
        let s = s.as_ptr()
            as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
        let mut result: Vec<libc::c_char> = vec![0];
        let _dtor_result = DestroyGuard::new(&raw mut result);
        {
            let mut i: usize = 0_usize;
            'loop_: while   ( i ) < ( std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::size ( LvalueRef::bind(&raw const ( * s ) ) , ) )   { 'for_body: { let c : u32 =   ( * ((std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ :: operator_index_49 ( LvalueRef::bind(&raw const ( * s ) ) , i , ) ).as_ptr() as *const i32 ) ) as u32   ;
;
;
if   ( c ) < ( 128_u32 )   { {(result ).pop(); (result ).push(   c as libc::c_char    ); (result ).push(0)} ;
break 'for_body ;
} if   ( c ) < ( 2048_u32 )   { {(result ).pop(); (result ).push(   (   ( 192_u32 ) | (     ( c ) >> ( 6 )     )   ) as libc::c_char    ); (result ).push(0)} ;
} else { if   ( c ) < ( 65536_u32 )   { {(result ).pop(); (result ).push(   (   ( 224_u32 ) | (     ( c ) >> ( 12 )     )   ) as libc::c_char    ); (result ).push(0)} ;
} else { {(result ).pop(); (result ).push(   (   ( 240_u32 ) | (     ( c ) >> ( 18 )     )   ) as libc::c_char    ); (result ).push(0)} ;
{(result ).pop(); (result ).push(   (   ( 128_u32 ) | (     (     ( c ) >> ( 12 )     ) & ( 63_u32 )     )   ) as libc::c_char    ); (result ).push(0)} ;
} {(result ).pop(); (result ).push(   (   ( 128_u32 ) | (     (     ( c ) >> ( 6 )     ) & ( 63_u32 )     )   ) as libc::c_char    ); (result ).push(0)} ;
} {(result ).pop(); (result ).push(   (   ( 128_u32 ) | (     ( c ) & ( 63_u32 )     )   ) as libc::c_char    ); (result ).push(0)} ;
} i .prefix_inc() ;
}
        }
        __return.write(std::mem::replace(&mut result, vec![0]));
        return;
    }
    unsafe fn generic(this: LvalueRef<Const<Self>>, __return: *mut std_filesystem_path) {
        let this = this.as_ptr() as *const std_filesystem_path;
        let mut result: Vec<libc::c_char> = vec![0];
        let _dtor_result = DestroyGuard::new(&raw mut result);
        {
            let mut __begin2: RandomAccessIterator<libc::c_char> =
                RandomAccessIterator::Vec(((*this).pathname_).as_ptr().cast_mut());
            let mut __end2: RandomAccessIterator<libc::c_char> = RandomAccessIterator::Vec(
                ((*this).pathname_)
                    .as_ptr()
                    .add(((*this).pathname_).len() - 1)
                    .cast_mut(),
            );
            'loop_: for _ in Iterator::new(
                (&mut __begin2).bind_lvalue(),
                (&mut __end2).bind_lvalue_const(),
            ) {
                let mut c: libc::c_char =
                    *((Indirection::indirection((&mut __begin2).bind_lvalue_const())).as_ptr()
                        as *const libc::c_char);
                if ((c as i32) != (('/' as libc::c_char) as i32))
                    || ((result).len() <= 1)
                    || (((*{
                        let __n = (result).len() - 2;
                        &mut (result)[__n]
                    }) as i32)
                        != (('/' as libc::c_char) as i32))
                {
                    {
                        (result).pop();
                        (result).push(c);
                        (result).push(0)
                    };
                }
            }
        }
        std_filesystem_path::constructor_5(
            __return,
            LvalueRef::bind(&result),
            std_filesystem_path_format_auto_format,
        );
        return;
    }
}
impl MoveAssignable for std_filesystem_path {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_filesystem_path>,
    ) -> LvalueRef<std_filesystem_path> {
        let this = this.as_ptr() as *mut std_filesystem_path;
        let other = other.as_ptr() as *mut std_filesystem_path;
        if (this) != (other) {
            {
                (*this).pathname_ = std::mem::replace(&mut (*other).pathname_, vec![0]);
            };
            {
                ((*other).pathname_).clear();
                ((*other).pathname_).push(0)
            };
        }
        return LvalueRef::bind(&mut (*this));
    }
}
pub unsafe fn operator_eq_149(
    a: LvalueRef<Const<std_filesystem_path_iterator>>,
    b: LvalueRef<Const<std_filesystem_path_iterator>>,
) -> bool {
    let a = a.as_ptr() as *const std_filesystem_path_iterator;
    let b = b.as_ptr() as *const std_filesystem_path_iterator;
    return (((*a).path_) == ((*b).path_)) && (((*a).position_) == ((*b).position_));
}
pub unsafe fn operator_ne_150(
    a: LvalueRef<Const<std_filesystem_path_iterator>>,
    b: LvalueRef<Const<std_filesystem_path_iterator>>,
) -> bool {
    let a = a.as_ptr() as *const std_filesystem_path_iterator;
    let b = b.as_ptr() as *const std_filesystem_path_iterator;
    return !({
        let _a: *const std_filesystem_path_iterator = a;
        operator_eq_149(LvalueRef::bind(_a), LvalueRef::bind(b))
    });
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_filesystem_path_iterator {
    path_: *const std_filesystem_path,
    position_: usize,
    element_: std_filesystem_path,
}
impl std_filesystem_path_iterator {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).path_).write(std::ptr::null());
        (&raw mut (*this).position_).write(0_usize);
        std_filesystem_path::constructor_1(&raw mut (*this).element_);
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut p: *const std_filesystem_path,
        mut position: usize,
    ) {
        (&raw mut (*this).path_).write(p);
        (&raw mut (*this).position_).write(position);
        std_filesystem_path::constructor_1(&raw mut (*this).element_);
        std_filesystem_path_iterator::load(LvalueRef::bind(this));
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<std_filesystem_path>> {
        let this = this.as_ptr() as *const std_filesystem_path_iterator;
        return LvalueRef::bind(&(*this).element_);
    }
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *const std_filesystem_path {
        let this = this.as_ptr() as *const std_filesystem_path_iterator;
        return &(*this).element_ as *const std_filesystem_path;
    }
    pub unsafe fn operator_inc_5(this: LvalueRef<Self>) -> LvalueRef<std_filesystem_path_iterator> {
        let this = this.as_ptr() as *mut std_filesystem_path_iterator;
        let s: *const Vec<libc::c_char> =
            (std_filesystem_path::native(LvalueRef::bind(&raw const (*(*this).path_)))).as_ptr()
                as *const Vec<libc::c_char>;
        let size: usize = (*s).len() - 1;
        if (((*this).position_) < (size))
            && (((&(*s))[(*this).position_] as i32) != (('/' as libc::c_char) as i32))
        {
            (*this).position_ = (*s).find_chars(&['/' as libc::c_char], (*this).position_);
            if ((*this).position_) == (usize::MAX) {
                (*this).position_ = (size).wrapping_add(1_usize);
            } else {
                std_filesystem_path_iterator::skip_separators(
                    LvalueRef::bind(this),
                    LvalueRef::bind(s),
                );
            }
        } else if ((*this).position_) < (size) {
            std_filesystem_path_iterator::skip_separators(
                LvalueRef::bind(this),
                LvalueRef::bind(s),
            );
            if ((*this).position_) == (size) {
                (*this).position_ = (size).wrapping_add(1_usize);
            }
        } else {
            (*this).position_ = (size).wrapping_add(1_usize);
        }
        std_filesystem_path_iterator::load(LvalueRef::bind(this));
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_6(
        this: LvalueRef<Self>,
        __return: *mut std_filesystem_path_iterator,
        mut _a0: i32,
    ) {
        let this = this.as_ptr() as *mut std_filesystem_path_iterator;
        let old: *mut std_filesystem_path_iterator = __return as *mut std_filesystem_path_iterator;
        __return.write((*this).clone());
        let _returned_old = ::libcc2rs::ReturnGuard::new({
            let __object = __return;
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.add(0)));
            }
        });
        std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(&raw mut (*this)));
        _returned_old.release();
        return;
    }
    pub unsafe fn operator_dec_7(this: LvalueRef<Self>) -> LvalueRef<std_filesystem_path_iterator> {
        let this = this.as_ptr() as *mut std_filesystem_path_iterator;
        let s: *const Vec<libc::c_char> =
            (std_filesystem_path::native(LvalueRef::bind(&raw const (*(*this).path_)))).as_ptr()
                as *const Vec<libc::c_char>;
        let mut end: usize = (*this).position_;
        if (end) > ((*s).len() - 1) {
            end = (*s).len() - 1;
            if (((&(*s))[(end).wrapping_sub(1_usize)] as i32) == (('/' as libc::c_char) as i32))
                && (std_filesystem_path::has_relative_path(LvalueRef::bind(
                    &raw const (*(*this).path_),
                )))
            {
                (*this).position_ = end;
                std_filesystem_path_iterator::load(LvalueRef::bind(this));
                return LvalueRef::bind(&mut (*this));
            }
        }
        'loop_: while ((end) > (0_usize))
            && (((&(*s))[(end).wrapping_sub(1_usize)] as i32) == (('/' as libc::c_char) as i32))
        {
            end.prefix_dec();
        }
        'loop_: while ((end) > (0_usize))
            && (((&(*s))[(end).wrapping_sub(1_usize)] as i32) != (('/' as libc::c_char) as i32))
        {
            end.prefix_dec();
        }
        (*this).position_ = end;
        std_filesystem_path_iterator::load(LvalueRef::bind(this));
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_dec_8(
        this: LvalueRef<Self>,
        __return: *mut std_filesystem_path_iterator,
        mut _a0: i32,
    ) {
        let this = this.as_ptr() as *mut std_filesystem_path_iterator;
        let old: *mut std_filesystem_path_iterator = __return as *mut std_filesystem_path_iterator;
        __return.write((*this).clone());
        let _returned_old = ::libcc2rs::ReturnGuard::new({
            let __object = __return;
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.add(0)));
            }
        });
        std_filesystem_path_iterator::operator_dec_7(LvalueRef::bind(&raw mut (*this)));
        _returned_old.release();
        return;
    }
    unsafe fn skip_separators(this: LvalueRef<Self>, s: LvalueRef<Const<Vec<libc::c_char>>>) {
        let this = this.as_ptr() as *mut std_filesystem_path_iterator;
        let s = s.as_ptr() as *const Vec<libc::c_char>;
        'loop_: while (((*this).position_) < ((*s).len() - 1))
            && (((&(*s))[(*this).position_] as i32) == (('/' as libc::c_char) as i32))
        {
            (*this).position_.prefix_inc();
        }
    }
    unsafe fn load(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_filesystem_path_iterator;
        let s: *const Vec<libc::c_char> =
            (std_filesystem_path::native(LvalueRef::bind(&raw const (*(*this).path_)))).as_ptr()
                as *const Vec<libc::c_char>;
        if ((*this).position_) >= ((*s).len() - 1) {
            std_filesystem_path::clear(LvalueRef::bind(&raw mut (*this).element_));
        } else if ((&(*s))[(*this).position_] as i32) == (('/' as libc::c_char) as i32) {
            std_filesystem_path::operator_assign_22(
                LvalueRef::bind(&raw mut (*this).element_),
                c"/".as_ptr(),
            );
        } else {
            let mut end: usize = (*s).find_chars(&['/' as libc::c_char], (*this).position_);
            if (end) == (usize::MAX) {
                end = (*s).len() - 1;
            }
            {
                temporary!(__tmp_131: Vec<libc::c_char> = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_131 = {
                            let mut __tmp_132 = { (*this).position_ };
                            let __range = (__tmp_132)
                                ..::std::cmp::min(
                                    (__tmp_132)
                                        .saturating_add((end).wrapping_sub((*this).position_)),
                                    (*s).len() - 1,
                                );
                            let mut __tmp1 = (&(*s))[__range].to_vec();
                            __tmp1.push(0);
                            __tmp1
                        }
                    );
                    std_filesystem_path::operator_assign_20(
                        LvalueRef::bind(&raw mut (*this).element_),
                        RvalueRef::bind(&mut __tmp_131),
                    )
                }
            };
        }
    }
    pub unsafe fn constructor_5(this: *mut Self, _a0: RvalueRef<std_filesystem_path_iterator>) {
        let _a0 = _a0.as_ptr() as *mut std_filesystem_path_iterator;
        (&raw mut (*this).path_).write((*_a0).path_);
        (&raw mut (*this).position_).write((*_a0).position_);
        std_filesystem_path::constructor_3(
            &raw mut (*this).element_,
            RvalueRef::bind(&mut (*_a0).element_),
        );
    }
}
impl IteratorTraits for std_filesystem_path_iterator {
    type DifferenceType = isize;
    type ValueType = std_filesystem_path;
    type Pointer = *const std_filesystem_path;
    type Reference = LvalueRef<Const<std_filesystem_path>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl std_filesystem_path {
    pub unsafe fn begin(this: LvalueRef<Const<Self>>, __return: *mut std_filesystem_path_iterator) {
        let this = this.as_ptr() as *const std_filesystem_path;
        std_filesystem_path_iterator::constructor_2(
            __return,
            this,
            if std_filesystem_path::empty(LvalueRef::bind(this)) {
                1
            } else {
                0
            } as usize,
        );
        return;
    }
}
impl std_filesystem_path {
    pub unsafe fn end(this: LvalueRef<Const<Self>>, __return: *mut std_filesystem_path_iterator) {
        let this = this.as_ptr() as *const std_filesystem_path;
        std_filesystem_path_iterator::constructor_2(
            __return,
            this,
            (((*this).pathname_).len() - 1).wrapping_add(1_usize),
        );
        return;
    }
}
impl std_filesystem_path {
    pub unsafe fn compare_58(
        this: LvalueRef<Const<Self>>,
        p: LvalueRef<Const<std_filesystem_path>>,
    ) -> i32 {
        let this = this.as_ptr() as *const std_filesystem_path;
        let p = p.as_ptr() as *const std_filesystem_path;
        if (std_filesystem_path::has_root_directory(LvalueRef::bind(this)) as i32)
            != (std_filesystem_path::has_root_directory(LvalueRef::bind(&raw const (*p))) as i32)
        {
            return if std_filesystem_path::has_root_directory(LvalueRef::bind(this)) {
                1
            } else {
                -1_i32
            };
        }
        object!(a, std_filesystem_path_iterator, |a| {
            std_filesystem_path::begin(LvalueRef::bind(this), a)
        });
        object!(b, std_filesystem_path_iterator, |b| {
            std_filesystem_path::begin(LvalueRef::bind(&raw const (*p)), b)
        });
        object!(a_end, std_filesystem_path_iterator, |a_end| {
            std_filesystem_path::end(LvalueRef::bind(this), a_end)
        });
        object!(b_end, std_filesystem_path_iterator, |b_end| {
            std_filesystem_path::end(LvalueRef::bind(&raw const (*p)), b_end)
        });
        'loop_: while ({
            let _a: *const std_filesystem_path_iterator = &a;
            operator_ne_150(LvalueRef::bind(_a), LvalueRef::bind(&a_end))
        }) && ({
            let _a: *const std_filesystem_path_iterator = &b;
            operator_ne_150(LvalueRef::bind(_a), LvalueRef::bind(&b_end))
        }) {
            let order: i32 = (*((std_filesystem_path::native(LvalueRef::bind(
                &raw const (*std_filesystem_path_iterator::operator_arrow(LvalueRef::bind(
                    &raw const a,
                ))),
            )))
            .as_ptr() as *const Vec<libc::c_char>))
                .compare_chars(
                    (*((std_filesystem_path::native(LvalueRef::bind(
                        &raw const (*std_filesystem_path_iterator::operator_arrow(
                            LvalueRef::bind(&raw const b),
                        )),
                    )))
                    .as_ptr() as *const Vec<libc::c_char>))
                        .chars(),
                ) as i32;
            if (order) != (0) {
                return order;
            }
            std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(&raw mut a));
            std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(&raw mut b));
        }
        return if {
            let _a: *const std_filesystem_path_iterator = &a;
            operator_ne_150(LvalueRef::bind(_a), LvalueRef::bind(&a_end))
        } {
            1
        } else {
            if {
                let _a: *const std_filesystem_path_iterator = &b;
                operator_ne_150(LvalueRef::bind(_a), LvalueRef::bind(&b_end))
            } {
                -1_i32
            } else {
                0
            }
        };
    }
}
impl std_filesystem_path {
    pub unsafe fn lexically_normal(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_filesystem_path,
    ) {
        let this = this.as_ptr() as *const std_filesystem_path;
        if std_filesystem_path::empty(LvalueRef::bind(this)) {
            std_filesystem_path::constructor_1(__return);
            return;
        }
        let absolute: bool = std_filesystem_path::has_root_directory(LvalueRef::bind(this));
        object!(names, CxxVector<Vec<libc::c_char>>, |names| {
            Constructor::construct(names, ())
        });
        let mut is_directory: bool = false;
        {
            object!(it, std_filesystem_path_iterator, |it| {
                std_filesystem_path::begin(LvalueRef::bind(this), it)
            });
            'loop_: while {
                temporary!(__tmp_133: std_filesystem_path_iterator = ZeroInitialization::zero_init());
                {
                    let _a: *const std_filesystem_path_iterator = &it;
                    temporary!(
                        __tmp_133,
                        std_filesystem_path::end(LvalueRef::bind(this), &raw mut __tmp_133,)
                    );
                    operator_ne_150(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_133))
                }
            } {
                'for_body: {
                    let name: *const Vec<libc::c_char> =
                        (std_filesystem_path::native(LvalueRef::bind(
                            &raw const (*std_filesystem_path_iterator::operator_arrow(
                                LvalueRef::bind(&raw const it),
                            )),
                        )))
                        .as_ptr() as *const Vec<libc::c_char>;
                    if (*name) == {
                        std::slice::from_raw_parts(
                            c"/".as_ptr(),
                            (0..).take_while(|&i| *(c"/".as_ptr()).add(i) != 0).count() + 1,
                        )
                        .to_vec()
                    } {
                        break 'for_body;
                    }
                    if ((*name).len() <= 1)
                        || ((*name) == {
                            std::slice::from_raw_parts(
                                c".".as_ptr(),
                                (0..).take_while(|&i| *(c".".as_ptr()).add(i) != 0).count() + 1,
                            )
                            .to_vec()
                        })
                    {
                        is_directory = true;
                    } else if (*name) != {
                        std::slice::from_raw_parts(
                            c"..".as_ptr(),
                            (0..).take_while(|&i| *(c"..".as_ptr()).add(i) != 0).count() + 1,
                        )
                        .to_vec()
                    } {
                        CxxVector::push_back(
                            (&mut names).bind_lvalue(),
                            (name).bind_lvalue_const(),
                        );
                        is_directory = false;
                    } else if (!((names).empty()))
                        && ((*(names).back()) != {
                            std::slice::from_raw_parts(
                                c"..".as_ptr(),
                                (0..).take_while(|&i| *(c"..".as_ptr()).add(i) != 0).count() + 1,
                            )
                            .to_vec()
                        })
                    {
                        CxxVector::pop_back((&mut names).bind_lvalue());
                        is_directory = true;
                    } else if !(absolute) {
                        CxxVector::push_back(
                            (&mut names).bind_lvalue(),
                            (name).bind_lvalue_const(),
                        );
                        is_directory = false;
                    }
                }
                std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(&raw mut it));
            }
        }
        let mut result: Vec<libc::c_char> = {
            let mut __tmp_134 = {
                if absolute {
                    c"/".as_ptr()
                } else {
                    c"".as_ptr()
                }
            };
            std::slice::from_raw_parts(
                __tmp_134,
                (0..).take_while(|&i| *(__tmp_134).add(i) != 0).count() + 1,
            )
            .to_vec()
        };
        let _dtor_result = DestroyGuard::new(&raw mut result);
        {
            let mut i: usize = 0_usize;
            'loop_: while (i) < ((names).size()) {
                'for_body: {
                    if (i) > (0_usize) {
                        {
                            (result).pop();
                            (result).push('/' as libc::c_char);
                            (result).push(0)
                        };
                    }
                    {
                        (result).append_chars((*(names).element(i)).chars());
                    };
                }
                i.prefix_inc();
            }
        }
        if (is_directory)
            && (!((names).empty()))
            && ((*(names).back()) != {
                std::slice::from_raw_parts(
                    c"..".as_ptr(),
                    (0..).take_while(|&i| *(c"..".as_ptr()).add(i) != 0).count() + 1,
                )
                .to_vec()
            })
        {
            {
                (result).pop();
                (result).push('/' as libc::c_char);
                (result).push(0)
            };
        }
        if (result).len() <= 1 {
            std_filesystem_path::constructor_7(
                __return,
                c".".as_ptr(),
                std_filesystem_path_format_auto_format,
            );
        } else {
            std_filesystem_path::constructor_5(
                __return,
                LvalueRef::bind(&result),
                std_filesystem_path_format_auto_format,
            );
        };
        return;
    }
}
impl std_filesystem_path {
    pub unsafe fn lexically_relative(
        this: LvalueRef<Const<Self>>,
        __return: *mut std_filesystem_path,
        base: LvalueRef<Const<std_filesystem_path>>,
    ) {
        let this = this.as_ptr() as *const std_filesystem_path;
        let base = base.as_ptr() as *const std_filesystem_path;
        if (std_filesystem_path::is_absolute(LvalueRef::bind(this)) as i32)
            != (std_filesystem_path::is_absolute(LvalueRef::bind(&raw const (*base))) as i32)
        {
            std_filesystem_path::constructor_1(__return);
            return;
        }
        object!(a, std_filesystem_path_iterator, |a| {
            std_filesystem_path::begin(LvalueRef::bind(this), a)
        });
        object!(b, std_filesystem_path_iterator, |b| {
            std_filesystem_path::begin(LvalueRef::bind(&raw const (*base)), b)
        });
        object!(a_end, std_filesystem_path_iterator, |a_end| {
            std_filesystem_path::end(LvalueRef::bind(this), a_end)
        });
        object!(b_end, std_filesystem_path_iterator, |b_end| {
            std_filesystem_path::end(LvalueRef::bind(&raw const (*base)), b_end)
        });
        'loop_: while ({
            let _a: *const std_filesystem_path_iterator = &a;
            operator_ne_150(LvalueRef::bind(_a), LvalueRef::bind(&a_end))
        }) && ({
            let _a: *const std_filesystem_path_iterator = &b;
            operator_ne_150(LvalueRef::bind(_a), LvalueRef::bind(&b_end))
        }) && ({
            let _a: *const std_filesystem_path =
                &(*((std_filesystem_path_iterator::operator_deref(LvalueRef::bind(&raw const a)))
                    .as_ptr() as *const std_filesystem_path));
            let _b: *const std_filesystem_path =
                &(*((std_filesystem_path_iterator::operator_deref(LvalueRef::bind(&raw const b)))
                    .as_ptr() as *const std_filesystem_path));
            operator_eq_140(LvalueRef::bind(_a), LvalueRef::bind(_b))
        }) {
            std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(&raw mut a));
            std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(&raw mut b));
        }
        if ({
            let _a: *const std_filesystem_path_iterator = &a;
            operator_eq_149(LvalueRef::bind(_a), LvalueRef::bind(&a_end))
        }) && ({
            let _a: *const std_filesystem_path_iterator = &b;
            operator_eq_149(LvalueRef::bind(_a), LvalueRef::bind(&b_end))
        }) {
            std_filesystem_path::constructor_7(
                __return,
                c".".as_ptr(),
                std_filesystem_path_format_auto_format,
            );
            return;
        }
        let mut depth: i32 = 0;
        'loop_: while {
            let _a: *const std_filesystem_path_iterator = &b;
            operator_ne_150(LvalueRef::bind(_a), LvalueRef::bind(&b_end))
        } {
            'for_body: {
                if (*((std_filesystem_path::native(LvalueRef::bind(
                    &raw const (*std_filesystem_path_iterator::operator_arrow(LvalueRef::bind(
                        &raw const b,
                    ))),
                )))
                .as_ptr() as *const Vec<libc::c_char>))
                    == {
                        std::slice::from_raw_parts(
                            c"..".as_ptr(),
                            (0..).take_while(|&i| *(c"..".as_ptr()).add(i) != 0).count() + 1,
                        )
                        .to_vec()
                    }
                {
                    depth.prefix_dec();
                } else if (!(std_filesystem_path::empty(LvalueRef::bind(
                    &raw const (*std_filesystem_path_iterator::operator_arrow(LvalueRef::bind(
                        &raw const b,
                    ))),
                )))) && ((*((std_filesystem_path::native(LvalueRef::bind(
                    &raw const (*std_filesystem_path_iterator::operator_arrow(LvalueRef::bind(
                        &raw const b,
                    ))),
                )))
                .as_ptr() as *const Vec<libc::c_char>))
                    != {
                        std::slice::from_raw_parts(
                            c".".as_ptr(),
                            (0..).take_while(|&i| *(c".".as_ptr()).add(i) != 0).count() + 1,
                        )
                        .to_vec()
                    })
                {
                    depth.prefix_inc();
                }
            }
            std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(&raw mut b));
        }
        if ((depth) == (0))
            && (({
                let _a: *const std_filesystem_path_iterator = &a;
                operator_eq_149(LvalueRef::bind(_a), LvalueRef::bind(&a_end))
            }) || (std_filesystem_path::empty(LvalueRef::bind(
                &raw const (*std_filesystem_path_iterator::operator_arrow(LvalueRef::bind(
                    &raw const a,
                ))),
            ))))
        {
            std_filesystem_path::constructor_7(
                __return,
                c".".as_ptr(),
                std_filesystem_path_format_auto_format,
            );
            return;
        }
        let result: *mut std_filesystem_path = __return as *mut std_filesystem_path;
        std_filesystem_path::constructor_1(__return);
        let _returned_result = ::libcc2rs::ReturnGuard::new({
            let __object = __return;
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.add(0)));
            }
        });
        if (depth) >= (0) {
            'loop_: while (depth) > (0) {
                'for_body: {
                    {
                        temporary!(__tmp_135: std_filesystem_path = ZeroInitialization::zero_init());
                        {
                            temporary!(
                                __tmp_135,
                                std_filesystem_path::constructor_7(
                                    &raw mut __tmp_135,
                                    c"..".as_ptr(),
                                    std_filesystem_path_format_auto_format
                                )
                            );
                            std_filesystem_path::operator_div_assign(
                                LvalueRef::bind(&raw mut (*result)),
                                LvalueRef::bind(&mut __tmp_135),
                            )
                        }
                    };
                }
                depth.prefix_dec();
            }
            'loop_: while {
                let _a: *const std_filesystem_path_iterator = &a;
                operator_ne_150(LvalueRef::bind(_a), LvalueRef::bind(&a_end))
            } {
                'for_body: {
                    std_filesystem_path::operator_div_assign(
                        LvalueRef::bind(&raw mut (*result)),
                        LvalueRef::bind(
                            &(*((std_filesystem_path_iterator::operator_deref(LvalueRef::bind(
                                &raw const a,
                            )))
                            .as_ptr()
                                as *const std_filesystem_path)),
                        ),
                    );
                }
                std_filesystem_path_iterator::operator_inc_5(LvalueRef::bind(&raw mut a));
            }
        }
        _returned_result.release();
        return;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_filesystem_filesystem_error___state {
    pub path1: std_filesystem_path,
    pub path2: std_filesystem_path,
    pub what: Vec<libc::c_char>,
}
impl std_filesystem_filesystem_error___state {
    pub unsafe fn constructor_1(
        this: *mut Self,
        p1: LvalueRef<Const<std_filesystem_path>>,
        p2: LvalueRef<Const<std_filesystem_path>>,
        text: LvalueRef<Const<Vec<libc::c_char>>>,
    ) {
        let p1 = p1.as_ptr() as *const std_filesystem_path;
        let p2 = p2.as_ptr() as *const std_filesystem_path;
        let text = text.as_ptr() as *const Vec<libc::c_char>;
        (&raw mut (*this).path1).write((*p1).clone());
        (&raw mut (*this).path2).write((*p2).clone());
        (&raw mut (*this).what).write((*text).clone());
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: RvalueRef<std_filesystem_filesystem_error___state>,
    ) {
        let _a0 = _a0.as_ptr() as *mut std_filesystem_filesystem_error___state;
        std_filesystem_path::constructor_3(
            &raw mut (*this).path1,
            RvalueRef::bind(&mut (*_a0).path1),
        );
        std_filesystem_path::constructor_3(
            &raw mut (*this).path2,
            RvalueRef::bind(&mut (*_a0).path2),
        );
        (&raw mut (*this).what).write(std::mem::replace(&mut (*_a0).what, vec![0]));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise, MoveAssignable)]
#[virtual_delete]
#[memberwise(copy_assign)]
pub struct std_filesystem_filesystem_error {
    pub __base: std_system_error,
    state_: std_shared_ptr_const_std_filesystem_filesystem_error___state_,
}
impl std_filesystem_filesystem_error {
    const __VTABLE_0: std_exception_VTable = std_exception_VTable {
        __type: TypeInfo::of::<std_filesystem_filesystem_error>(
            c"NSt10filesystem16filesystem_errorE",
        ),
        __cast: |__this, __type| unsafe {
            let __p = derived_ptr!(
                __this,
                std_filesystem_filesystem_error,
                __base.__base.__base
            ) as *mut std_filesystem_filesystem_error;
            if __type == ::std::any::TypeId::of::<()>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_filesystem_filesystem_error>() {
                return __p.cast();
            }
            if __type == ::std::any::TypeId::of::<std_system_error>() {
                return (base_ptr!(__p, __base) as *mut std_system_error).cast();
            }
            if __type == ::std::any::TypeId::of::<std_runtime_error>() {
                return (base_ptr!(__p, __base.__base) as *mut std_runtime_error).cast();
            }
            ::core::ptr::null_mut()
        },
        __delete: |__this| unsafe {
            let __p = derived_ptr!(
                __this,
                std_filesystem_filesystem_error,
                __base.__base.__base
            ) as *mut std_filesystem_filesystem_error;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
            ::std::mem::drop(Box::from_raw(__p));
        },
        __destroy: |__this| unsafe {
            let __p = derived_ptr!(
                __this,
                std_filesystem_filesystem_error,
                __base.__base.__base
            ) as *mut std_filesystem_filesystem_error;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        what: |__this| unsafe {
            std_filesystem_filesystem_error::what(LvalueRef::bind(derived_ptr!(
                __this.as_ptr() as *const std_exception,
                std_filesystem_filesystem_error,
                __base.__base.__base
            )
                as *const std_filesystem_filesystem_error))
        },
    };
    pub unsafe fn what_virtual(
        this: LvalueRef<Const<std_filesystem_filesystem_error>>,
    ) -> *const libc::c_char {
        std_exception::what_virtual(LvalueRef::bind(base_ptr!(
            this.as_ptr() as *const std_filesystem_filesystem_error,
            __base.__base.__base
        ) as *const std_exception))
    }
}
impl std_filesystem_filesystem_error {
    unsafe fn delete_virtual(__p: *mut std_filesystem_filesystem_error) {
        let __p = base_ptr!(__p, __base.__base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__delete;
        __f(__p);
    }
}
impl std_filesystem_filesystem_error {
    unsafe fn destroy_virtual(this: LvalueRef<std_filesystem_filesystem_error>) {
        let __p = this.as_ptr() as *mut std_filesystem_filesystem_error;
        let __p = base_ptr!(__p, __base.__base.__base) as *mut std_exception;
        let __f = (*__p).__vptr.get().__destroy;
        __f(__p);
    }
}
impl std_filesystem_filesystem_error {
    pub unsafe fn constructor_1(
        this: *mut Self,
        what: LvalueRef<Const<Vec<libc::c_char>>>,
        mut ec: std_error_code,
    ) {
        let what = what.as_ptr() as *const Vec<libc::c_char>;
        std_system_error::constructor_2(&raw mut (*this).__base, ec, LvalueRef::bind(what));
        (&raw mut (*this).__base.__base.__base.__vptr)
            .write(VPtr::new(&std_filesystem_filesystem_error::__VTABLE_0));
        {
            temporary!(__tmp_137: std_filesystem_path = ZeroInitialization::zero_init());
            temporary!(__tmp_138: std_filesystem_path = ZeroInitialization::zero_init());
            temporary!(__tmp_141: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_139: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_136: std_shared_ptr_std_filesystem_filesystem_error___state_ = ZeroInitialization::zero_init());
            std_shared_ptr_const_std_filesystem_filesystem_error___state_::constructor_12_1(
                &raw mut (*this).state_,
                RvalueRef::bind(temporary!(__tmp_136, {
                    temporary!(
                        __tmp_137,
                        std_filesystem_path::constructor_1(&raw mut __tmp_137)
                    );
                    temporary!(
                        __tmp_138,
                        std_filesystem_path::constructor_1(&raw mut __tmp_138)
                    );
                    temporary!(
                        __tmp_139 = match (
                            temporary!(
                                __tmp_141 = std::slice::from_raw_parts(
                                    c"filesystem error: ".as_ptr(),
                                    (0..)
                                        .take_while(
                                            |&i| *(c"filesystem error: ".as_ptr()).add(i) != 0
                                        )
                                        .count()
                                        + 1
                                )
                                .to_vec()
                            ) as *mut Vec<libc::c_char>,
                            {
                                std_runtime_error::what(LvalueRef::bind(
                                    &raw const (*this).__base.__base,
                                ))
                            },
                        ) {
                            (__tmp_140, mut __tmp_142) => {
                                {
                                    let mut __tmp2 = std::mem::replace(&mut (*__tmp_140), vec![0]);
                                    __tmp2.pop();
                                    __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                                        __tmp_142,
                                        (0..).position(|i| *(__tmp_142).add(i) == 0).unwrap(),
                                    ));
                                    __tmp2.push(0);
                                    __tmp2
                                }
                            }
                        }
                    );
                    make_shared_29(
                        &raw mut __tmp_136,
                        RvalueRef::bind(&mut __tmp_137),
                        RvalueRef::bind(&mut __tmp_138),
                        RvalueRef::bind(&mut __tmp_139),
                    )
                })),
            )
        };
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        what: LvalueRef<Const<Vec<libc::c_char>>>,
        p1: LvalueRef<Const<std_filesystem_path>>,
        mut ec: std_error_code,
    ) {
        let what = what.as_ptr() as *const Vec<libc::c_char>;
        let p1 = p1.as_ptr() as *const std_filesystem_path;
        std_system_error::constructor_2(&raw mut (*this).__base, ec, LvalueRef::bind(what));
        (&raw mut (*this).__base.__base.__base.__vptr)
            .write(VPtr::new(&std_filesystem_filesystem_error::__VTABLE_0));
        {
            temporary!(__tmp_144: std_filesystem_path = ZeroInitialization::zero_init());
            temporary!(__tmp_147: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_145: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_143: std_shared_ptr_std_filesystem_filesystem_error___state_ = ZeroInitialization::zero_init());
            std_shared_ptr_const_std_filesystem_filesystem_error___state_::constructor_12_1(
                &raw mut (*this).state_,
                RvalueRef::bind(temporary!(__tmp_143, {
                    let _args_0: *const std_filesystem_path = p1;
                    temporary!(
                        __tmp_144,
                        std_filesystem_path::constructor_1(&raw mut __tmp_144)
                    );
                    temporary!(
                        __tmp_145 = {
                            let mut __tmp2 = {
                                let mut __s = {
                                    let mut __tmp2 = match (
                                        temporary!(
                                            __tmp_147 = std::slice::from_raw_parts(
                                                c"filesystem error: ".as_ptr(),
                                                (0..)
                                                    .take_while(|&i| *(c"filesystem error: "
                                                        .as_ptr())
                                                    .add(i)
                                                        != 0)
                                                    .count()
                                                    + 1
                                            )
                                            .to_vec()
                                        )
                                            as *mut Vec<libc::c_char>,
                                        {
                                            std_runtime_error::what(LvalueRef::bind(
                                                &raw const (*this).__base.__base,
                                            ))
                                        },
                                    ) {
                                        (__tmp_146, mut __tmp_148) => {
                                            let mut __tmp2 =
                                                std::mem::replace(&mut (*__tmp_146), vec![0]);
                                            __tmp2.pop();
                                            __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                                                __tmp_148,
                                                (0..)
                                                    .position(|i| *(__tmp_148).add(i) == 0)
                                                    .unwrap(),
                                            ));
                                            __tmp2.push(0);
                                            __tmp2
                                        }
                                    };
                                    __tmp2.pop();
                                    __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                                        c" [".as_ptr(),
                                        (0..).position(|i| *(c" [".as_ptr()).add(i) == 0).unwrap(),
                                    ));
                                    __tmp2.push(0);
                                    __tmp2
                                };
                                __s.append_chars(
                                    (*((std_filesystem_path::native(LvalueRef::bind(
                                        &raw const (*p1),
                                    )))
                                    .as_ptr()
                                        as *const Vec<libc::c_char>))
                                        .chars(),
                                );
                                __s
                            };
                            __tmp2.pop();
                            __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                                c"]".as_ptr(),
                                (0..).position(|i| *(c"]".as_ptr()).add(i) == 0).unwrap(),
                            ));
                            __tmp2.push(0);
                            __tmp2
                        }
                    );
                    make_shared_30(
                        &raw mut __tmp_143,
                        LvalueRef::bind(_args_0),
                        RvalueRef::bind(&mut __tmp_144),
                        RvalueRef::bind(&mut __tmp_145),
                    )
                })),
            )
        };
    }
    pub unsafe fn constructor_3(
        this: *mut Self,
        what: LvalueRef<Const<Vec<libc::c_char>>>,
        p1: LvalueRef<Const<std_filesystem_path>>,
        p2: LvalueRef<Const<std_filesystem_path>>,
        mut ec: std_error_code,
    ) {
        let what = what.as_ptr() as *const Vec<libc::c_char>;
        let p1 = p1.as_ptr() as *const std_filesystem_path;
        let p2 = p2.as_ptr() as *const std_filesystem_path;
        std_system_error::constructor_2(&raw mut (*this).__base, ec, LvalueRef::bind(what));
        (&raw mut (*this).__base.__base.__base.__vptr)
            .write(VPtr::new(&std_filesystem_filesystem_error::__VTABLE_0));
        {
            temporary!(__tmp_152: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_150: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_149: std_shared_ptr_std_filesystem_filesystem_error___state_ = ZeroInitialization::zero_init());
            std_shared_ptr_const_std_filesystem_filesystem_error___state_::constructor_12_1(
                &raw mut (*this).state_,
                RvalueRef::bind(temporary!(__tmp_149, {
                    let _args_0: *const std_filesystem_path = p1;
                    let _args_1: *const std_filesystem_path = p2;
                    temporary!(
                        __tmp_150 = {
                            let mut __tmp2 = {
                                let mut __s = {
                                    let mut __tmp2 = {
                                        let mut __s = {
                                            let mut __tmp2 = match (
                                                temporary!(
                                                    __tmp_152 = std::slice::from_raw_parts(
                                                        c"filesystem error: ".as_ptr(),
                                                        (0..)
                                                            .take_while(|&i| {
                                                                *(c"filesystem error: ".as_ptr())
                                                                    .add(i)
                                                                    != 0
                                                            })
                                                            .count()
                                                            + 1
                                                    )
                                                    .to_vec()
                                                )
                                                    as *mut Vec<libc::c_char>,
                                                {
                                                    std_runtime_error::what(LvalueRef::bind(
                                                        &raw const (*this).__base.__base,
                                                    ))
                                                },
                                            ) {
                                                (__tmp_151, mut __tmp_153) => {
                                                    let mut __tmp2 = std::mem::replace(
                                                        &mut (*__tmp_151),
                                                        vec![0],
                                                    );
                                                    __tmp2.pop();
                                                    __tmp2.extend_from_slice(
                                                        ::std::slice::from_raw_parts(
                                                            __tmp_153,
                                                            (0..)
                                                                .position(|i| {
                                                                    *(__tmp_153).add(i) == 0
                                                                })
                                                                .unwrap(),
                                                        ),
                                                    );
                                                    __tmp2.push(0);
                                                    __tmp2
                                                }
                                            };
                                            __tmp2.pop();
                                            __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                                                c" [".as_ptr(),
                                                (0..)
                                                    .position(|i| *(c" [".as_ptr()).add(i) == 0)
                                                    .unwrap(),
                                            ));
                                            __tmp2.push(0);
                                            __tmp2
                                        };
                                        __s.append_chars(
                                            (*((std_filesystem_path::native(LvalueRef::bind(
                                                &raw const (*p1),
                                            )))
                                            .as_ptr()
                                                as *const Vec<libc::c_char>))
                                                .chars(),
                                        );
                                        __s
                                    };
                                    __tmp2.pop();
                                    __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                                        c"] [".as_ptr(),
                                        (0..).position(|i| *(c"] [".as_ptr()).add(i) == 0).unwrap(),
                                    ));
                                    __tmp2.push(0);
                                    __tmp2
                                };
                                __s.append_chars(
                                    (*((std_filesystem_path::native(LvalueRef::bind(
                                        &raw const (*p2),
                                    )))
                                    .as_ptr()
                                        as *const Vec<libc::c_char>))
                                        .chars(),
                                );
                                __s
                            };
                            __tmp2.pop();
                            __tmp2.extend_from_slice(::std::slice::from_raw_parts(
                                c"]".as_ptr(),
                                (0..).position(|i| *(c"]".as_ptr()).add(i) == 0).unwrap(),
                            ));
                            __tmp2.push(0);
                            __tmp2
                        }
                    );
                    make_shared_31(
                        &raw mut __tmp_149,
                        LvalueRef::bind(_args_0),
                        LvalueRef::bind(_args_1),
                        RvalueRef::bind(&mut __tmp_150),
                    )
                })),
            )
        };
    }
    pub unsafe fn constructor_4(
        this: *mut Self,
        _a0: LvalueRef<Const<std_filesystem_filesystem_error>>,
    ) {
        let _a0 = _a0.as_ptr() as *const std_filesystem_filesystem_error;
        std_system_error::constructor_8(&raw mut (*this).__base, LvalueRef::bind(&(*_a0).__base));
        (&raw mut (*this).__base.__base.__base.__vptr)
            .write(VPtr::new(&std_filesystem_filesystem_error::__VTABLE_0));
        std_shared_ptr_const_std_filesystem_filesystem_error___state_::constructor_9(
            &raw mut (*this).state_,
            LvalueRef::bind(&(*_a0).state_),
        );
    }
    pub unsafe fn path1(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_filesystem_path>> {
        let this = this.as_ptr() as *const std_filesystem_filesystem_error;
        return LvalueRef::bind(
            &(*std_shared_ptr_const_std_filesystem_filesystem_error___state_::operator_arrow(
                LvalueRef::bind(&raw const (*this).state_),
            ))
            .path1,
        );
    }
    pub unsafe fn path2(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_filesystem_path>> {
        let this = this.as_ptr() as *const std_filesystem_filesystem_error;
        return LvalueRef::bind(
            &(*std_shared_ptr_const_std_filesystem_filesystem_error___state_::operator_arrow(
                LvalueRef::bind(&raw const (*this).state_),
            ))
            .path2,
        );
    }
    pub unsafe fn what(this: LvalueRef<Const<Self>>) -> *const libc::c_char {
        let this = this.as_ptr() as *const std_filesystem_filesystem_error;
        return ((*std_shared_ptr_const_std_filesystem_filesystem_error___state_::operator_arrow(
            LvalueRef::bind(&raw const (*this).state_),
        ))
        .what)
            .as_ptr();
    }
}
impl std_filesystem_path {
    unsafe fn __cpp2rust_decode(
        __return: *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        s: LvalueRef<Const<Vec<libc::c_char>>>,
    ) {
        let s = s.as_ptr() as *const Vec<libc::c_char>;
        let result: *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__  = __return as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ ;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1(
            __return,
        );
        let _returned_result = ::libcc2rs::ReturnGuard::new({
            let __object = __return;
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.add(0)));
            }
        });
        let mut i: usize = 0_usize;
        'loop_: while (i) < ((*s).len() - 1) {
            let first: u32 = ((&(*s))[i] as u8) as u32;
            let length: usize = if (first) < (128_u32) {
                1
            } else {
                if (first) < (194_u32) {
                    0
                } else {
                    if (first) < (224_u32) {
                        2
                    } else {
                        if (first) < (240_u32) {
                            3
                        } else {
                            if (first) < (245_u32) { 4 } else { 0 }
                        }
                    }
                }
            } as usize;
            let mut c: u32 = if (length) == (1_usize) {
                first
            } else {
                (first) & ((255_u32) >> ((length).wrapping_add(1_usize)))
            };
            let mut valid: bool =
                ((length) != (0_usize)) && (((i).wrapping_add(length)) <= ((*s).len() - 1));
            {
                let mut j: usize = 1_usize;
                'loop_: while (valid) && ((j) < (length)) {
                    'for_body: {
                        let next: u32 = ((&(*s))[(i).wrapping_add(j)] as u8) as u32;
                        valid = ((next) & (192_u32)) == (128_u32);
                        c = ((c) << (6)) | ((next) & (63_u32));
                    }
                    j.prefix_inc();
                }
            }
            if (!(valid))
                || (((length) == (3_usize))
                    && (((c) < (2048_u32)) || (((c) >= (55296_u32)) && ((c) < (57344_u32)))))
                || (((length) == (4_usize)) && (((c) < (65536_u32)) || ((c) > (1114111_u32))))
            {
                {
                    temporary!(__tmp_154: Vec<libc::c_char> = ZeroInitialization::zero_init());
                    ::libcc2rs::throw_unsafe(
                        {
                            let __p: *mut std_filesystem_filesystem_error =
                                Box::leak(Box::new(<std_filesystem_filesystem_error>::zero_init()));
                            std_filesystem_filesystem_error::constructor_1(
                                __p,
                                LvalueRef::bind(temporary!(
                                    __tmp_154 = std::slice::from_raw_parts(
                                        c"Cannot convert character sequence".as_ptr(),
                                        (0..)
                                            .take_while(|&i| *(c"Cannot convert character sequence"
                                                .as_ptr())
                                            .add(i)
                                                != 0)
                                            .count()
                                            + 1
                                    )
                                    .to_vec()
                                )),
                                make_error_code_25(std_errc_illegal_byte_sequence),
                            );
                            __p
                        },
                        "filesystem_error",
                        [
                            ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                            ("St12system_error", |__p| {
                                Box::new(base_ptr!(__p, __base) as *mut std_system_error)
                            }),
                            ("St13runtime_error", |__p| {
                                Box::new(base_ptr!(__p, __base.__base) as *mut std_runtime_error)
                            }),
                            ("St9exception", |__p| {
                                Box::new(base_ptr!(__p, __base.__base.__base) as *mut std_exception)
                            }),
                        ],
                    )
                };
            }
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back(
                LvalueRef::bind(&raw mut (*result)),
                c as i32,
            );
            i = (i).wrapping_add(length);
        }
        _returned_result.release();
        return;
    }
}
pub type std_filesystem_file_type = i8;
pub const std_filesystem_file_type_none: std_filesystem_file_type = 0;
pub const std_filesystem_file_type_not_found: std_filesystem_file_type = -1;
pub const std_filesystem_file_type_regular: std_filesystem_file_type = 1;
pub const std_filesystem_file_type_directory: std_filesystem_file_type = 2;
pub const std_filesystem_file_type_symlink: std_filesystem_file_type = 3;
pub const std_filesystem_file_type_block: std_filesystem_file_type = 4;
pub const std_filesystem_file_type_character: std_filesystem_file_type = 5;
pub const std_filesystem_file_type_fifo: std_filesystem_file_type = 6;
pub const std_filesystem_file_type_socket: std_filesystem_file_type = 7;
pub const std_filesystem_file_type_unknown: std_filesystem_file_type = 8;
pub type std_filesystem_perms = u32;
pub const std_filesystem_perms_none: std_filesystem_perms = 0;
pub const std_filesystem_perms_owner_read: std_filesystem_perms = 256;
pub const std_filesystem_perms_owner_write: std_filesystem_perms = 128;
pub const std_filesystem_perms_owner_exec: std_filesystem_perms = 64;
pub const std_filesystem_perms_owner_all: std_filesystem_perms = 448;
pub const std_filesystem_perms_group_read: std_filesystem_perms = 32;
pub const std_filesystem_perms_group_write: std_filesystem_perms = 16;
pub const std_filesystem_perms_group_exec: std_filesystem_perms = 8;
pub const std_filesystem_perms_group_all: std_filesystem_perms = 56;
pub const std_filesystem_perms_others_read: std_filesystem_perms = 4;
pub const std_filesystem_perms_others_write: std_filesystem_perms = 2;
pub const std_filesystem_perms_others_exec: std_filesystem_perms = 1;
pub const std_filesystem_perms_others_all: std_filesystem_perms = 7;
pub const std_filesystem_perms_all: std_filesystem_perms = 511;
pub const std_filesystem_perms_set_uid: std_filesystem_perms = 2048;
pub const std_filesystem_perms_set_gid: std_filesystem_perms = 1024;
pub const std_filesystem_perms_sticky_bit: std_filesystem_perms = 512;
pub const std_filesystem_perms_mask: std_filesystem_perms = 4095;
pub const std_filesystem_perms_unknown: std_filesystem_perms = 65535;
pub unsafe fn operator_bitand_151(
    mut a: std_filesystem_perms,
    mut b: std_filesystem_perms,
) -> std_filesystem_perms {
    return ((a as u32) & (b as u32)) as std_filesystem_perms;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_filesystem_file_status {
    type__: std_filesystem_file_type,
    perms_: std_filesystem_perms,
}
impl std_filesystem_file_status {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut type_: std_filesystem_file_type,
        mut p: std_filesystem_perms,
    ) {
        (&raw mut (*this).type__).write(type_);
        (&raw mut (*this).perms_).write(p);
    }
    pub unsafe fn type_3(this: LvalueRef<Const<Self>>) -> std_filesystem_file_type {
        let this = this.as_ptr() as *const std_filesystem_file_status;
        return (*this).type__;
    }
    pub unsafe fn permissions_4(this: LvalueRef<Const<Self>>) -> std_filesystem_perms {
        let this = this.as_ptr() as *const std_filesystem_file_status;
        return (*this).perms_;
    }
    pub unsafe fn type_5(this: LvalueRef<Self>, mut type_: std_filesystem_file_type) {
        let this = this.as_ptr() as *mut std_filesystem_file_status;
        (*this).type__ = type_;
    }
    pub unsafe fn permissions_6(this: LvalueRef<Self>, mut p: std_filesystem_perms) {
        let this = this.as_ptr() as *mut std_filesystem_file_status;
        (*this).perms_ = p;
    }
}
impl Default for std_filesystem_file_status {
    fn default() -> Self {
        unsafe {
            std_filesystem_file_status {
                type__: std_filesystem_file_type_none,
                perms_: std_filesystem_perms_unknown,
            }
        }
    }
}
pub unsafe fn status_known_152(mut s: std_filesystem_file_status) -> bool {
    return (std_filesystem_file_status::type_3(LvalueRef::bind(&raw const s)))
        != (std_filesystem_file_type_none);
}
pub unsafe fn exists_153(mut s: std_filesystem_file_status) -> bool {
    return (status_known_152(s))
        && ((std_filesystem_file_status::type_3(LvalueRef::bind(&raw const s)))
            != (std_filesystem_file_type_not_found));
}
pub unsafe fn is_directory_154(mut s: std_filesystem_file_status) -> bool {
    return (std_filesystem_file_status::type_3(LvalueRef::bind(&raw const s)))
        == (std_filesystem_file_type_directory);
}
pub unsafe fn is_regular_file_155(mut s: std_filesystem_file_status) -> bool {
    return (std_filesystem_file_status::type_3(LvalueRef::bind(&raw const s)))
        == (std_filesystem_file_type_regular);
}
pub unsafe fn is_symlink_156(mut s: std_filesystem_file_status) -> bool {
    return (std_filesystem_file_status::type_3(LvalueRef::bind(&raw const s)))
        == (std_filesystem_file_type_symlink);
}
pub unsafe fn is_other_157(mut s: std_filesystem_file_status) -> bool {
    return (exists_153(s))
        && (!(is_regular_file_155(s)))
        && (!(is_directory_154(s)))
        && (!(is_symlink_156(s)));
}
pub unsafe fn __cpp2rust_set_errno_158(ec: LvalueRef<std_error_code>) {
    let ec = ec.as_ptr() as *mut std_error_code;
    std_error_code::assign(
        LvalueRef::bind(&raw mut (*ec)),
        *libcc2rs::cpp2rust_errno_unsafe(),
        LvalueRef::bind((generic_category_23()).as_ptr() as *const std_error_category),
    );
}
pub unsafe fn __cpp2rust_set_159(ec: LvalueRef<std_error_code>, mut e: std_errc) {
    let ec = ec.as_ptr() as *mut std_error_code;
    std_error_code::assign(
        LvalueRef::bind(&raw mut (*ec)),
        e as i32,
        LvalueRef::bind((generic_category_23()).as_ptr() as *const std_error_category),
    );
}
pub unsafe fn __cpp2rust_is_not_found_160(ec: LvalueRef<Const<std_error_code>>) -> bool {
    let ec = ec.as_ptr() as *const std_error_code;
    return ((std_error_code::value(LvalueRef::bind(&raw const (*ec)))) == (libc::ENOENT))
        || ((std_error_code::value(LvalueRef::bind(&raw const (*ec)))) == (libc::ENOTDIR));
}
pub unsafe fn __cpp2rust_type_161(st: LvalueRef<Const<::libc::stat>>) -> std_filesystem_file_type {
    let st = st.as_ptr() as *const ::libc::stat;
    let mode: u32 = (*st).st_mode;
    return if ((mode) & (61440_u32)) == ((32768) as u32) {
        std_filesystem_file_type_regular
    } else {
        if ((mode) & (61440_u32)) == ((16384) as u32) {
            std_filesystem_file_type_directory
        } else {
            if ((mode) & (61440_u32)) == ((8192) as u32) {
                std_filesystem_file_type_character
            } else {
                if ((mode) & (61440_u32)) == ((24576) as u32) {
                    std_filesystem_file_type_block
                } else {
                    if ((mode) & (61440_u32)) == ((4096) as u32) {
                        std_filesystem_file_type_fifo
                    } else {
                        if ((mode) & (61440_u32)) == ((40960) as u32) {
                            std_filesystem_file_type_symlink
                        } else {
                            if ((mode) & (61440_u32)) == ((49152) as u32) {
                                std_filesystem_file_type_socket
                            } else {
                                std_filesystem_file_type_unknown
                            }
                        }
                    }
                }
            }
        }
    };
}
pub unsafe fn __cpp2rust_status_162(
    p: LvalueRef<Const<std_filesystem_path>>,
    mut follow: bool,
    ec: LvalueRef<std_error_code>,
) -> std_filesystem_file_status {
    let p = p.as_ptr() as *const std_filesystem_path;
    let ec = ec.as_ptr() as *mut std_error_code;
    let mut st: ::libc::stat = std::mem::zeroed();
    if (if follow {
        libc::stat(
            std_filesystem_path::c_str(LvalueRef::bind(&raw const (*p))),
            &mut st as *mut ::libc::stat,
        )
    } else {
        libc::lstat(
            std_filesystem_path::c_str(LvalueRef::bind(&raw const (*p))),
            &mut st as *mut ::libc::stat,
        )
    }) != (0)
    {
        __cpp2rust_set_errno_158(LvalueRef::bind(ec));
        return {
            let mut __v: std_filesystem_file_status = ZeroInitialization::zero_init();
            std_filesystem_file_status::constructor_2(
                &raw mut __v,
                if __cpp2rust_is_not_found_160(LvalueRef::bind(ec)) {
                    std_filesystem_file_type_not_found
                } else {
                    if (std_error_code::value(LvalueRef::bind(&raw const (*ec))))
                        == (libc::EOVERFLOW)
                    {
                        std_filesystem_file_type_unknown
                    } else {
                        std_filesystem_file_type_none
                    }
                },
                std_filesystem_perms_unknown,
            );
            __v
        };
    }
    std_error_code::clear(LvalueRef::bind(&raw mut (*ec)));
    return {
        let mut __v: std_filesystem_file_status = ZeroInitialization::zero_init();
        std_filesystem_file_status::constructor_2(
            &raw mut __v,
            __cpp2rust_type_161(LvalueRef::bind(&st)),
            {
                let _a: std_filesystem_perms = (st.st_mode) as std_filesystem_perms;
                operator_bitand_151(_a, std_filesystem_perms_mask)
            },
        );
        __v
    };
}
pub unsafe fn status_163(
    p: LvalueRef<Const<std_filesystem_path>>,
    ec: LvalueRef<std_error_code>,
) -> std_filesystem_file_status {
    let p = p.as_ptr() as *const std_filesystem_path;
    let ec = ec.as_ptr() as *mut std_error_code;
    return __cpp2rust_status_162(LvalueRef::bind(p), true, LvalueRef::bind(ec));
}
pub unsafe fn status_164(p: LvalueRef<Const<std_filesystem_path>>) -> std_filesystem_file_status {
    let p = p.as_ptr() as *const std_filesystem_path;
    let mut ec: std_error_code = <std_error_code>::default();
    let result: std_filesystem_file_status =
        status_163(LvalueRef::bind(p), LvalueRef::bind(&mut ec));
    if (std_filesystem_file_status::type_3(LvalueRef::bind(&raw const result)))
        == (std_filesystem_file_type_none)
    {
        {
            temporary!(__tmp_155: Vec<libc::c_char> = ZeroInitialization::zero_init());
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_filesystem_filesystem_error =
                        Box::leak(Box::new(<std_filesystem_filesystem_error>::zero_init()));
                    std_filesystem_filesystem_error::constructor_2(
                        __p,
                        LvalueRef::bind(temporary!(
                            __tmp_155 = std::slice::from_raw_parts(
                                c"status".as_ptr(),
                                (0..)
                                    .take_while(|&i| *(c"status".as_ptr()).add(i) != 0)
                                    .count()
                                    + 1
                            )
                            .to_vec()
                        )),
                        LvalueRef::bind(p),
                        ec,
                    );
                    __p
                },
                "filesystem_error",
                [
                    ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                    ("St12system_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_system_error)
                    }),
                    ("St13runtime_error", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_runtime_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base.__base) as *mut std_exception)
                    }),
                ],
            )
        };
    }
    return result;
}
pub unsafe fn symlink_status_165(
    p: LvalueRef<Const<std_filesystem_path>>,
    ec: LvalueRef<std_error_code>,
) -> std_filesystem_file_status {
    let p = p.as_ptr() as *const std_filesystem_path;
    let ec = ec.as_ptr() as *mut std_error_code;
    return __cpp2rust_status_162(LvalueRef::bind(p), false, LvalueRef::bind(ec));
}
pub unsafe fn symlink_status_166(
    p: LvalueRef<Const<std_filesystem_path>>,
) -> std_filesystem_file_status {
    let p = p.as_ptr() as *const std_filesystem_path;
    let mut ec: std_error_code = <std_error_code>::default();
    let result: std_filesystem_file_status =
        symlink_status_165(LvalueRef::bind(p), LvalueRef::bind(&mut ec));
    if (std_filesystem_file_status::type_3(LvalueRef::bind(&raw const result)))
        == (std_filesystem_file_type_none)
    {
        {
            temporary!(__tmp_156: Vec<libc::c_char> = ZeroInitialization::zero_init());
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_filesystem_filesystem_error =
                        Box::leak(Box::new(<std_filesystem_filesystem_error>::zero_init()));
                    std_filesystem_filesystem_error::constructor_2(
                        __p,
                        LvalueRef::bind(temporary!(
                            __tmp_156 = std::slice::from_raw_parts(
                                c"symlink_status".as_ptr(),
                                (0..)
                                    .take_while(|&i| *(c"symlink_status".as_ptr()).add(i) != 0)
                                    .count()
                                    + 1
                            )
                            .to_vec()
                        )),
                        LvalueRef::bind(p),
                        ec,
                    );
                    __p
                },
                "filesystem_error",
                [
                    ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                    ("St12system_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_system_error)
                    }),
                    ("St13runtime_error", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_runtime_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base.__base) as *mut std_exception)
                    }),
                ],
            )
        };
    }
    return result;
}
pub unsafe fn file_size_167(
    p: LvalueRef<Const<std_filesystem_path>>,
    ec: LvalueRef<std_error_code>,
) -> u64 {
    let p = p.as_ptr() as *const std_filesystem_path;
    let ec = ec.as_ptr() as *mut std_error_code;
    let mut st: ::libc::stat = std::mem::zeroed();
    if (libc::stat(
        std_filesystem_path::c_str(LvalueRef::bind(&raw const (*p))),
        &mut st as *mut ::libc::stat,
    )) != (0)
    {
        __cpp2rust_set_errno_158(LvalueRef::bind(ec));
        return -1_i32 as u64;
    }
    let type_: std_filesystem_file_type = __cpp2rust_type_161(LvalueRef::bind(&st));
    if (type_) != (std_filesystem_file_type_regular) {
        __cpp2rust_set_159(
            LvalueRef::bind(ec),
            if (type_) == (std_filesystem_file_type_directory) {
                std_errc_is_a_directory
            } else {
                std_errc_not_supported
            },
        );
        return -1_i32 as u64;
    }
    std_error_code::clear(LvalueRef::bind(&raw mut (*ec)));
    return st.st_size as u64;
}
pub unsafe fn file_size_168(p: LvalueRef<Const<std_filesystem_path>>) -> u64 {
    let p = p.as_ptr() as *const std_filesystem_path;
    let mut ec: std_error_code = <std_error_code>::default();
    let result: u64 = file_size_167(LvalueRef::bind(p), LvalueRef::bind(&mut ec));
    if std_error_code::to_bool(LvalueRef::bind(&raw const ec)) {
        {
            temporary!(__tmp_157: Vec<libc::c_char> = ZeroInitialization::zero_init());
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_filesystem_filesystem_error =
                        Box::leak(Box::new(<std_filesystem_filesystem_error>::zero_init()));
                    std_filesystem_filesystem_error::constructor_2(
                        __p,
                        LvalueRef::bind(temporary!(
                            __tmp_157 =
                                std::slice::from_raw_parts(
                                    c"cannot get file size".as_ptr(),
                                    (0..)
                                        .take_while(
                                            |&i| *(c"cannot get file size".as_ptr()).add(i) != 0
                                        )
                                        .count()
                                        + 1
                                )
                                .to_vec()
                        )),
                        LvalueRef::bind(p),
                        ec,
                    );
                    __p
                },
                "filesystem_error",
                [
                    ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                    ("St12system_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_system_error)
                    }),
                    ("St13runtime_error", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_runtime_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base.__base) as *mut std_exception)
                    }),
                ],
            )
        };
    }
    return result;
}
pub unsafe fn hard_link_count_169(
    p: LvalueRef<Const<std_filesystem_path>>,
    ec: LvalueRef<std_error_code>,
) -> u64 {
    let p = p.as_ptr() as *const std_filesystem_path;
    let ec = ec.as_ptr() as *mut std_error_code;
    let mut st: ::libc::stat = std::mem::zeroed();
    if (libc::stat(
        std_filesystem_path::c_str(LvalueRef::bind(&raw const (*p))),
        &mut st as *mut ::libc::stat,
    )) != (0)
    {
        __cpp2rust_set_errno_158(LvalueRef::bind(ec));
        return -1_i32 as u64;
    }
    std_error_code::clear(LvalueRef::bind(&raw mut (*ec)));
    return st.st_nlink as u64;
}
pub unsafe fn hard_link_count_170(p: LvalueRef<Const<std_filesystem_path>>) -> u64 {
    let p = p.as_ptr() as *const std_filesystem_path;
    let mut ec: std_error_code = <std_error_code>::default();
    let result: u64 = hard_link_count_169(LvalueRef::bind(p), LvalueRef::bind(&mut ec));
    if std_error_code::to_bool(LvalueRef::bind(&raw const ec)) {
        {
            temporary!(__tmp_158: Vec<libc::c_char> = ZeroInitialization::zero_init());
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_filesystem_filesystem_error =
                        Box::leak(Box::new(<std_filesystem_filesystem_error>::zero_init()));
                    std_filesystem_filesystem_error::constructor_2(
                        __p,
                        LvalueRef::bind(temporary!(
                            __tmp_158 = std::slice::from_raw_parts(
                                c"cannot get link count".as_ptr(),
                                (0..)
                                    .take_while(
                                        |&i| *(c"cannot get link count".as_ptr()).add(i) != 0
                                    )
                                    .count()
                                    + 1
                            )
                            .to_vec()
                        )),
                        LvalueRef::bind(p),
                        ec,
                    );
                    __p
                },
                "filesystem_error",
                [
                    ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                    ("St12system_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_system_error)
                    }),
                    ("St13runtime_error", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_runtime_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base.__base) as *mut std_exception)
                    }),
                ],
            )
        };
    }
    return result;
}pub unsafe fn last_write_time_171 ( p: LvalueRef<Const<std_filesystem_path >>, ec: LvalueRef<std_error_code >, ) -> std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
    let p = p.as_ptr() as *const std_filesystem_path;
    let ec = ec.as_ptr() as *mut std_error_code;
    let mut st: ::libc::stat = std::mem::zeroed();
    if (libc::stat(
        std_filesystem_path::c_str(LvalueRef::bind(&raw const (*p))),
        &mut st as *mut ::libc::stat,
    )) != (0)
    {
        __cpp2rust_set_errno_158(LvalueRef::bind(ec));
        return std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___::min ( ) ;
    }
    std_error_code::clear(LvalueRef::bind(&raw mut (*ec)));
    let since_epoch: std_chrono_duration_long__std_ratio_1__1000000000__ = {
        temporary!(__tmp_159: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_160: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_159,
                std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(
                    &raw mut __tmp_159,
                    LvalueRef::bind(
                        &*(&raw const (*(&raw mut (*(&mut st as *mut ::libc::stat)).st_mtime)
                            .cast::<::libc::timespec>())
                        .tv_sec)
                            .cast::<i64>()
                    )
                )
            );
            temporary!(
                __tmp_160,
                std_chrono_duration_long__std_ratio_1__1000000000__::constructor_3_1(
                    &raw mut __tmp_160,
                    LvalueRef::bind(
                        &(*(&raw mut (*(&mut st as *mut ::libc::stat)).st_mtime)
                            .cast::<::libc::timespec>())
                        .tv_nsec
                    )
                )
            );
            operator_add_45(
                LvalueRef::bind(&mut __tmp_159),
                LvalueRef::bind(&mut __tmp_160),
            )
        }
    };
    return {
        temporary!(__tmp_163: i64 = ZeroInitialization::zero_init());
        temporary!(__tmp_162: std_chrono_duration_long__std_ratio_1__1__ = ZeroInitialization::zero_init());
        temporary!(__tmp_161: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        {
            let mut __v: std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___  = ZeroInitialization::zero_init();
            std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___::constructor_2(&raw mut __v, LvalueRef::bind(temporary!(__tmp_161 =   { let _a: *const std_chrono_duration_long__std_ratio_1__1000000000__  = & since_epoch ; temporary!(__tmp_162, std_chrono_duration_long__std_ratio_1__1__::constructor_3_1(&raw mut __tmp_162, LvalueRef::bind(temporary!(__tmp_163 = 6437664000_i64 ) )) ); operator_sub_46 ( LvalueRef ::bind ( _a ) , LvalueRef ::bind ( & mut __tmp_162 ) , ) }   ) )) ;
            __v
        }
    };
}pub unsafe fn last_write_time_172 ( p: LvalueRef<Const<std_filesystem_path >>, ) -> std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
    let p = p.as_ptr() as *const std_filesystem_path;
    let mut ec: std_error_code = <std_error_code>::default();
    let result : std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___ = last_write_time_171 ( LvalueRef ::bind ( p ) , LvalueRef ::bind ( & mut ec ) , ) ;
    if std_error_code::to_bool(LvalueRef::bind(&raw const ec)) {
        {
            temporary!(__tmp_164: Vec<libc::c_char> = ZeroInitialization::zero_init());
            ::libcc2rs::throw_unsafe(
                {
                    let __p: *mut std_filesystem_filesystem_error =
                        Box::leak(Box::new(<std_filesystem_filesystem_error>::zero_init()));
                    std_filesystem_filesystem_error::constructor_2(
                        __p,
                        LvalueRef::bind(temporary!(
                            __tmp_164 =
                                std::slice::from_raw_parts(
                                    c"cannot get file time".as_ptr(),
                                    (0..)
                                        .take_while(
                                            |&i| *(c"cannot get file time".as_ptr()).add(i) != 0
                                        )
                                        .count()
                                        + 1
                                )
                                .to_vec()
                        )),
                        LvalueRef::bind(p),
                        ec,
                    );
                    __p
                },
                "filesystem_error",
                [
                    ("NSt10filesystem16filesystem_errorE", |__p| Box::new(__p)),
                    ("St12system_error", |__p| {
                        Box::new(base_ptr!(__p, __base) as *mut std_system_error)
                    }),
                    ("St13runtime_error", |__p| {
                        Box::new(base_ptr!(__p, __base.__base) as *mut std_runtime_error)
                    }),
                    ("St9exception", |__p| {
                        Box::new(base_ptr!(__p, __base.__base.__base) as *mut std_exception)
                    }),
                ],
            )
        };
    }
    return result;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_filesystem_directory_entry {
    path_: std_filesystem_path,
    type__: std_filesystem_file_type,
}
impl std_filesystem_directory_entry {
    pub unsafe fn constructor_1(this: *mut Self) {
        std_filesystem_path::constructor_1(&raw mut (*this).path_);
        (&raw mut (*this).type__).write(std_filesystem_file_type_none);
    }
    pub unsafe fn constructor_3(this: *mut Self, other: RvalueRef<std_filesystem_directory_entry>) {
        let other = other.as_ptr() as *mut std_filesystem_directory_entry;
        std_filesystem_path::constructor_3(
            &raw mut (*this).path_,
            RvalueRef::bind(&mut (*other).path_),
        );
        (&raw mut (*this).type__).write((*other).type__);
    }
    pub unsafe fn constructor_4(this: *mut Self, p: LvalueRef<Const<std_filesystem_path>>) {
        let p = p.as_ptr() as *const std_filesystem_path;
        (&raw mut (*this).path_).write((*p).clone());
        (&raw mut (*this).type__).write(std_filesystem_file_type_none);
        std_filesystem_directory_entry::refresh_13(LvalueRef::bind(this));
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        p: LvalueRef<Const<std_filesystem_path>>,
        ec: LvalueRef<std_error_code>,
    ) {
        let p = p.as_ptr() as *const std_filesystem_path;
        let ec = ec.as_ptr() as *mut std_error_code;
        (&raw mut (*this).path_).write((*p).clone());
        (&raw mut (*this).type__).write(std_filesystem_file_type_none);
        std_filesystem_directory_entry::refresh_14(LvalueRef::bind(this), LvalueRef::bind(ec));
        if std_error_code::to_bool(LvalueRef::bind(&raw const (*ec))) {
            std_filesystem_path::clear(LvalueRef::bind(&raw mut (*this).path_));
        }
    }
    pub unsafe fn constructor_6(
        this: *mut Self,
        p: LvalueRef<Const<std_filesystem_path>>,
        mut type_: std_filesystem_file_type,
    ) {
        let p = p.as_ptr() as *const std_filesystem_path;
        (&raw mut (*this).path_).write((*p).clone());
        (&raw mut (*this).type__).write(type_);
    }
    pub unsafe fn assign_9(this: LvalueRef<Self>, p: LvalueRef<Const<std_filesystem_path>>) {
        let this = this.as_ptr() as *mut std_filesystem_directory_entry;
        let p = p.as_ptr() as *const std_filesystem_path;
        assign!((*this).path_ = *p);
        std_filesystem_directory_entry::refresh_13(LvalueRef::bind(this));
    }
    pub unsafe fn assign_10(
        this: LvalueRef<Self>,
        p: LvalueRef<Const<std_filesystem_path>>,
        ec: LvalueRef<std_error_code>,
    ) {
        let this = this.as_ptr() as *mut std_filesystem_directory_entry;
        let p = p.as_ptr() as *const std_filesystem_path;
        let ec = ec.as_ptr() as *mut std_error_code;
        assign!((*this).path_ = *p);
        std_filesystem_directory_entry::refresh_14(LvalueRef::bind(this), LvalueRef::bind(ec));
    }
    pub unsafe fn replace_filename_11(
        this: LvalueRef<Self>,
        p: LvalueRef<Const<std_filesystem_path>>,
    ) {
        let this = this.as_ptr() as *mut std_filesystem_directory_entry;
        let p = p.as_ptr() as *const std_filesystem_path;
        std_filesystem_path::replace_filename(
            LvalueRef::bind(&raw mut (*this).path_),
            LvalueRef::bind(p),
        );
        std_filesystem_directory_entry::refresh_13(LvalueRef::bind(this));
    }
    pub unsafe fn replace_filename_12(
        this: LvalueRef<Self>,
        p: LvalueRef<Const<std_filesystem_path>>,
        ec: LvalueRef<std_error_code>,
    ) {
        let this = this.as_ptr() as *mut std_filesystem_directory_entry;
        let p = p.as_ptr() as *const std_filesystem_path;
        let ec = ec.as_ptr() as *mut std_error_code;
        std_filesystem_path::replace_filename(
            LvalueRef::bind(&raw mut (*this).path_),
            LvalueRef::bind(p),
        );
        std_filesystem_directory_entry::refresh_14(LvalueRef::bind(this), LvalueRef::bind(ec));
    }
    pub unsafe fn refresh_13(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_filesystem_directory_entry;
        {
            temporary!(__tmp_165: std_filesystem_file_status = ZeroInitialization::zero_init());
            (*this).type__ = std_filesystem_file_status::type_3(LvalueRef::bind(
                &(*(temporary!(__tmp_165 = symlink_status_166(LvalueRef::bind(&(*this).path_),)))),
            ))
        };
    }
    pub unsafe fn refresh_14(this: LvalueRef<Self>, ec: LvalueRef<std_error_code>) {
        let this = this.as_ptr() as *mut std_filesystem_directory_entry;
        let ec = ec.as_ptr() as *mut std_error_code;
        {
            temporary!(__tmp_166: std_filesystem_file_status = ZeroInitialization::zero_init());
            (*this).type__ = std_filesystem_file_status::type_3(LvalueRef::bind(
                &(*(temporary!(
                    __tmp_166 =
                        symlink_status_165(LvalueRef::bind(&(*this).path_), LvalueRef::bind(ec),)
                ))),
            ))
        };
    }
    pub unsafe fn path(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<std_filesystem_path>> {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        return LvalueRef::bind(&(*this).path_);
    }
    pub unsafe fn to_pconststd_filesystem_path(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<std_filesystem_path>> {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        return LvalueRef::bind(&(*this).path_);
    }
    pub unsafe fn exists_17(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        return exists_153(std_filesystem_directory_entry::known_status_54(
            LvalueRef::bind(this),
        ));
    }
    pub unsafe fn exists_18(this: LvalueRef<Const<Self>>, ec: LvalueRef<std_error_code>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        let ec = ec.as_ptr() as *mut std_error_code;
        return exists_153(std_filesystem_directory_entry::known_status_55(
            LvalueRef::bind(this),
            LvalueRef::bind(ec),
        ));
    }
    pub unsafe fn is_block_file_19(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        return (std_filesystem_directory_entry::type_52(LvalueRef::bind(this)))
            == (std_filesystem_file_type_block);
    }
    pub unsafe fn is_block_file_20(
        this: LvalueRef<Const<Self>>,
        ec: LvalueRef<std_error_code>,
    ) -> bool {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        let ec = ec.as_ptr() as *mut std_error_code;
        return (std_filesystem_directory_entry::type_53(
            LvalueRef::bind(this),
            LvalueRef::bind(ec),
        )) == (std_filesystem_file_type_block);
    }
    pub unsafe fn is_character_file_21(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        return (std_filesystem_directory_entry::type_52(LvalueRef::bind(this)))
            == (std_filesystem_file_type_character);
    }
    pub unsafe fn is_character_file_22(
        this: LvalueRef<Const<Self>>,
        ec: LvalueRef<std_error_code>,
    ) -> bool {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        let ec = ec.as_ptr() as *mut std_error_code;
        return (std_filesystem_directory_entry::type_53(
            LvalueRef::bind(this),
            LvalueRef::bind(ec),
        )) == (std_filesystem_file_type_character);
    }
    pub unsafe fn is_directory_23(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        return (std_filesystem_directory_entry::type_52(LvalueRef::bind(this)))
            == (std_filesystem_file_type_directory);
    }
    pub unsafe fn is_directory_24(
        this: LvalueRef<Const<Self>>,
        ec: LvalueRef<std_error_code>,
    ) -> bool {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        let ec = ec.as_ptr() as *mut std_error_code;
        return (std_filesystem_directory_entry::type_53(
            LvalueRef::bind(this),
            LvalueRef::bind(ec),
        )) == (std_filesystem_file_type_directory);
    }
    pub unsafe fn is_fifo_25(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        return (std_filesystem_directory_entry::type_52(LvalueRef::bind(this)))
            == (std_filesystem_file_type_fifo);
    }
    pub unsafe fn is_fifo_26(this: LvalueRef<Const<Self>>, ec: LvalueRef<std_error_code>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        let ec = ec.as_ptr() as *mut std_error_code;
        return (std_filesystem_directory_entry::type_53(
            LvalueRef::bind(this),
            LvalueRef::bind(ec),
        )) == (std_filesystem_file_type_fifo);
    }
    pub unsafe fn is_other_27(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        return is_other_157(std_filesystem_directory_entry::known_status_54(
            LvalueRef::bind(this),
        ));
    }
    pub unsafe fn is_other_28(this: LvalueRef<Const<Self>>, ec: LvalueRef<std_error_code>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        let ec = ec.as_ptr() as *mut std_error_code;
        return is_other_157(std_filesystem_directory_entry::known_status_55(
            LvalueRef::bind(this),
            LvalueRef::bind(ec),
        ));
    }
    pub unsafe fn is_regular_file_29(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        return (std_filesystem_directory_entry::type_52(LvalueRef::bind(this)))
            == (std_filesystem_file_type_regular);
    }
    pub unsafe fn is_regular_file_30(
        this: LvalueRef<Const<Self>>,
        ec: LvalueRef<std_error_code>,
    ) -> bool {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        let ec = ec.as_ptr() as *mut std_error_code;
        return (std_filesystem_directory_entry::type_53(
            LvalueRef::bind(this),
            LvalueRef::bind(ec),
        )) == (std_filesystem_file_type_regular);
    }
    pub unsafe fn is_socket_31(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        return (std_filesystem_directory_entry::type_52(LvalueRef::bind(this)))
            == (std_filesystem_file_type_socket);
    }
    pub unsafe fn is_socket_32(
        this: LvalueRef<Const<Self>>,
        ec: LvalueRef<std_error_code>,
    ) -> bool {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        let ec = ec.as_ptr() as *mut std_error_code;
        return (std_filesystem_directory_entry::type_53(
            LvalueRef::bind(this),
            LvalueRef::bind(ec),
        )) == (std_filesystem_file_type_socket);
    }
    pub unsafe fn is_symlink_33(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        return {
            temporary!(__tmp_167: std_filesystem_file_status = ZeroInitialization::zero_init());
            (if ((*this).type__) != (std_filesystem_file_type_none) {
                (*this).type__
            } else {
                std_filesystem_file_status::type_3(LvalueRef::bind(
                    &(*(temporary!(
                        __tmp_167 = std_filesystem_directory_entry::symlink_status_43(
                            LvalueRef::bind(this),
                        )
                    ))),
                ))
            }) == (std_filesystem_file_type_symlink)
        };
    }
    pub unsafe fn is_symlink_34(
        this: LvalueRef<Const<Self>>,
        ec: LvalueRef<std_error_code>,
    ) -> bool {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        let ec = ec.as_ptr() as *mut std_error_code;
        std_error_code::clear(LvalueRef::bind(&raw mut (*ec)));
        return {
            temporary!(__tmp_168: std_filesystem_file_status = ZeroInitialization::zero_init());
            (if ((*this).type__) != (std_filesystem_file_type_none) {
                (*this).type__
            } else {
                std_filesystem_file_status::type_3(LvalueRef::bind(
                    &(*(temporary!(
                        __tmp_168 = std_filesystem_directory_entry::symlink_status_44(
                            LvalueRef::bind(this),
                            LvalueRef::bind(ec),
                        )
                    ))),
                ))
            }) == (std_filesystem_file_type_symlink)
        };
    }
    pub unsafe fn file_size_35(this: LvalueRef<Const<Self>>) -> u64 {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        return file_size_168(LvalueRef::bind(&(*this).path_));
    }
    pub unsafe fn file_size_36(this: LvalueRef<Const<Self>>, ec: LvalueRef<std_error_code>) -> u64 {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        let ec = ec.as_ptr() as *mut std_error_code;
        return file_size_167(LvalueRef::bind(&(*this).path_), LvalueRef::bind(ec));
    }
    pub unsafe fn hard_link_count_37(this: LvalueRef<Const<Self>>) -> u64 {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        return hard_link_count_170(LvalueRef::bind(&(*this).path_));
    }
    pub unsafe fn hard_link_count_38(
        this: LvalueRef<Const<Self>>,
        ec: LvalueRef<std_error_code>,
    ) -> u64 {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        let ec = ec.as_ptr() as *mut std_error_code;
        return hard_link_count_169(LvalueRef::bind(&(*this).path_), LvalueRef::bind(ec));
    }    pub unsafe fn last_write_time_39 ( this: LvalueRef<Const<Self>> , ) -> std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        return last_write_time_172(LvalueRef::bind(&(*this).path_));
    }    pub unsafe fn last_write_time_40 ( this: LvalueRef<Const<Self>> , ec: LvalueRef<std_error_code >, ) -> std_chrono_time_point_std_filesystem___file_clock__std_chrono_duration_long__std_ratio_1__1000000000___{
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        let ec = ec.as_ptr() as *mut std_error_code;
        return last_write_time_171(LvalueRef::bind(&(*this).path_), LvalueRef::bind(ec));
    }
    pub unsafe fn status_41(this: LvalueRef<Const<Self>>) -> std_filesystem_file_status {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        return status_164(LvalueRef::bind(&(*this).path_));
    }
    pub unsafe fn status_42(
        this: LvalueRef<Const<Self>>,
        ec: LvalueRef<std_error_code>,
    ) -> std_filesystem_file_status {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        let ec = ec.as_ptr() as *mut std_error_code;
        return status_163(LvalueRef::bind(&(*this).path_), LvalueRef::bind(ec));
    }
    pub unsafe fn symlink_status_43(this: LvalueRef<Const<Self>>) -> std_filesystem_file_status {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        return symlink_status_166(LvalueRef::bind(&(*this).path_));
    }
    pub unsafe fn symlink_status_44(
        this: LvalueRef<Const<Self>>,
        ec: LvalueRef<std_error_code>,
    ) -> std_filesystem_file_status {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        let ec = ec.as_ptr() as *mut std_error_code;
        return symlink_status_165(LvalueRef::bind(&(*this).path_), LvalueRef::bind(ec));
    }
    pub unsafe fn operator_eq(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_filesystem_directory_entry>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        let other = other.as_ptr() as *const std_filesystem_directory_entry;
        return {
            let _a: *const std_filesystem_path = &(*this).path_;
            let _b: *const std_filesystem_path = &(*other).path_;
            operator_eq_140(LvalueRef::bind(_a), LvalueRef::bind(_b))
        };
    }
    pub unsafe fn operator_ne(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_filesystem_directory_entry>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        let other = other.as_ptr() as *const std_filesystem_directory_entry;
        return {
            let _a: *const std_filesystem_path = &(*this).path_;
            let _b: *const std_filesystem_path = &(*other).path_;
            operator_ne_141(LvalueRef::bind(_a), LvalueRef::bind(_b))
        };
    }
    pub unsafe fn operator_lt(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_filesystem_directory_entry>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        let other = other.as_ptr() as *const std_filesystem_directory_entry;
        return {
            let _a: *const std_filesystem_path = &(*this).path_;
            let _b: *const std_filesystem_path = &(*other).path_;
            operator_lt_142(LvalueRef::bind(_a), LvalueRef::bind(_b))
        };
    }
    pub unsafe fn operator_le(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_filesystem_directory_entry>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        let other = other.as_ptr() as *const std_filesystem_directory_entry;
        return {
            let _a: *const std_filesystem_path = &(*this).path_;
            let _b: *const std_filesystem_path = &(*other).path_;
            operator_le_143(LvalueRef::bind(_a), LvalueRef::bind(_b))
        };
    }
    pub unsafe fn operator_gt(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_filesystem_directory_entry>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        let other = other.as_ptr() as *const std_filesystem_directory_entry;
        return {
            let _a: *const std_filesystem_path = &(*this).path_;
            let _b: *const std_filesystem_path = &(*other).path_;
            operator_gt_144(LvalueRef::bind(_a), LvalueRef::bind(_b))
        };
    }
    pub unsafe fn operator_ge(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_filesystem_directory_entry>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        let other = other.as_ptr() as *const std_filesystem_directory_entry;
        return {
            let _a: *const std_filesystem_path = &(*this).path_;
            let _b: *const std_filesystem_path = &(*other).path_;
            operator_ge_145(LvalueRef::bind(_a), LvalueRef::bind(_b))
        };
    }
    unsafe fn has_type(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        return (((*this).type__) != (std_filesystem_file_type_none))
            && (((*this).type__) != (std_filesystem_file_type_symlink));
    }
    unsafe fn type_52(this: LvalueRef<Const<Self>>) -> std_filesystem_file_type {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        return {
            temporary!(__tmp_169: std_filesystem_file_status = ZeroInitialization::zero_init());
            if std_filesystem_directory_entry::has_type(LvalueRef::bind(this)) {
                (*this).type__
            } else {
                std_filesystem_file_status::type_3(LvalueRef::bind(
                    &(*(temporary!(
                        __tmp_169 =
                            std_filesystem_directory_entry::status_41(LvalueRef::bind(this),)
                    ))),
                ))
            }
        };
    }
    unsafe fn type_53(
        this: LvalueRef<Const<Self>>,
        ec: LvalueRef<std_error_code>,
    ) -> std_filesystem_file_type {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        let ec = ec.as_ptr() as *mut std_error_code;
        if std_filesystem_directory_entry::has_type(LvalueRef::bind(this)) {
            std_error_code::clear(LvalueRef::bind(&raw mut (*ec)));
            return (*this).type__;
        }
        return {
            temporary!(__tmp_170: std_filesystem_file_status = ZeroInitialization::zero_init());
            std_filesystem_file_status::type_3(LvalueRef::bind(
                &(*(temporary!(
                    __tmp_170 = std_filesystem_directory_entry::status_42(
                        LvalueRef::bind(this),
                        LvalueRef::bind(ec),
                    )
                ))),
            ))
        };
    }
    unsafe fn known_status_54(this: LvalueRef<Const<Self>>) -> std_filesystem_file_status {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        return {
            let mut __v: std_filesystem_file_status = ZeroInitialization::zero_init();
            std_filesystem_file_status::constructor_2(
                &raw mut __v,
                std_filesystem_directory_entry::type_52(LvalueRef::bind(this)),
                std_filesystem_perms_unknown,
            );
            __v
        };
    }
    unsafe fn known_status_55(
        this: LvalueRef<Const<Self>>,
        ec: LvalueRef<std_error_code>,
    ) -> std_filesystem_file_status {
        let this = this.as_ptr() as *const std_filesystem_directory_entry;
        let ec = ec.as_ptr() as *mut std_error_code;
        return {
            let mut __v: std_filesystem_file_status = ZeroInitialization::zero_init();
            std_filesystem_file_status::constructor_2(
                &raw mut __v,
                std_filesystem_directory_entry::type_53(LvalueRef::bind(this), LvalueRef::bind(ec)),
                std_filesystem_perms_unknown,
            );
            __v
        };
    }
}
#[repr(C)]
#[derive(TypeTraits, CppRecord)]
pub struct std_filesystem___cpp2rust_directory {
    pub entry: std_filesystem_directory_entry,
    path_: std_filesystem_path,
    directory_: *mut ::libc::DIR,
}
impl std_filesystem___cpp2rust_directory {
    pub unsafe fn constructor_1(
        this: *mut Self,
        p: LvalueRef<Const<std_filesystem_path>>,
        mut skip_permission_denied: bool,
        ec: LvalueRef<std_error_code>,
    ) {
        let p = p.as_ptr() as *const std_filesystem_path;
        let ec = ec.as_ptr() as *mut std_error_code;
        std_filesystem_directory_entry::constructor_1(&raw mut (*this).entry);
        (&raw mut (*this).path_).write((*p).clone());
        (&raw mut (*this).directory_).write(libc::opendir(std_filesystem_path::c_str(
            LvalueRef::bind(&raw const (*p)),
        )));
        if !(((*this).directory_).is_null()) {
            std_error_code::clear(LvalueRef::bind(&raw mut (*ec)));
            return;
        }
        __cpp2rust_set_errno_158(LvalueRef::bind(ec));
        if (skip_permission_denied)
            && ((std_error_code::value(LvalueRef::bind(&raw const (*ec)))) == (libc::EACCES))
        {
            std_error_code::clear(LvalueRef::bind(&raw mut (*ec)));
        }
    }
    pub unsafe fn is_open(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_filesystem___cpp2rust_directory;
        return !(((*this).directory_).is_null());
    }
    pub unsafe fn advance(this: LvalueRef<Self>, ec: LvalueRef<std_error_code>) -> bool {
        let this = this.as_ptr() as *mut std_filesystem___cpp2rust_directory;
        let ec = ec.as_ptr() as *mut std_error_code;
        std_error_code::clear(LvalueRef::bind(&raw mut (*ec)));
        'loop_: while true {
            (*libcc2rs::cpp2rust_errno_unsafe()) = 0;
            let mut next: *const ::libc::dirent = (libc::readdir((*this).directory_)).cast_const();
            if (next).is_null() {
                if (*libcc2rs::cpp2rust_errno_unsafe()) != (0) {
                    __cpp2rust_set_errno_158(LvalueRef::bind(ec));
                }
                return false;
            }
            let mut name: Vec<libc::c_char> = {
                let mut __tmp_171 = { (*next).d_name.as_ptr() };
                std::slice::from_raw_parts(
                    __tmp_171,
                    (0..).take_while(|&i| *(__tmp_171).add(i) != 0).count() + 1,
                )
                .to_vec()
            };
            let _dtor_name = DestroyGuard::new(&raw mut name);
            if ((name) != {
                std::slice::from_raw_parts(
                    c".".as_ptr(),
                    (0..).take_while(|&i| *(c".".as_ptr()).add(i) != 0).count() + 1,
                )
                .to_vec()
            }) && ((name) != {
                std::slice::from_raw_parts(
                    c"..".as_ptr(),
                    (0..).take_while(|&i| *(c"..".as_ptr()).add(i) != 0).count() + 1,
                )
                .to_vec()
            }) {
                {
                    temporary!(__tmp_174: std_filesystem_path = ZeroInitialization::zero_init());
                    temporary!(__tmp_173: std_filesystem_path = ZeroInitialization::zero_init());
                    temporary!(__tmp_172: std_filesystem_directory_entry = ZeroInitialization::zero_init());
                    {
                        temporary!(
                            __tmp_172,
                            std_filesystem_directory_entry::constructor_6(
                                &raw mut __tmp_172,
                                LvalueRef::bind(temporary!(__tmp_173, {
                                    let _a: *const std_filesystem_path = &(*this).path_;
                                    temporary!(
                                        __tmp_174,
                                        std_filesystem_path::constructor_5(
                                            &raw mut __tmp_174,
                                            LvalueRef::bind(&name),
                                            std_filesystem_path_format_auto_format
                                        )
                                    );
                                    operator_div_139(
                                        &raw mut __tmp_173,
                                        LvalueRef::bind(_a),
                                        LvalueRef::bind(&mut __tmp_174),
                                    )
                                })),
                                std_filesystem___cpp2rust_directory::type_((*next).d_type,)
                            )
                        );
                        assign!((*this).entry = RvalueRef(__tmp_172))
                    }
                };
                return true;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    unsafe fn type_(mut t: u8) -> std_filesystem_file_type {
        'switch: {
            match { t as i32 } {
                __v if __v == ((8_u32) as i32) => {
                    return std_filesystem_file_type_regular;
                }
                __v if __v == ((4_u32) as i32) => {
                    return std_filesystem_file_type_directory;
                }
                __v if __v == ((10_u32) as i32) => {
                    return std_filesystem_file_type_symlink;
                }
                __v if __v == ((6_u32) as i32) => {
                    return std_filesystem_file_type_block;
                }
                __v if __v == ((2_u32) as i32) => {
                    return std_filesystem_file_type_character;
                }
                __v if __v == ((1_u32) as i32) => {
                    return std_filesystem_file_type_fifo;
                }
                __v if __v == ((12_u32) as i32) => {
                    return std_filesystem_file_type_socket;
                }
                _ => {
                    return std_filesystem_file_type_none;
                }
            }
        };
        panic!("ub: non-void function does not return a value")
    }
}
impl Destructible for std_filesystem___cpp2rust_directory {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_filesystem___cpp2rust_directory;
        if !(((*this).directory_).is_null()) {
            libc::closedir((*this).directory_);
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).path_));
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).entry));
    }
}
pub unsafe fn operator_shl_173(
    o: LvalueRef<Stream>,
    p: LvalueRef<Const<(i32, Vec<libc::c_char>)>>,
) -> LvalueRef<Stream> {
    let o = o.as_ptr() as *mut Stream;
    let p = p.as_ptr() as *const (i32, Vec<libc::c_char>);
    return LvalueRef::bind(
        &mut (*match ({
            {
                {
                    {
                        (*o).put('(' as libc::c_char);
                    };
                    {
                        (*o).put((*p).0);
                    }
                };
                {
                    (*o).put_c_str((c", ".as_ptr()) as *const libc::c_char);
                }
            };
            {
                (*o).put_str(&string_bytes(&(*p).1));
                &raw mut (*o)
            }
        } as *mut Stream,)
        {
            (__tmp_175,) => {
                (*__tmp_175).put(')' as libc::c_char);
                &mut (*__tmp_175)
            }
        }),
    );
}
pub unsafe fn operator_shl_174(
    o: LvalueRef<Stream>,
    p: LvalueRef<Const<(i32, i32)>>,
) -> LvalueRef<Stream> {
    let o = o.as_ptr() as *mut Stream;
    let p = p.as_ptr() as *const (i32, i32);
    return LvalueRef::bind(
        &mut (*match ({
            {
                {
                    {
                        (*o).put('(' as libc::c_char);
                    };
                    {
                        (*o).put((*p).0);
                    }
                };
                {
                    (*o).put_c_str((c", ".as_ptr()) as *const libc::c_char);
                }
            };
            {
                (*o).put((*p).1);
                &raw mut (*o)
            }
        } as *mut Stream,)
        {
            (__tmp_176,) => {
                (*__tmp_176).put(')' as libc::c_char);
                &mut (*__tmp_176)
            }
        }),
    );
}
pub unsafe fn operator_shl_175(
    o: LvalueRef<Stream>,
    v: LvalueRef<Const<CxxVector<(i32, Vec<libc::c_char>)>>>,
) -> LvalueRef<Stream> {
    let o = o.as_ptr() as *mut Stream;
    let v = v.as_ptr() as *const CxxVector<(i32, Vec<libc::c_char>)>;
    {
        (*o).put('[' as libc::c_char);
    };
    {
        let mut i: usize = 0_usize;
        'loop_: while (i) < ((*v).size()) {
            'for_body: {
                {
                    let _o: *mut Stream = &mut (*{
                        (*o).put_c_str(
                            (if i != 0 { c", ".as_ptr() } else { c"".as_ptr() })
                                as *const libc::c_char,
                        );
                        &mut (*o)
                    });
                    let _p: *const (i32, Vec<libc::c_char>) = &(*(*v).element(i));
                    operator_shl_173(LvalueRef::bind(_o), LvalueRef::bind(_p))
                };
            }
            i.prefix_inc();
        }
    }
    return LvalueRef::bind(
        &mut (*{
            (*o).put(']' as libc::c_char);
            &mut (*o)
        }),
    );
}
pub unsafe fn operator_shl_176(
    o: LvalueRef<Stream>,
    v: LvalueRef<Const<CxxVector<i32>>>,
) -> LvalueRef<Stream> {
    let o = o.as_ptr() as *mut Stream;
    let v = v.as_ptr() as *const CxxVector<i32>;
    {
        (*o).put('[' as libc::c_char);
    };
    {
        let mut i: usize = 0_usize;
        'loop_: while (i) < ((*v).size()) {
            'for_body: {
                match ({
                    (*o).put_c_str(
                        (if i != 0 { c", ".as_ptr() } else { c"".as_ptr() }) as *const libc::c_char,
                    );
                    &raw mut (*o)
                } as *mut Stream,)
                {
                    (__tmp_177,) => {
                        (*__tmp_177).put(*(*v).element(i));
                    }
                };
            }
            i.prefix_inc();
        }
    }
    return LvalueRef::bind(
        &mut (*{
            (*o).put(']' as libc::c_char);
            &mut (*o)
        }),
    );
}
pub unsafe fn print_177(
    t: LvalueRef<Const<i32>>,
    a_1: *const [libc::c_char; 4],
    a_2: LvalueRef<Const<f64>>,
    a_3: LvalueRef<Const<libc::c_char>>,
) {
    let t = t.as_ptr() as *const i32;
    let a_2 = a_2.as_ptr() as *const f64;
    let a_3 = a_3.as_ptr() as *const libc::c_char;
    {
        (*libcc2rs::cout_unsafe()).put(*t);
    };
    {
        {
            {
                (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
            };
            {
                (*libcc2rs::cout_unsafe()).put_c_str(((*a_1).as_ptr()) as *const libc::c_char);
            }
        };
        {
            {
                {
                    (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                };
                {
                    (*libcc2rs::cout_unsafe()).put(*a_2);
                }
            };
            {
                {
                    (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                };
                {
                    (*libcc2rs::cout_unsafe()).put(*a_3);
                }
            }
        }
    };
    {
        (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
    };
}
pub unsafe fn print_178(t: LvalueRef<Const<CxxVector<(i32, Vec<libc::c_char>)>>>) {
    let t = t.as_ptr() as *const CxxVector<(i32, Vec<libc::c_char>)>;
    {
        let _o: *mut Stream = &mut (*libcc2rs::cout_unsafe());
        operator_shl_175(LvalueRef::bind(_o), LvalueRef::bind(t))
    };
    ();
    {
        (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
    };
}
pub unsafe fn print_179(
    t: LvalueRef<Const<Vec<libc::c_char>>>,
    a_1: LvalueRef<Const<i32>>,
    a_2: LvalueRef<Const<i32>>,
    a_3: LvalueRef<Const<i32>>,
    a_4: LvalueRef<Const<i32>>,
) {
    let t = t.as_ptr() as *const Vec<libc::c_char>;
    let a_1 = a_1.as_ptr() as *const i32;
    let a_2 = a_2.as_ptr() as *const i32;
    let a_3 = a_3.as_ptr() as *const i32;
    let a_4 = a_4.as_ptr() as *const i32;
    {
        (*libcc2rs::cout_unsafe()).put_str(&string_bytes(&(*t)));
    };
    {
        {
            {
                (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
            };
            {
                (*libcc2rs::cout_unsafe()).put(*a_1);
            }
        };
        {
            {
                {
                    (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                };
                {
                    (*libcc2rs::cout_unsafe()).put(*a_2);
                }
            };
            {
                {
                    {
                        (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put(*a_3);
                    }
                };
                {
                    {
                        (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put(*a_4);
                    }
                }
            }
        }
    };
    {
        (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
    };
}
pub unsafe fn print_180(t: LvalueRef<Const<(i32, i32)>>) {
    let t = t.as_ptr() as *const (i32, i32);
    {
        let _o: *mut Stream = &mut (*libcc2rs::cout_unsafe());
        operator_shl_174(LvalueRef::bind(_o), LvalueRef::bind(t))
    };
    ();
    {
        (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
    };
}
pub unsafe fn print_181(t: LvalueRef<Const<i32>>) {
    let t = t.as_ptr() as *const i32;
    {
        (*libcc2rs::cout_unsafe()).put(*t);
    };
    ();
    {
        (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
    };
}
pub unsafe fn print_182(t: LvalueRef<Const<CxxVector<i32>>>, a: LvalueRef<Const<bool>>) {
    let t = t.as_ptr() as *const CxxVector<i32>;
    let a = a.as_ptr() as *const bool;
    {
        let _o: *mut Stream = &mut (*libcc2rs::cout_unsafe());
        operator_shl_176(LvalueRef::bind(_o), LvalueRef::bind(t))
    };
    {
        {
            (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
        };
        {
            (*libcc2rs::cout_unsafe()).put(*a);
        }
    };
    {
        (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
    };
}
pub unsafe fn str_183(__return: *mut Vec<libc::c_char>, mut x: u128) {
    let mut s: Vec<libc::c_char> = vec![0];
    let _dtor_s = DestroyGuard::new(&raw mut s);
    let mut __do_while = true;
    'loop_: while __do_while
        || ({
            x = (x).wrapping_div(10_u128);
            x
        } != 0)
    {
        __do_while = false;
        {
            (s).append_chars(&[((('0' as libc::c_char) as i32)
                + (((x).wrapping_rem(10_u128)) as i32))
                as libc::c_char]);
        };
    }
    {
        temporary!(__tmp_178: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_179: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_178 = RandomAccessIterator::Vec((s).as_mut_ptr()));
            temporary!(__tmp_179 = RandomAccessIterator::Vec((s).as_mut_ptr().add((s).len() - 1)));
            reverse_184(
                ParameterObject::bind(&mut __tmp_178),
                ParameterObject::bind(&mut __tmp_179),
            )
        }
    };
    __return.write(std::mem::replace(&mut s, vec![0]));
    return;
}
pub static mut P_185: std::cell::LazyCell<i32> = std::cell::LazyCell::new(|| unsafe { 998244353 });
pub unsafe fn operator_add_186(mut a: mint, mut b: mint) -> mint {
    return *((mint::operator_add_assign(LvalueRef::bind(&raw mut a), b)).as_ptr() as *mut mint);
}
pub unsafe fn operator_mul_187(mut a: mint, mut b: mint) -> mint {
    return *((mint::operator_mul_assign(LvalueRef::bind(&raw mut a), b)).as_ptr() as *mut mint);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct mint {
    pub v: i32,
}
impl mint {
    pub unsafe fn constructor_1(this: *mut Self, mut x: i64) {
        (&raw mut (*this).v).write(
            ((((x) % ((*std::cell::LazyCell::force_mut(&mut *&raw mut P_185)) as i64))
                + ((*std::cell::LazyCell::force_mut(&mut *&raw mut P_185)) as i64))
                % ((*std::cell::LazyCell::force_mut(&mut *&raw mut P_185)) as i64))
                as i32,
        );
    }
    pub unsafe fn operator_add_assign(this: LvalueRef<Self>, mut o: mint) -> LvalueRef<mint> {
        let this = this.as_ptr() as *mut mint;
        if ({
            (*this).v += o.v;
            (*this).v
        }) >= (*std::cell::LazyCell::force_mut(&mut *&raw mut P_185))
        {
            (*this).v -= *std::cell::LazyCell::force_mut(&mut *&raw mut P_185);
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_mul_assign(this: LvalueRef<Self>, mut o: mint) -> LvalueRef<mint> {
        let this = this.as_ptr() as *mut mint;
        (*this).v = ((((1_i64) * ((*this).v as i64)) * (o.v as i64))
            % ((*std::cell::LazyCell::force_mut(&mut *&raw mut P_185)) as i64))
            as i32;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn pow(this: LvalueRef<Const<Self>>, mut e: i64) -> mint {
        let this = this.as_ptr() as *const mint;
        object!(r, mint::constructor_1(1_i64));
        let mut b: mint = *this;
        'loop_: while e != 0 {
            'for_body: {
                if ((e) & (1_i64)) != 0 {
                    mint::operator_mul_assign(LvalueRef::bind(&raw mut r), b);
                }
            }
            {
                e >>= 1;
                {
                    let _o: mint = b;
                    mint::operator_mul_assign(LvalueRef::bind(&raw mut b), _o)
                }
            };
        }
        return r;
    }
    pub unsafe fn inv(this: LvalueRef<Const<Self>>) -> mint {
        let this = this.as_ptr() as *const mint;
        return mint::pow(
            LvalueRef::bind(this),
            ((*std::cell::LazyCell::force_mut(&mut *&raw mut P_185)) - (2)) as i64,
        );
    }
}
pub unsafe fn ntt_188(a: LvalueRef<CxxVector<mint>>, mut inv: bool) {
    let a = a.as_ptr() as *mut CxxVector<mint>;
    let mut n: i32 = ((*a).size()) as i32;
    {
        let mut i: i32 = 1;
        let mut j: i32 = 0;
        'loop_: while (i) < (n) {
            'for_body: {
                let mut b: i32 = (n) >> (1);
                'loop_: while ((j) & (b)) != 0 {
                    'for_body: {
                        j ^= b;
                    }
                    b >>= 1;
                }
                j ^= b;
                if (i) < (j) {
                    swap(
                        (&mut *(*a).element(i as usize)).bind_lvalue(),
                        (&mut *(*a).element(j as usize)).bind_lvalue(),
                    );
                }
            }
            i.prefix_inc();
        }
    }
    {
        let mut len: i32 = 2;
        'loop_: while (len) <= (n) {
            'for_body: {
                let mut w: mint = {
                    temporary!(__tmp_180: mint = ZeroInitialization::zero_init());
                    mint::pow(
                        LvalueRef::bind(
                            &(*(temporary!(
                                __tmp_180,
                                mint::constructor_1(&raw mut __tmp_180, 3_i64)
                            ))),
                        ),
                        (((*std::cell::LazyCell::force_mut(&mut *&raw mut P_185)) - (1)) / (len))
                            as i64,
                    )
                };
                if inv {
                    w = mint::inv(LvalueRef::bind(&raw const w));
                }
                {
                    let mut i: i32 = 0;
                    'loop_: while (i) < (n) {
                        'for_body: {
                            object!(x, mint::constructor_1(1_i64));
                            {
                                let mut k: i32 = 0;
                                'loop_: while (k) < ((len) / (2)) {
                                    'for_body: {
                                        let mut u: mint = *(*a).element(((i) + (k)) as usize);
                                        let mut t: mint = {
                                            let _a: mint = *(*a)
                                                .element((((i) + (k)) + ((len) / (2))) as usize);
                                            operator_mul_187(_a, x)
                                        };
                                        (*(*a).element(((i) + (k)) as usize)) = {
                                            let _a: mint = u;
                                            operator_add_186(_a, t)
                                        };
                                        (*(*a).element((((i) + (k)) + ((len) / (2))) as usize)) = {
                                            let _a: mint = u;
                                            operator_add_186(_a, {
                                                let mut __v: mint = ZeroInitialization::zero_init();
                                                mint::constructor_1(
                                                    &raw mut __v,
                                                    ((*std::cell::LazyCell::force_mut(
                                                        &mut *&raw mut P_185,
                                                    )) - (t.v))
                                                        as i64,
                                                );
                                                __v
                                            })
                                        };
                                        mint::operator_mul_assign(LvalueRef::bind(&raw mut x), w);
                                    }
                                    k.prefix_inc();
                                }
                            }
                        }
                        i += len;
                    }
                }
            }
            len <<= 1;
        }
    }
    if inv {
        let mut d: mint = {
            temporary!(__tmp_181: mint = ZeroInitialization::zero_init());
            mint::inv(LvalueRef::bind(
                &(*(temporary!(__tmp_181, mint::constructor_1(&raw mut __tmp_181, n as i64)))),
            ))
        };
        {
            let mut __begin2: RandomAccessIterator<mint> = (*a).begin();
            let mut __end2: RandomAccessIterator<mint> = (*a).end();
            'loop_: for _ in Iterator::new(
                (&mut __begin2).bind_lvalue(),
                (&mut __end2).bind_lvalue_const(),
            ) {
                let x: *mut mint = &mut (*((Indirection::indirection(
                    (&mut __begin2).bind_lvalue_const(),
                ))
                .as_ptr() as *mut mint));
                mint::operator_mul_assign(LvalueRef::bind(&raw mut (*x)), d);
            }
        }
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    {
        temporary!(__tmp_182: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_183: f64 = ZeroInitialization::zero_init());
        temporary!(__tmp_184: libc::c_char = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_182 = 1);
            temporary!(__tmp_183 = 3.5_f64);
            temporary!(__tmp_184 = 'c' as libc::c_char);
            print_177(
                LvalueRef::bind(&mut __tmp_182),
                &std::mem::transmute(*b"two\0"),
                LvalueRef::bind(&mut __tmp_183),
                LvalueRef::bind(&mut __tmp_184),
            )
        }
    };
    {
        temporary!(__tmp_186: [ (i32, Vec<libc::c_char>) ; 2] = ZeroInitialization::zero_init());
        temporary!(__tmp_185: CxxVector<(i32, Vec<libc::c_char>)> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_185,
                Constructor::construct(
                    &raw mut __tmp_185,
                    ((&mut (CxxInitializerList::new(
                        temporary!(
                            __tmp_186 = [
                                (
                                    1,
                                    std::slice::from_raw_parts(
                                        c"a".as_ptr(),
                                        (0..).take_while(|&i| *(c"a".as_ptr()).add(i) != 0).count()
                                            + 1
                                    )
                                    .to_vec()
                                ),
                                (
                                    2,
                                    std::slice::from_raw_parts(
                                        c"b".as_ptr(),
                                        (0..).take_while(|&i| *(c"b".as_ptr()).add(i) != 0).count()
                                            + 1
                                    )
                                    .to_vec()
                                ),
                            ]
                        ) as *const (i32, Vec<libc::c_char>),
                        2
                    )))
                        .bind_parameter_object(),)
                )
            );
            print_178(LvalueRef::bind(&mut __tmp_185))
        }
    };
    {
        temporary!(__tmp_187: Vec<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_188: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_189: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_190: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_191: i32 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_187, str_183(&raw mut __tmp_187, (1_u128) << (100),));
            temporary!(__tmp_188 = __lg_189(1000,));
            temporary!(__tmp_189 = __gcd_190(84, 36,));
            temporary!(__tmp_190 = (1_u64).leading_zeros() as i32);
            temporary!(__tmp_191 = (8_u32).trailing_zeros() as i32);
            print_179(
                LvalueRef::bind(&mut __tmp_187),
                LvalueRef::bind(&mut __tmp_188),
                LvalueRef::bind(&mut __tmp_189),
                LvalueRef::bind(&mut __tmp_190),
                LvalueRef::bind(&mut __tmp_191),
            )
        }
    };
    object!(a, CxxVector<mint>, |a| Constructor::construct(
        a,
        (8_usize,)
    ));
    object!(b, CxxVector<mint>, |b| Constructor::construct(
        b,
        (8_usize,)
    ));
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (4) {
            'for_body: {
                {
                    (*(a).element(i as usize)) = {
                        let mut __v: mint = ZeroInitialization::zero_init();
                        mint::constructor_1(&raw mut __v, ((i) + (1)) as i64);
                        __v
                    };
                    (*(b).element(i as usize)) = {
                        let mut __v: mint = ZeroInitialization::zero_init();
                        mint::constructor_1(&raw mut __v, ((2) * (i)) as i64);
                        __v
                    }
                };
            }
            i.prefix_inc();
        }
    }
    ntt_188(LvalueRef::bind(&mut a), false);
    ntt_188(LvalueRef::bind(&mut b), false);
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (8) {
            'for_body: {
                {
                    let _o: mint = *(b).element(i as usize);
                    mint::operator_mul_assign(
                        LvalueRef::bind(&raw mut (*(a).element(i as usize))),
                        _o,
                    )
                };
            }
            i.prefix_inc();
        }
    }
    ntt_188(LvalueRef::bind(&mut a), true);
    {
        let mut __begin1: RandomAccessIterator<mint> = (a).begin();
        let mut __end1: RandomAccessIterator<mint> = (a).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut x: mint = *((Indirection::indirection((&mut __begin1).bind_lvalue_const()))
                .as_ptr() as *mut mint);
            {
                {
                    (*libcc2rs::cout_unsafe()).put(x.v);
                };
                {
                    (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                }
            };
        }
    }
    {
        (*libcc2rs::cout_unsafe()).endl();
    };
    let mut cmp: FnPtr<Generic> = lambda!(Generic, {}, |x: LvalueRef<Const<(i32, i32)>>,
                                                        y: LvalueRef<Const<(i32, i32)>>|
     -> bool {
        let x = x.as_ptr() as *const (i32, i32);
        let y = y.as_ptr() as *const (i32, i32);
        return ((*x).1) > ((*y).1);
    });
    object!(q, std_priority_queue_std_pair_int__int___std_vector_std_pair_int__int___std_allocator_std_pair_int__int______lambda_at_number_theoretic_transform_cpp_104_14__::constructor_2(LvalueRef::bind(& cmp )));
    {
        temporary!(__tmp_192: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_193: i32 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_192 = 1);
            temporary!(__tmp_193 = 5);
            std_priority_queue_std_pair_int__int___std_vector_std_pair_int__int___std_allocator_std_pair_int__int______lambda_at_number_theoretic_transform_cpp_104_14__::emplace_19_int_int ( LvalueRef::bind(&raw mut q ) , RvalueRef ::bind ( & mut __tmp_192 ) , RvalueRef ::bind ( & mut __tmp_193 ) , )
        }
    };
    {
        temporary!(__tmp_194: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_195: i32 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_194 = 2);
            temporary!(__tmp_195 = 3);
            std_priority_queue_std_pair_int__int___std_vector_std_pair_int__int___std_allocator_std_pair_int__int______lambda_at_number_theoretic_transform_cpp_104_14__::emplace_19_int_int ( LvalueRef::bind(&raw mut q ) , RvalueRef ::bind ( & mut __tmp_194 ) , RvalueRef ::bind ( & mut __tmp_195 ) , )
        }
    };
    print_180 ( LvalueRef ::bind (  (std_priority_queue_std_pair_int__int___std_vector_std_pair_int__int___std_allocator_std_pair_int__int______lambda_at_number_theoretic_transform_cpp_104_14__::top ( LvalueRef::bind(&raw const q ) , ) ).as_ptr() as *const (i32, i32)   ) , ) ;
    let mut m: [[i32; 3]; 2] = [[1, 2, 3], [4, 5, 6]];
    let mut s: i32 = 0;
    {
        let mut __begin1: *mut [i32; 3] = array_begin_191(LvalueRef::bind(&mut m));
        let mut __end1: *mut [i32; 3] = array_end_192(LvalueRef::bind(&mut m));
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let __decomp_193: *mut [i32; 3] = &mut (*__begin1);
            let x: *mut i32 = &raw mut (&mut (*__decomp_193))[0];
            let y: *mut i32 = &raw mut (&mut (*__decomp_193))[1];
            let z: *mut i32 = &raw mut (&mut (*__decomp_193))[2];
            s += ((*x) * (*y)) * (*z);
        }
    }
    print_181(LvalueRef::bind(&s));
    let mut start : std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ = std_chrono_steady_clock::now ( ) ;
    object!(rng,  std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  , |rng| { temporary!(__tmp_197: std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ = ZeroInitialization::zero_init());temporary!(__tmp_196: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::constructor_2(rng,   std_chrono_duration_long__std_ratio_1__1000000000__::count ( LvalueRef::bind(& ( * (temporary!(__tmp_196 = std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___::time_since_epoch ( LvalueRef::bind(& ( * (temporary!(__tmp_197 = std_chrono_steady_clock::now ( ) ) ) ) ) , ) ) ) ) ) , ) as u64   )  });
    object!(p, CxxVector<i32>, |p| Constructor::construct(
        p,
        (10_usize,)
    ));
    {
        temporary!(__tmp_198: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_199: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_198 = (p).begin());
            temporary!(__tmp_199 = (p).end());
            iota_194(
                ParameterObject::bind(&mut __tmp_198),
                ParameterObject::bind(&mut __tmp_199),
                0,
            )
        }
    };
    {
        temporary!(__tmp_200: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_201: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_200 = (p).begin());
            temporary!(__tmp_201 = (p).end());
            shuffle_195(
                ParameterObject::bind(&mut __tmp_200),
                ParameterObject::bind(&mut __tmp_201),
                LvalueRef::bind(&mut rng),
            )
        }
    };
    {
        temporary!(__tmp_202: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_203: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(__tmp_202 = (p).begin()))
                .bind_parameter_object()
                .as_ptr();
            let __last = (temporary!(__tmp_203 = (p).end()))
                .bind_parameter_object()
                .as_ptr();
            let mut __n: isize = 0;
            Subtraction::subtraction(
                &raw mut __n,
                __last.bind_lvalue_const(),
                __first.bind_lvalue_const(),
            );
            let __at = |__i: isize| -> *mut i32 {
                Subscripting::subscripting(__first.bind_lvalue_const(), (&__i).bind_lvalue_const())
                    .as_ptr()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| {
                let __a = __at(__x) as *const i32;
                let __b = __at(__y) as *const i32;
                if LessThanComparable::is_less(__a.bind_lvalue_const(), __b.bind_lvalue_const()) {
                    std::cmp::Ordering::Less
                } else if LessThanComparable::is_less(
                    __b.bind_lvalue_const(),
                    __a.bind_lvalue_const(),
                ) {
                    std::cmp::Ordering::Greater
                } else {
                    std::cmp::Ordering::Equal
                }
            });
            let __values: Vec<_> = __order
                .iter()
                .map(|&__i| std::ptr::read(__at(__i)))
                .collect();
            for (__i, __v) in (0..__n).zip(__values) {
                std::ptr::write(__at(__i), __v);
            }
        }
    };
    {
        temporary!(__tmp_206: std_chrono_time_point_std_chrono_steady_clock__std_chrono_duration_long__std_ratio_1__1000000000___ = ZeroInitialization::zero_init());
        temporary!(__tmp_205: std_chrono_duration_long__std_ratio_1__1000000000__ = ZeroInitialization::zero_init());
        temporary!(__tmp_204: bool = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_204 =
                    (std_chrono_duration_long__std_ratio_1__1000000000__::count(LvalueRef::bind(
                        &(*(temporary!(
                            __tmp_205 = {
                                temporary!(__tmp_206 = std_chrono_steady_clock::now());
                                operator_sub_48(
                                    LvalueRef::bind(&mut __tmp_206),
                                    LvalueRef::bind(&start),
                                )
                            }
                        )))
                    ),)) > (0_i64)
            );
            print_182(LvalueRef::bind(&p), LvalueRef::bind(&mut __tmp_204))
        }
    };
    let mut buf: [libc::c_char; 20] = [0 as libc::c_char; 20];
    libc::scanf(c"%19s".as_ptr() as *const libc::c_char, buf.as_mut_ptr());
    let mut k: i32 = 0_i32;
    {
        (*libcc2rs::cin_unsafe()).extract(&mut k);
    };
    assert!((*libcc2rs::cin_unsafe()).is_failed());
    libc::fprintf(
        c_stderr() as *mut ::libc::FILE,
        c"dbg\n".as_ptr() as *const libc::c_char,
    );
    0
}
pub unsafe fn advance_by_196(
    it: LvalueRef<*const libc::c_char>,
    mut n: i64,
    mut _a2: RandomAccessIteratorTag,
) {
    let it = it.as_ptr() as *mut *const libc::c_char;
    (*it) = (*it).wrapping_add(n as usize);
}
pub unsafe fn advance_by_197(
    it: LvalueRef<*const i32>,
    mut n: i64,
    mut _a2: RandomAccessIteratorTag,
) {
    let it = it.as_ptr() as *mut *const i32;
    (*it) = (*it).wrapping_add(n as usize);
}
pub unsafe fn advance_by_198(
    it: LvalueRef<RandomAccessIterator<libc::c_char>>,
    mut n: i64,
    mut _a2: RandomAccessIteratorTag,
) {
    let it = it.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
    AdditionAssignment::addition_assignment(
        (it).bind_lvalue(),
        (&(n as isize)).bind_lvalue_const(),
    )
    .as_ptr();
}
pub unsafe fn advance_199(it: LvalueRef<*const libc::c_char>, mut n: i64) {
    let it = it.as_ptr() as *mut *const libc::c_char;
    advance_by_196(LvalueRef::bind(it), n, RandomAccessIteratorTag);
}
pub unsafe fn advance_200(it: LvalueRef<*const i32>, mut n: i64) {
    let it = it.as_ptr() as *mut *const i32;
    advance_by_197(LvalueRef::bind(it), n, RandomAccessIteratorTag);
}
pub unsafe fn advance_201(it: LvalueRef<RandomAccessIterator<libc::c_char>>, mut n: i64) {
    let it = it.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
    advance_by_198(LvalueRef::bind(it), n, RandomAccessIteratorTag);
}
pub unsafe fn distance_between_202(
    mut first: *const libc::c_char,
    mut last: *const libc::c_char,
    mut _a2: RandomAccessIteratorTag,
) -> isize {
    return ((last as usize).wrapping_sub(first as usize).cast_signed()
        / ::std::mem::size_of::<libc::c_char>().cast_signed()) as i64 as isize;
}
pub unsafe fn distance_between_203(
    mut first: *const i32,
    mut last: *const i32,
    mut _a2: RandomAccessIteratorTag,
) -> isize {
    return ((last as usize).wrapping_sub(first as usize).cast_signed()
        / ::std::mem::size_of::<i32>().cast_signed()) as i64 as isize;
}
pub unsafe fn distance_between_204(
    first: ParameterObject<RandomAccessIterator<libc::c_char>>,
    last: ParameterObject<RandomAccessIterator<libc::c_char>>,
    mut _a2: RandomAccessIteratorTag,
) -> isize {
    let first = first.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
    let last = last.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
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
pub unsafe fn distance_135(mut first: *const libc::c_char, mut last: *const libc::c_char) -> isize {
    return distance_between_202(first, last, RandomAccessIteratorTag);
}
pub unsafe fn distance_136(mut first: *const i32, mut last: *const i32) -> isize {
    return distance_between_203(first, last, RandomAccessIteratorTag);
}
pub unsafe fn distance_137(
    first: ParameterObject<RandomAccessIterator<libc::c_char>>,
    last: ParameterObject<RandomAccessIterator<libc::c_char>>,
) -> isize {
    let first = first.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
    let last = last.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
    {
        temporary!(__tmp_207: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_208: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        return {
            temporary!(
                __tmp_207,
                Constructor::construct(&raw mut __tmp_207, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_208,
                Constructor::construct(&raw mut __tmp_208, ((last).bind_lvalue_const(),))
            );
            distance_between_204(
                ParameterObject::bind(&mut __tmp_207),
                ParameterObject::bind(&mut __tmp_208),
                RandomAccessIteratorTag,
            )
        };
    };
}
pub unsafe fn next_130(mut it: *const libc::c_char, mut n: isize) -> *const libc::c_char {
    advance_199(LvalueRef::bind(&mut it), n as i64);
    return it;
}
pub unsafe fn next_132(mut it: *const i32, mut n: isize) -> *const i32 {
    advance_200(LvalueRef::bind(&mut it), n as i64);
    return it;
}
pub unsafe fn next_134(
    __return: *mut RandomAccessIterator<libc::c_char>,
    it: ParameterObject<RandomAccessIterator<libc::c_char>>,
    mut n: isize,
) {
    let it = it.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
    advance_201(LvalueRef::bind(it), n as i64);
    Constructor::construct(__return, ((it).bind_rvalue(),));
    return;
}
pub unsafe fn iter_swap_205(
    a: ParameterObject<RandomAccessIterator<libc::c_char>>,
    b: ParameterObject<RandomAccessIterator<libc::c_char>>,
) {
    let a = a.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
    let b = b.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
    swap(
        ((Indirection::indirection((a).bind_lvalue_const())).as_ptr() as *mut libc::c_char)
            .bind_lvalue(),
        ((Indirection::indirection((b).bind_lvalue_const())).as_ptr() as *mut libc::c_char)
            .bind_lvalue(),
    );
}
pub unsafe fn iter_swap_206(
    a: ParameterObject<RandomAccessIterator<i32>>,
    b: ParameterObject<RandomAccessIterator<i32>>,
) {
    let a = a.as_ptr() as *mut RandomAccessIterator<i32>;
    let b = b.as_ptr() as *mut RandomAccessIterator<i32>;
    swap(
        ((Indirection::indirection((a).bind_lvalue_const())).as_ptr() as *mut i32).bind_lvalue(),
        ((Indirection::indirection((b).bind_lvalue_const())).as_ptr() as *mut i32).bind_lvalue(),
    );
}
pub unsafe fn reverse_184(
    first: ParameterObject<RandomAccessIterator<libc::c_char>>,
    last: ParameterObject<RandomAccessIterator<libc::c_char>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
    let last = last.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        PrefixDecrement::prefix_decrement((last).bind_lvalue()).as_ptr();
        if Cpp17EqualityComparable::is_equal(
            (first).bind_lvalue_const(),
            (last).bind_lvalue_const(),
        ) {
            return;
        }
        {
            temporary!(__tmp_209: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_210: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_209,
                    Constructor::construct(&raw mut __tmp_209, ((first).bind_lvalue_const(),))
                );
                temporary!(
                    __tmp_210,
                    Constructor::construct(&raw mut __tmp_210, ((last).bind_lvalue_const(),))
                );
                iter_swap_205(
                    ParameterObject::bind(&mut __tmp_209),
                    ParameterObject::bind(&mut __tmp_210),
                )
            }
        };
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
}
pub unsafe fn heap_rise_207(
    first: ParameterObject<RandomAccessIterator<(i32, i32)>>,
    mut hole: i64,
    mut top: i64,
    value: LvalueRef<(i32, i32)>,
    mut comp: FnPtr<Generic>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<(i32, i32)>;
    let value = value.as_ptr() as *mut (i32, i32);
    'loop_: while (hole) > (top) {
        let mut parent: i64 = ((hole) - (1_i64)) / (2_i64);
        if !(comp
            .spec::<fn(LvalueRef<Const<(i32, i32)>>, LvalueRef<Const<(i32, i32)>>) -> bool>(0)
            .call(
                LvalueRef::bind(
                    &(*Subscripting::subscripting(
                        (first).bind_lvalue_const(),
                        (&(parent as isize)).bind_lvalue_const(),
                    )
                    .as_ptr()),
                ),
                LvalueRef::bind(value),
            ))
        {
            break;
        }
        match (Subscripting::subscripting(
            (first).bind_lvalue_const(),
            (&(parent as isize)).bind_lvalue_const(),
        )
        .as_ptr() as *mut (i32, i32),)
        {
            (__tmp_211,) => MoveAssignable::move_assign(
                (Subscripting::subscripting(
                    (first).bind_lvalue_const(),
                    (&(hole as isize)).bind_lvalue_const(),
                )
                .as_ptr())
                .bind_lvalue(),
                (__tmp_211).bind_rvalue(),
            )
            .as_ptr(),
        };
        hole = parent;
    }
    MoveAssignable::move_assign(
        (Subscripting::subscripting(
            (first).bind_lvalue_const(),
            (&(hole as isize)).bind_lvalue_const(),
        )
        .as_ptr())
        .bind_lvalue(),
        (value).bind_rvalue(),
    )
    .as_ptr();
}
pub unsafe fn push_heap_42(
    first: ParameterObject<RandomAccessIterator<(i32, i32)>>,
    last: ParameterObject<RandomAccessIterator<(i32, i32)>>,
    mut comp: FnPtr<Generic>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<(i32, i32)>;
    let last = last.as_ptr() as *mut RandomAccessIterator<(i32, i32)>;
    let mut n: isize = {
        let mut __r: isize = 0;
        Subtraction::subtraction(
            &raw mut __r,
            (last).bind_lvalue_const(),
            (first).bind_lvalue_const(),
        );
        __r
    };
    if (n) > (1_isize) {
        object!(value, (i32, i32), |value| Constructor::construct(
            value,
            ((Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&((n) - (1_isize))).bind_lvalue_const()
            )
            .as_ptr())
            .bind_rvalue(),)
        ));
        {
            temporary!(__tmp_212: RandomAccessIterator<(i32, i32)> = ZeroInitialization::zero_init());
            {
                temporary!(
                    __tmp_212,
                    Constructor::construct(&raw mut __tmp_212, ((first).bind_lvalue_const(),))
                );
                let _hole: i64 = ((n) - (1_isize)) as i64;
                let _top: i64 = ((n) - (n)) as i64;
                heap_rise_207(
                    ParameterObject::bind(&mut __tmp_212),
                    _hole,
                    _top,
                    LvalueRef::bind(&mut value),
                    comp.copy_from(),
                )
            }
        };
    }
}
pub unsafe fn iota_194(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut value: i32,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<i32>;
    let last = last.as_ptr() as *mut RandomAccessIterator<i32>;
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut i32)) =
                value;
            value.prefix_inc();
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
}
pub unsafe fn __lg_189(mut n: i32) -> i32 {
    return (63) - ((n as u64).leading_zeros() as i32);
}
pub unsafe fn __gcd_190(mut m: i32, mut n: i32) -> i32 {
    'loop_: while (n) != (0) {
        let mut rest: i32 = (m) % (n);
        m = n;
        n = rest;
    }
    return m;
}
pub unsafe fn shuffle_195(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<i32>;
    let last = last.as_ptr() as *mut RandomAccessIterator<i32>;
    let g =  g.as_ptr() as *mut std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_  ;
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        return;
    }
    let size: u64 = ({
        let mut __r: isize = 0;
        Subtraction::subtraction(
            &raw mut __r,
            (last).bind_lvalue_const(),
            (first).bind_lvalue_const(),
        );
        __r
    }) as u64;
    let generated : u64 = (   ( std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::max ( ) as u64 ) as u64   ) . wrapping_sub (   ( std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::min ( ) as u64 ) as u64   ) ;
    let mut i: u64 = 1_u64;
    if ((generated).wrapping_div(size)) >= (size) {
        if ((size).wrapping_rem(2_u64)) == (0_u64) {
            let j: u64 = __random_up_to_2(LvalueRef::bind(g), 1_u64);
            {
                temporary!(__tmp_213: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                temporary!(__tmp_214: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_213,
                        Addition::addition(
                            &raw mut __tmp_213,
                            (first).bind_lvalue_const(),
                            (&(i as isize)).bind_lvalue_const()
                        )
                    );
                    temporary!(
                        __tmp_214,
                        Addition::addition(
                            &raw mut __tmp_214,
                            (first).bind_lvalue_const(),
                            (&(j as isize)).bind_lvalue_const()
                        )
                    );
                    iter_swap_206(
                        ParameterObject::bind(&mut __tmp_213),
                        ParameterObject::bind(&mut __tmp_214),
                    )
                }
            };
            i.prefix_inc();
        }
        'loop_: while (i) < (size) {
            let x: u64 = __random_up_to_2(
                LvalueRef::bind(g),
                (((i).wrapping_add(1_u64)).wrapping_mul((i).wrapping_add(2_u64)))
                    .wrapping_sub(1_u64),
            );
            {
                temporary!(__tmp_215: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                temporary!(__tmp_216: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_215,
                        Addition::addition(
                            &raw mut __tmp_215,
                            (first).bind_lvalue_const(),
                            (&(i as isize)).bind_lvalue_const()
                        )
                    );
                    temporary!(
                        __tmp_216,
                        Addition::addition(
                            &raw mut __tmp_216,
                            (first).bind_lvalue_const(),
                            (&(((x).wrapping_div((i).wrapping_add(2_u64))) as isize))
                                .bind_lvalue_const()
                        )
                    );
                    iter_swap_206(
                        ParameterObject::bind(&mut __tmp_215),
                        ParameterObject::bind(&mut __tmp_216),
                    )
                }
            };
            i.prefix_inc();
            {
                temporary!(__tmp_217: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                temporary!(__tmp_218: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_217,
                        Addition::addition(
                            &raw mut __tmp_217,
                            (first).bind_lvalue_const(),
                            (&(i as isize)).bind_lvalue_const()
                        )
                    );
                    temporary!(
                        __tmp_218,
                        Addition::addition(
                            &raw mut __tmp_218,
                            (first).bind_lvalue_const(),
                            (&(((x).wrapping_rem((i).wrapping_add(1_u64))) as isize))
                                .bind_lvalue_const()
                        )
                    );
                    iter_swap_206(
                        ParameterObject::bind(&mut __tmp_217),
                        ParameterObject::bind(&mut __tmp_218),
                    )
                }
            };
            i.prefix_inc();
        }
        return;
    }
    'loop_: while (i) < (size) {
        'for_body: {
            {
                temporary!(__tmp_219: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                temporary!(__tmp_220: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_219,
                        Addition::addition(
                            &raw mut __tmp_219,
                            (first).bind_lvalue_const(),
                            (&(i as isize)).bind_lvalue_const()
                        )
                    );
                    temporary!(
                        __tmp_220,
                        Addition::addition(
                            &raw mut __tmp_220,
                            (first).bind_lvalue_const(),
                            (&(__random_up_to_2(LvalueRef::bind(g), i,) as isize))
                                .bind_lvalue_const()
                        )
                    );
                    iter_swap_206(
                        ParameterObject::bind(&mut __tmp_219),
                        ParameterObject::bind(&mut __tmp_220),
                    )
                }
            };
        }
        i.prefix_inc();
    }
}
pub unsafe fn allocator_allocate_208(
    self_: LvalueRef<CxxAllocator<f64>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut f64 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<f64>;
    return <CxxAllocator<f64> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_209(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut i32 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<i32>;
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_210(
    self_: LvalueRef<CxxAllocator<mint>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut mint {
    let self_ = self_.as_ptr() as *mut CxxAllocator<mint>;
    return <CxxAllocator<mint> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_211(
    self_: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut Vec<libc::c_char> {
    let self_ = self_.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    return <CxxAllocator<Vec<libc::c_char>> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_212(
    self_: LvalueRef<CxxAllocator<std_filesystem_path>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut std_filesystem_path {
    let self_ = self_.as_ptr() as *mut CxxAllocator<std_filesystem_path>;
    return <CxxAllocator<std_filesystem_path> as Cpp17Allocator>::allocate(
        (self_).bind_lvalue(),
        n,
    );
}
pub unsafe fn allocator_allocate_213(
    self_: LvalueRef<CxxAllocator<std_shared_ptr_std_filesystem___cpp2rust_directory_>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut std_shared_ptr_std_filesystem___cpp2rust_directory_ {
    let self_ =
        self_.as_ptr() as *mut CxxAllocator<std_shared_ptr_std_filesystem___cpp2rust_directory_>;
    return <CxxAllocator<std_shared_ptr_std_filesystem___cpp2rust_directory_ > as Cpp17Allocator>::allocate((self_ ).bind_lvalue(),  n  ) ;
}
pub unsafe fn allocator_allocate_214(
    self_: LvalueRef<CxxAllocator<(i32, Vec<libc::c_char>)>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut (i32, Vec<libc::c_char>) {
    let self_ = self_.as_ptr() as *mut CxxAllocator<(i32, Vec<libc::c_char>)>;
    return <CxxAllocator<(i32, Vec<libc::c_char>)> as Cpp17Allocator>::allocate(
        (self_).bind_lvalue(),
        n,
    );
}
pub unsafe fn allocator_allocate_215(
    self_: LvalueRef<CxxAllocator<(i32, i32)>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut (i32, i32) {
    let self_ = self_.as_ptr() as *mut CxxAllocator<(i32, i32)>;
    return <CxxAllocator<(i32, i32)> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_216(
    self_: LvalueRef<CxxAllocator<u32>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut u32 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<u32>;
    return <CxxAllocator<u32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_217(
    self_: LvalueRef<CxxAllocator<bool>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut bool {
    let self_ = self_.as_ptr() as *mut CxxAllocator<bool>;
    return <CxxAllocator<bool> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_218(
    self_: LvalueRef<CxxAllocator<libc::c_char>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut libc::c_char {
    let self_ = self_.as_ptr() as *mut CxxAllocator<libc::c_char>;
    return <CxxAllocator<libc::c_char> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_219(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut i32 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<i32>;
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_220(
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
pub unsafe fn allocator_allocate_221(
    self_: LvalueRef<CxxAllocator<std___cpp2rust_regex_state>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut std___cpp2rust_regex_state {
    let self_ = self_.as_ptr() as *mut CxxAllocator<std___cpp2rust_regex_state>;
    return <CxxAllocator<std___cpp2rust_regex_state> as Cpp17Allocator>::allocate(
        (self_).bind_lvalue(),
        n,
    );
}
pub unsafe fn allocator_allocate_222(
    self_: LvalueRef<CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_char__>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut std___cpp2rust_regex_matcher_std_regex_traits_char__ {
    let self_ =
        self_.as_ptr() as *mut CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_char__>;
    return <CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_char__ > as Cpp17Allocator>::allocate((self_ ).bind_lvalue(),  n  ) ;
}
pub unsafe fn allocator_allocate_223(
    self_: LvalueRef<CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__ {
    let self_ = self_.as_ptr()
        as *mut CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__>;
    return <CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__ > as Cpp17Allocator>::allocate((self_ ).bind_lvalue(),  n  ) ;
}
pub unsafe fn allocator_allocate_224(
    self_: LvalueRef<CxxAllocator<u64>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut u64 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<u64>;
    return <CxxAllocator<u64> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_225(
    self_: LvalueRef<CxxAllocator<i64>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut i64 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<i64>;
    return <CxxAllocator<i64> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_226(
    self_: LvalueRef<CxxAllocator<std_sub_match_const_char_ptr_>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut std_sub_match_const_char_ptr_ {
    let self_ = self_.as_ptr() as *mut CxxAllocator<std_sub_match_const_char_ptr_>;
    return <CxxAllocator<std_sub_match_const_char_ptr_> as Cpp17Allocator>::allocate(
        (self_).bind_lvalue(),
        n,
    );
}
pub unsafe fn allocator_allocate_227(
    self_: LvalueRef<CxxAllocator<std_sub_match_const_wchar_t_ptr_>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut std_sub_match_const_wchar_t_ptr_ {
    let self_ = self_.as_ptr() as *mut CxxAllocator<std_sub_match_const_wchar_t_ptr_>;
    return <CxxAllocator<std_sub_match_const_wchar_t_ptr_> as Cpp17Allocator>::allocate(
        (self_).bind_lvalue(),
        n,
    );
}
pub unsafe fn allocator_allocate_228(
    self_: LvalueRef<
        CxxAllocator<
            std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
        >,
    >,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___ {
    let self_ = self_.as_ptr()
        as *mut CxxAllocator<
            std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
        >;
    return <CxxAllocator<
        std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
    > as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_229(
    self_: LvalueRef<
        CxxAllocator<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture>,
    >,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture {
    let self_ = self_.as_ptr()
        as *mut CxxAllocator<
            std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture,
        >;
    return <CxxAllocator<
        std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture,
    > as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_230(
    self_: LvalueRef<
        CxxAllocator<
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
        >,
    >,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture {
    let self_ = self_.as_ptr()
        as *mut CxxAllocator<
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
        >;
    return <CxxAllocator<
        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
    > as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}pub unsafe fn allocator_allocate_231 ( self_: LvalueRef<CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture> >, mut n : usize , mut _a2 : *const ::libc::c_void , ) -> *mut std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture{
    let self_ =  self_.as_ptr() as *mut CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture>  ;
    return <CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture > as Cpp17Allocator>::allocate((self_ ).bind_lvalue(),  n  ) ;
}
pub unsafe fn allocator_allocate_232(
    self_: LvalueRef<
        CxxAllocator<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame>,
    >,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame {
    let self_ = self_.as_ptr()
        as *mut CxxAllocator<
            std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame,
        >;
    return <CxxAllocator<
        std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame,
    > as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_233(
    self_: LvalueRef<
        CxxAllocator<
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame,
        >,
    >,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame {
    let self_ = self_.as_ptr()
        as *mut CxxAllocator<
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame,
        >;
    return <CxxAllocator<
        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame,
    > as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}pub unsafe fn allocator_allocate_234 ( self_: LvalueRef<CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame> >, mut n : usize , mut _a2 : *const ::libc::c_void , ) -> *mut std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame{
    let self_ =  self_.as_ptr() as *mut CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame>  ;
    return <CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame > as Cpp17Allocator>::allocate((self_ ).bind_lvalue(),  n  ) ;
}
pub unsafe fn allocator_max_size_235(_a0: LvalueRef<Const<CxxAllocator<f64>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<f64>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<f64>() as u64) as usize;
}
pub unsafe fn allocator_max_size_236(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub unsafe fn allocator_max_size_237(_a0: LvalueRef<Const<CxxAllocator<mint>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<mint>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<mint>() as u64) as usize;
}
pub unsafe fn allocator_max_size_238(
    _a0: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<Vec<libc::c_char>>() as u64) as usize;
}
pub unsafe fn allocator_max_size_239(
    _a0: LvalueRef<Const<CxxAllocator<std_filesystem_path>>>,
) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<std_filesystem_path>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<std_filesystem_path>() as u64) as usize;
}
pub unsafe fn allocator_max_size_240(
    _a0: LvalueRef<Const<CxxAllocator<std_shared_ptr_std_filesystem___cpp2rust_directory_>>>,
) -> usize {
    let _a0 =
        _a0.as_ptr() as *const CxxAllocator<std_shared_ptr_std_filesystem___cpp2rust_directory_>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(
        ::std::mem::size_of::<std_shared_ptr_std_filesystem___cpp2rust_directory_>() as u64,
    ) as usize;
}
pub unsafe fn allocator_max_size_241(
    _a0: LvalueRef<Const<CxxAllocator<(i32, Vec<libc::c_char>)>>>,
) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<(i32, Vec<libc::c_char>)>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<(i32, Vec<libc::c_char>)>() as u64)
        as usize;
}
pub unsafe fn allocator_max_size_242(_a0: LvalueRef<Const<CxxAllocator<(i32, i32)>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<(i32, i32)>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<(i32, i32)>() as u64) as usize;
}
pub unsafe fn allocator_max_size_243(_a0: LvalueRef<Const<CxxAllocator<u32>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<u32>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<u32>() as u64) as usize;
}
pub unsafe fn allocator_max_size_244(_a0: LvalueRef<Const<CxxAllocator<bool>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<bool>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<bool>() as u64) as usize;
}
pub unsafe fn allocator_max_size_245(_a0: LvalueRef<Const<CxxAllocator<libc::c_char>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<libc::c_char>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<libc::c_char>() as u64) as usize;
}
pub unsafe fn allocator_max_size_246(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub unsafe fn allocator_max_size_247(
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
pub unsafe fn allocator_max_size_248(
    _a0: LvalueRef<Const<CxxAllocator<std___cpp2rust_regex_state>>>,
) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<std___cpp2rust_regex_state>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<std___cpp2rust_regex_state>() as u64)
        as usize;
}
pub unsafe fn allocator_max_size_249(
    _a0: LvalueRef<Const<CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_char__>>>,
) -> usize {
    let _a0 =
        _a0.as_ptr() as *const CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_char__>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(
        ::std::mem::size_of::<std___cpp2rust_regex_matcher_std_regex_traits_char__>() as u64,
    ) as usize;
}
pub unsafe fn allocator_max_size_250(
    _a0: LvalueRef<Const<CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__>>>,
) -> usize {
    let _a0 = _a0.as_ptr()
        as *const CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(
        ::std::mem::size_of::<std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__>() as u64,
    ) as usize;
}
pub unsafe fn allocator_max_size_251(_a0: LvalueRef<Const<CxxAllocator<u64>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<u64>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<u64>() as u64) as usize;
}
pub unsafe fn allocator_max_size_252(_a0: LvalueRef<Const<CxxAllocator<i64>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i64>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i64>() as u64) as usize;
}
pub unsafe fn allocator_max_size_253(
    _a0: LvalueRef<Const<CxxAllocator<std_sub_match_const_char_ptr_>>>,
) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<std_sub_match_const_char_ptr_>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<std_sub_match_const_char_ptr_>() as u64)
        as usize;
}
pub unsafe fn allocator_max_size_254(
    _a0: LvalueRef<Const<CxxAllocator<std_sub_match_const_wchar_t_ptr_>>>,
) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<std_sub_match_const_wchar_t_ptr_>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<std_sub_match_const_wchar_t_ptr_>() as u64)
        as usize;
}
pub unsafe fn allocator_max_size_255(
    _a0: LvalueRef<
        Const<
            CxxAllocator<
                std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
            >,
        >,
    >,
) -> usize {
    let _a0 = _a0.as_ptr()
        as *const CxxAllocator<
            std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
        >;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(
        ::std::mem::size_of::<
            std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
        >() as u64,
    ) as usize;
}
pub unsafe fn allocator_max_size_256(
    _a0: LvalueRef<
        Const<
            CxxAllocator<
                std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture,
            >,
        >,
    >,
) -> usize {
    let _a0 = _a0.as_ptr()
        as *const CxxAllocator<
            std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture,
        >;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(
        ::std::mem::size_of::<
            std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture,
        >() as u64,
    ) as usize;
}
pub unsafe fn allocator_max_size_257(
    _a0: LvalueRef<
        Const<
            CxxAllocator<
                std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
            >,
        >,
    >,
) -> usize {
    let _a0 = _a0.as_ptr()
        as *const CxxAllocator<
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
        >;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(
        ::std::mem::size_of::<
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
        >() as u64,
    ) as usize;
}
pub unsafe fn allocator_max_size_258(
    _a0: LvalueRef<Const<CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture> >>,
) -> usize {
    let _a0 =  _a0.as_ptr() as *const CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture>  ;
    return   (   (   ( - 1_i32 as usize ) as usize   ) . wrapping_div ( 2_usize ) as u64   ) . wrapping_div (   ::std::mem::size_of::<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture>() as u64   ) as usize   ;
}
pub unsafe fn allocator_max_size_259(
    _a0: LvalueRef<
        Const<
            CxxAllocator<
                std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame,
            >,
        >,
    >,
) -> usize {
    let _a0 = _a0.as_ptr()
        as *const CxxAllocator<
            std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame,
        >;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(
        ::std::mem::size_of::<
            std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame,
        >() as u64,
    ) as usize;
}
pub unsafe fn allocator_max_size_260(
    _a0: LvalueRef<
        Const<
            CxxAllocator<
                std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame,
            >,
        >,
    >,
) -> usize {
    let _a0 = _a0.as_ptr()
        as *const CxxAllocator<
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame,
        >;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(
        ::std::mem::size_of::<
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame,
        >() as u64,
    ) as usize;
}
pub unsafe fn allocator_max_size_261(
    _a0: LvalueRef<Const<CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame> >>,
) -> usize {
    let _a0 =  _a0.as_ptr() as *const CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame>  ;
    return   (   (   ( - 1_i32 as usize ) as usize   ) . wrapping_div ( 2_usize ) as u64   ) . wrapping_div (   ::std::mem::size_of::<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame>() as u64   ) as usize   ;
}
pub unsafe fn allocator_construct_262(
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
pub unsafe fn allocator_construct_263(
    _a0: LvalueRef<CxxAllocator<(i32, i32)>>,
    mut object: *mut (i32, i32),
    args: RvalueRef<(i32, i32)>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<(i32, i32)>;
    let args = args.as_ptr() as *mut (i32, i32);
    {
        let __p: *mut (i32, i32) = (object as *mut ::libc::c_void).cast();
        Constructor::construct(__p, ((args).bind_rvalue(),));
        __p
    };
}
pub unsafe fn allocator_construct_264(
    _a0: LvalueRef<CxxAllocator<(i32, i32)>>,
    mut object: *mut (i32, i32),
    args: LvalueRef<Const<(i32, i32)>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<(i32, i32)>;
    let args = args.as_ptr() as *const (i32, i32);
    {
        let __p: *mut (i32, i32) = (object as *mut ::libc::c_void).cast();
        Constructor::construct(__p, ((args).bind_lvalue_const(),));
        __p
    };
}
pub unsafe fn allocator_construct_265(_a0: LvalueRef<CxxAllocator<u32>>, mut object: *mut u32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<u32>;
    {
        let __p: *mut u32 = (object as *mut ::libc::c_void).cast();
        (__p).write(0_u32);
        __p
    };
}
pub unsafe fn allocator_construct_266(
    _a0: LvalueRef<CxxAllocator<f64>>,
    mut object: *mut f64,
    args: LvalueRef<Const<f64>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<f64>;
    let args = args.as_ptr() as *const f64;
    {
        let __p: *mut f64 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_267(
    _a0: LvalueRef<CxxAllocator<libc::c_char>>,
    mut object: *mut libc::c_char,
    args: LvalueRef<Const<libc::c_char>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<libc::c_char>;
    let args = args.as_ptr() as *const libc::c_char;
    {
        let __p: *mut libc::c_char = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_268(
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
pub unsafe fn allocator_construct_269(
    _a0: LvalueRef<CxxAllocator<u32>>,
    mut object: *mut u32,
    args: LvalueRef<Const<u32>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<u32>;
    let args = args.as_ptr() as *const u32;
    {
        let __p: *mut u32 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_270(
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
pub unsafe fn allocator_construct_271(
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
pub unsafe fn allocator_construct_272(
    _a0: LvalueRef<
        CxxAllocator<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
    mut object: *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
    args: LvalueRef<
        Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
) {
    let _a0 = _a0.as_ptr()
        as *mut CxxAllocator<
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        >;
    let args = args.as_ptr()
        as *const std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
    {
        let __p: *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ =
            (object as *mut ::libc::c_void).cast();
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_3(
            __p,
            LvalueRef::bind(args),
        );
        __p
    };
}
pub unsafe fn allocator_construct_273(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_regex_state>>,
    mut object: *mut std___cpp2rust_regex_state,
    args: LvalueRef<Const<std___cpp2rust_regex_state>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<std___cpp2rust_regex_state>;
    let args = args.as_ptr() as *const std___cpp2rust_regex_state;
    {
        let __p: *mut std___cpp2rust_regex_state = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_274(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_char__>>,
    mut object: *mut std___cpp2rust_regex_matcher_std_regex_traits_char__,
    args: LvalueRef<Const<std___cpp2rust_regex_matcher_std_regex_traits_char__>>,
) {
    let _a0 =
        _a0.as_ptr() as *mut CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_char__>;
    let args = args.as_ptr() as *const std___cpp2rust_regex_matcher_std_regex_traits_char__;
    {
        let __p: *mut std___cpp2rust_regex_matcher_std_regex_traits_char__ =
            (object as *mut ::libc::c_void).cast();
        (__p).write((*args).clone());
        __p
    };
}
pub unsafe fn allocator_construct_275(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__>>,
    mut object: *mut std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__,
    args: LvalueRef<Const<std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__>>,
) {
    let _a0 =
        _a0.as_ptr() as *mut CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__>;
    let args = args.as_ptr() as *const std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__;
    {
        let __p: *mut std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__ =
            (object as *mut ::libc::c_void).cast();
        std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__::constructor_3(
            __p,
            LvalueRef::bind(args),
        );
        __p
    };
}
pub unsafe fn allocator_construct_276(
    _a0: LvalueRef<CxxAllocator<i64>>,
    mut object: *mut i64,
    args: LvalueRef<Const<i64>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i64>;
    let args = args.as_ptr() as *const i64;
    {
        let __p: *mut i64 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_277(
    _a0: LvalueRef<CxxAllocator<std_sub_match_const_char_ptr_>>,
    mut object: *mut std_sub_match_const_char_ptr_,
    args: LvalueRef<Const<std_sub_match_const_char_ptr_>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<std_sub_match_const_char_ptr_>;
    let args = args.as_ptr() as *const std_sub_match_const_char_ptr_;
    {
        let __p: *mut std_sub_match_const_char_ptr_ = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_278(
    _a0: LvalueRef<CxxAllocator<std_sub_match_const_wchar_t_ptr_>>,
    mut object: *mut std_sub_match_const_wchar_t_ptr_,
    args: LvalueRef<Const<std_sub_match_const_wchar_t_ptr_>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<std_sub_match_const_wchar_t_ptr_>;
    let args = args.as_ptr() as *const std_sub_match_const_wchar_t_ptr_;
    {
        let __p: *mut std_sub_match_const_wchar_t_ptr_ = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_279(
    _a0: LvalueRef<
        CxxAllocator<
            std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
        >,
    >,
    mut object : *mut std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
    args: LvalueRef<
        Const<std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___>,
    >,
) {
    let _a0 = _a0.as_ptr()
        as *mut CxxAllocator<
            std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
        >;
    let args =  args.as_ptr() as *const std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___  ;
    {
        let __p: *mut std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___  = (  object as *mut ::libc::c_void   ).cast();
        (__p).write((*args).clone());
        __p
    };
}
pub unsafe fn allocator_construct_280(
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
pub unsafe fn allocator_construct_281(
    _a0: LvalueRef<CxxAllocator<std_filesystem_path>>,
    mut object: *mut std_filesystem_path,
    args: LvalueRef<Const<std_filesystem_path>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<std_filesystem_path>;
    let args = args.as_ptr() as *const std_filesystem_path;
    {
        let __p: *mut std_filesystem_path = (object as *mut ::libc::c_void).cast();
        (__p).write((*args).clone());
        __p
    };
}
pub unsafe fn allocator_construct_282(
    _a0: LvalueRef<CxxAllocator<std_shared_ptr_std_filesystem___cpp2rust_directory_>>,
    mut object: *mut std_shared_ptr_std_filesystem___cpp2rust_directory_,
    args: LvalueRef<Const<std_shared_ptr_std_filesystem___cpp2rust_directory_>>,
) {
    let _a0 =
        _a0.as_ptr() as *mut CxxAllocator<std_shared_ptr_std_filesystem___cpp2rust_directory_>;
    let args = args.as_ptr() as *const std_shared_ptr_std_filesystem___cpp2rust_directory_;
    {
        let __p: *mut std_shared_ptr_std_filesystem___cpp2rust_directory_ =
            (object as *mut ::libc::c_void).cast();
        std_shared_ptr_std_filesystem___cpp2rust_directory_::constructor_9(
            __p,
            LvalueRef::bind(args),
        );
        __p
    };
}
pub unsafe fn allocator_construct_283(
    _a0: LvalueRef<CxxAllocator<(i32, Vec<libc::c_char>)>>,
    mut object: *mut (i32, Vec<libc::c_char>),
    args: LvalueRef<Const<(i32, Vec<libc::c_char>)>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<(i32, Vec<libc::c_char>)>;
    let args = args.as_ptr() as *const (i32, Vec<libc::c_char>);
    {
        let __p: *mut (i32, Vec<libc::c_char>) = (object as *mut ::libc::c_void).cast();
        Constructor::construct(__p, ((args).bind_lvalue_const(),));
        __p
    };
}
pub unsafe fn allocator_construct_284(_a0: LvalueRef<CxxAllocator<mint>>, mut object: *mut mint) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<mint>;
    {
        let __p: *mut mint = (object as *mut ::libc::c_void).cast();
        mint::constructor_1(__p, 0_i64);
        __p
    };
}
pub unsafe fn allocator_construct_285(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
    {
        let __p: *mut i32 = (object as *mut ::libc::c_void).cast();
        (__p).write(0_i32);
        __p
    };
}
pub unsafe fn allocator_construct_286(
    _a0: LvalueRef<CxxAllocator<f64>>,
    mut object: *mut f64,
    args: RvalueRef<f64>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<f64>;
    let args = args.as_ptr() as *mut f64;
    {
        let __p: *mut f64 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_287(
    _a0: LvalueRef<CxxAllocator<libc::c_char>>,
    mut object: *mut libc::c_char,
    args: RvalueRef<libc::c_char>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<libc::c_char>;
    let args = args.as_ptr() as *mut libc::c_char;
    {
        let __p: *mut libc::c_char = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_288(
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
pub unsafe fn allocator_construct_289(
    _a0: LvalueRef<CxxAllocator<u32>>,
    mut object: *mut u32,
    args: RvalueRef<u32>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<u32>;
    let args = args.as_ptr() as *mut u32;
    {
        let __p: *mut u32 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_290(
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
pub unsafe fn allocator_construct_291(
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
pub unsafe fn allocator_construct_292(
    _a0: LvalueRef<
        CxxAllocator<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
    mut object: *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
    args: RvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
) {
    let _a0 = _a0.as_ptr()
        as *mut CxxAllocator<
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        >;
    let args = args.as_ptr()
        as *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__;
    {
        let __p: *mut std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ =
            (object as *mut ::libc::c_void).cast();
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_4(
            __p,
            RvalueRef::bind(args),
        );
        __p
    };
}
pub unsafe fn allocator_construct_293(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_regex_state>>,
    mut object: *mut std___cpp2rust_regex_state,
    args: RvalueRef<std___cpp2rust_regex_state>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<std___cpp2rust_regex_state>;
    let args = args.as_ptr() as *mut std___cpp2rust_regex_state;
    {
        let __p: *mut std___cpp2rust_regex_state = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_294(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_char__>>,
    mut object: *mut std___cpp2rust_regex_matcher_std_regex_traits_char__,
    args: RvalueRef<std___cpp2rust_regex_matcher_std_regex_traits_char__>,
) {
    let _a0 =
        _a0.as_ptr() as *mut CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_char__>;
    let args = args.as_ptr() as *mut std___cpp2rust_regex_matcher_std_regex_traits_char__;
    {
        let __p: *mut std___cpp2rust_regex_matcher_std_regex_traits_char__ =
            (object as *mut ::libc::c_void).cast();
        std___cpp2rust_regex_matcher_std_regex_traits_char__::constructor_4(
            __p,
            RvalueRef::bind(args),
        );
        __p
    };
}
pub unsafe fn allocator_construct_295(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__>>,
    mut object: *mut std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__,
    args: RvalueRef<std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__>,
) {
    let _a0 =
        _a0.as_ptr() as *mut CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__>;
    let args = args.as_ptr() as *mut std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__;
    {
        let __p: *mut std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__ =
            (object as *mut ::libc::c_void).cast();
        std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__::constructor_4(
            __p,
            RvalueRef::bind(args),
        );
        __p
    };
}
pub unsafe fn allocator_construct_296(
    _a0: LvalueRef<CxxAllocator<i64>>,
    mut object: *mut i64,
    args: RvalueRef<i64>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i64>;
    let args = args.as_ptr() as *mut i64;
    {
        let __p: *mut i64 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_297(
    _a0: LvalueRef<CxxAllocator<std_sub_match_const_char_ptr_>>,
    mut object: *mut std_sub_match_const_char_ptr_,
    args: RvalueRef<std_sub_match_const_char_ptr_>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<std_sub_match_const_char_ptr_>;
    let args = args.as_ptr() as *mut std_sub_match_const_char_ptr_;
    {
        let __p: *mut std_sub_match_const_char_ptr_ = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_298(
    _a0: LvalueRef<CxxAllocator<std_sub_match_const_wchar_t_ptr_>>,
    mut object: *mut std_sub_match_const_wchar_t_ptr_,
    args: RvalueRef<std_sub_match_const_wchar_t_ptr_>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<std_sub_match_const_wchar_t_ptr_>;
    let args = args.as_ptr() as *mut std_sub_match_const_wchar_t_ptr_;
    {
        let __p: *mut std_sub_match_const_wchar_t_ptr_ = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_299(
    _a0: LvalueRef<
        CxxAllocator<
            std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
        >,
    >,
    mut object : *mut std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
    args: RvalueRef<
        std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
    >,
) {
    let _a0 = _a0.as_ptr()
        as *mut CxxAllocator<
            std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
        >;
    let args = args.as_ptr()
        as *mut std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___;
    {
        let __p: *mut std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___  = (  object as *mut ::libc::c_void   ).cast();
        (__p).write((*args).clone());
        __p
    };
}
pub unsafe fn allocator_construct_300(
    _a0: LvalueRef<CxxAllocator<std_filesystem_path>>,
    mut object: *mut std_filesystem_path,
    args: RvalueRef<std_filesystem_path>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<std_filesystem_path>;
    let args = args.as_ptr() as *mut std_filesystem_path;
    {
        let __p: *mut std_filesystem_path = (object as *mut ::libc::c_void).cast();
        std_filesystem_path::constructor_3(__p, RvalueRef::bind(args));
        __p
    };
}
pub unsafe fn allocator_construct_301(
    _a0: LvalueRef<CxxAllocator<std_shared_ptr_std_filesystem___cpp2rust_directory_>>,
    mut object: *mut std_shared_ptr_std_filesystem___cpp2rust_directory_,
    args: RvalueRef<std_shared_ptr_std_filesystem___cpp2rust_directory_>,
) {
    let _a0 =
        _a0.as_ptr() as *mut CxxAllocator<std_shared_ptr_std_filesystem___cpp2rust_directory_>;
    let args = args.as_ptr() as *mut std_shared_ptr_std_filesystem___cpp2rust_directory_;
    {
        let __p: *mut std_shared_ptr_std_filesystem___cpp2rust_directory_ =
            (object as *mut ::libc::c_void).cast();
        std_shared_ptr_std_filesystem___cpp2rust_directory_::constructor_11(
            __p,
            RvalueRef::bind(args),
        );
        __p
    };
}
pub unsafe fn allocator_construct_302(
    _a0: LvalueRef<CxxAllocator<(i32, Vec<libc::c_char>)>>,
    mut object: *mut (i32, Vec<libc::c_char>),
    args: RvalueRef<(i32, Vec<libc::c_char>)>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<(i32, Vec<libc::c_char>)>;
    let args = args.as_ptr() as *mut (i32, Vec<libc::c_char>);
    {
        let __p: *mut (i32, Vec<libc::c_char>) = (object as *mut ::libc::c_void).cast();
        Constructor::construct(__p, ((args).bind_rvalue(),));
        __p
    };
}
pub unsafe fn allocator_construct_303(
    _a0: LvalueRef<
        CxxAllocator<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture>,
    >,
    mut object: *mut std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture,
) {
    let _a0 = _a0.as_ptr()
        as *mut CxxAllocator<
            std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture,
        >;
    {
        let __p: *mut std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture  = (  object as *mut ::libc::c_void   ).cast();
        (__p).write(<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture >::default() ) ;
        __p
    };
}
pub unsafe fn allocator_construct_304(_a0: LvalueRef<CxxAllocator<i64>>, mut object: *mut i64) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i64>;
    {
        let __p: *mut i64 = (object as *mut ::libc::c_void).cast();
        (__p).write(0_i64);
        __p
    };
}
pub unsafe fn allocator_construct_305(
    _a0: LvalueRef<
        CxxAllocator<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture>,
    >,
    mut object: *mut std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture,
    args: LvalueRef<
        Const<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture>,
    >,
) {
    let _a0 = _a0.as_ptr()
        as *mut CxxAllocator<
            std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture,
        >;
    let args = args.as_ptr()
        as *const std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture;
    {
        let __p: *mut std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture  = (  object as *mut ::libc::c_void   ).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_306(
    _a0: LvalueRef<
        CxxAllocator<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame>,
    >,
    mut object: *mut std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame,
    args: LvalueRef<
        Const<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame>,
    >,
) {
    let _a0 = _a0.as_ptr()
        as *mut CxxAllocator<
            std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame,
        >;
    let args = args.as_ptr()
        as *const std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame;
    {
        let __p: *mut std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame =
            (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_307(
    _a0: LvalueRef<
        CxxAllocator<
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
        >,
    >,
    mut object : *mut std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
) {
    let _a0 = _a0.as_ptr()
        as *mut CxxAllocator<
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
        >;
    {
        let __p: *mut std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture  = (  object as *mut ::libc::c_void   ).cast();
        (__p).write(<std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture >::default() ) ;
        __p
    };
}
pub unsafe fn allocator_construct_308(
    _a0: LvalueRef<
        CxxAllocator<
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
        >,
    >,
    mut object : *mut std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
    args: LvalueRef<
        Const<std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture>,
    >,
) {
    let _a0 = _a0.as_ptr()
        as *mut CxxAllocator<
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
        >;
    let args =  args.as_ptr() as *const std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture  ;
    {
        let __p: *mut std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture  = (  object as *mut ::libc::c_void   ).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_309(
    _a0: LvalueRef<
        CxxAllocator<
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame,
        >,
    >,
    mut object : *mut std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame,
    args: LvalueRef<
        Const<std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame>,
    >,
) {
    let _a0 = _a0.as_ptr()
        as *mut CxxAllocator<
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame,
        >;
    let args = args.as_ptr()
        as *const std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame;
    {
        let __p: *mut std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame  = (  object as *mut ::libc::c_void   ).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_310(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture> >,
    mut object : *mut std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture,
) {
    let _a0 =  _a0.as_ptr() as *mut CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture>  ;
    {
        let __p: *mut std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture  = (  object as *mut ::libc::c_void   ).cast();
        (__p).write(<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture >::default() ) ;
        __p
    };
}
pub unsafe fn allocator_construct_311(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture> >,
    mut object : *mut std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture,
    args: LvalueRef<Const<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture >>,
) {
    let _a0 =  _a0.as_ptr() as *mut CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture>  ;
    let args =  args.as_ptr() as *const std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture  ;
    {
        let __p: *mut std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture  = (  object as *mut ::libc::c_void   ).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_312(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame> >,
    mut object : *mut std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame,
    args: LvalueRef<Const<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame >>,
) {
    let _a0 =  _a0.as_ptr() as *mut CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame>  ;
    let args =  args.as_ptr() as *const std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame  ;
    {
        let __p: *mut std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame  = (  object as *mut ::libc::c_void   ).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_313(
    _a0: LvalueRef<
        CxxAllocator<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture>,
    >,
    mut object: *mut std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture,
    args: RvalueRef<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture>,
) {
    let _a0 = _a0.as_ptr()
        as *mut CxxAllocator<
            std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture,
        >;
    let args = args.as_ptr()
        as *mut std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture;
    {
        let __p: *mut std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture  = (  object as *mut ::libc::c_void   ).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_314(
    _a0: LvalueRef<
        CxxAllocator<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame>,
    >,
    mut object: *mut std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame,
    args: RvalueRef<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame>,
) {
    let _a0 = _a0.as_ptr()
        as *mut CxxAllocator<
            std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame,
        >;
    let args = args.as_ptr()
        as *mut std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame;
    {
        let __p: *mut std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame =
            (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_315(
    _a0: LvalueRef<
        CxxAllocator<
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
        >,
    >,
    mut object : *mut std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
    args: RvalueRef<
        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
    >,
) {
    let _a0 = _a0.as_ptr()
        as *mut CxxAllocator<
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
        >;
    let args = args.as_ptr()
        as *mut std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture;
    {
        let __p: *mut std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture  = (  object as *mut ::libc::c_void   ).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_316(
    _a0: LvalueRef<
        CxxAllocator<
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame,
        >,
    >,
    mut object : *mut std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame,
    args: RvalueRef<
        std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame,
    >,
) {
    let _a0 = _a0.as_ptr()
        as *mut CxxAllocator<
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame,
        >;
    let args = args.as_ptr()
        as *mut std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame;
    {
        let __p: *mut std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame  = (  object as *mut ::libc::c_void   ).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_317(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture> >,
    mut object : *mut std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture,
    args: RvalueRef<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture >,
) {
    let _a0 =  _a0.as_ptr() as *mut CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture>  ;
    let args =  args.as_ptr() as *mut std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture  ;
    {
        let __p: *mut std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture  = (  object as *mut ::libc::c_void   ).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_318(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame> >,
    mut object : *mut std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame,
    args: RvalueRef<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame >,
) {
    let _a0 =  _a0.as_ptr() as *mut CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame>  ;
    let args =  args.as_ptr() as *mut std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame  ;
    {
        let __p: *mut std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame  = (  object as *mut ::libc::c_void   ).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_destroy_319(_a0: LvalueRef<CxxAllocator<f64>>, mut object: *mut f64) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<f64>;
}
pub unsafe fn allocator_destroy_320(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
}
pub unsafe fn allocator_destroy_321(_a0: LvalueRef<CxxAllocator<mint>>, mut object: *mut mint) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<mint>;
}
pub unsafe fn allocator_destroy_322(
    _a0: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut object: *mut Vec<libc::c_char>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    Destructible::destroy(ReferenceBinding::bind_lvalue(object));
}
pub unsafe fn allocator_destroy_323(
    _a0: LvalueRef<CxxAllocator<std_filesystem_path>>,
    mut object: *mut std_filesystem_path,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<std_filesystem_path>;
    Destructible::destroy(ReferenceBinding::bind_lvalue(object));
}
pub unsafe fn allocator_destroy_324(
    _a0: LvalueRef<CxxAllocator<std_shared_ptr_std_filesystem___cpp2rust_directory_>>,
    mut object: *mut std_shared_ptr_std_filesystem___cpp2rust_directory_,
) {
    let _a0 =
        _a0.as_ptr() as *mut CxxAllocator<std_shared_ptr_std_filesystem___cpp2rust_directory_>;
    <std_shared_ptr_std_filesystem___cpp2rust_directory_ as Destructible>::destroy(
        LvalueRef::bind(&raw mut (*object)),
    );
}
pub unsafe fn allocator_destroy_325(
    _a0: LvalueRef<CxxAllocator<(i32, Vec<libc::c_char>)>>,
    mut object: *mut (i32, Vec<libc::c_char>),
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<(i32, Vec<libc::c_char>)>;
    Destructible::destroy(ReferenceBinding::bind_lvalue(object));
}
pub unsafe fn allocator_destroy_326(
    _a0: LvalueRef<CxxAllocator<(i32, i32)>>,
    mut object: *mut (i32, i32),
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<(i32, i32)>;
}
pub unsafe fn allocator_destroy_327(_a0: LvalueRef<CxxAllocator<u32>>, mut object: *mut u32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<u32>;
}
pub unsafe fn allocator_destroy_328(_a0: LvalueRef<CxxAllocator<bool>>, mut object: *mut bool) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<bool>;
}
pub unsafe fn allocator_destroy_329(
    _a0: LvalueRef<CxxAllocator<libc::c_char>>,
    mut object: *mut libc::c_char,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<libc::c_char>;
}
pub unsafe fn allocator_destroy_330(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
}
pub unsafe fn allocator_destroy_331(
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
pub unsafe fn allocator_destroy_332(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_regex_state>>,
    mut object: *mut std___cpp2rust_regex_state,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<std___cpp2rust_regex_state>;
}
pub unsafe fn allocator_destroy_333(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_char__>>,
    mut object: *mut std___cpp2rust_regex_matcher_std_regex_traits_char__,
) {
    let _a0 =
        _a0.as_ptr() as *mut CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_char__>;
    Destructible::destroy(ReferenceBinding::bind_lvalue(object));
}
pub unsafe fn allocator_destroy_334(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__>>,
    mut object: *mut std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__,
) {
    let _a0 =
        _a0.as_ptr() as *mut CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__>;
    Destructible::destroy(ReferenceBinding::bind_lvalue(object));
}
pub unsafe fn allocator_destroy_335(_a0: LvalueRef<CxxAllocator<u64>>, mut object: *mut u64) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<u64>;
}
pub unsafe fn allocator_destroy_336(_a0: LvalueRef<CxxAllocator<i64>>, mut object: *mut i64) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i64>;
}
pub unsafe fn allocator_destroy_337(
    _a0: LvalueRef<CxxAllocator<std_sub_match_const_char_ptr_>>,
    mut object: *mut std_sub_match_const_char_ptr_,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<std_sub_match_const_char_ptr_>;
}
pub unsafe fn allocator_destroy_338(
    _a0: LvalueRef<CxxAllocator<std_sub_match_const_wchar_t_ptr_>>,
    mut object: *mut std_sub_match_const_wchar_t_ptr_,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<std_sub_match_const_wchar_t_ptr_>;
}
pub unsafe fn allocator_destroy_339(
    _a0: LvalueRef<
        CxxAllocator<
            std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
        >,
    >,
    mut object : *mut std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
) {
    let _a0 = _a0.as_ptr()
        as *mut CxxAllocator<
            std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
        >;
}
pub unsafe fn allocator_destroy_340(
    _a0: LvalueRef<
        CxxAllocator<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture>,
    >,
    mut object: *mut std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture,
) {
    let _a0 = _a0.as_ptr()
        as *mut CxxAllocator<
            std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture,
        >;
}
pub unsafe fn allocator_destroy_341(
    _a0: LvalueRef<
        CxxAllocator<
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
        >,
    >,
    mut object : *mut std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
) {
    let _a0 = _a0.as_ptr()
        as *mut CxxAllocator<
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
        >;
}
pub unsafe fn allocator_destroy_342(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture> >,
    mut object : *mut std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture,
) {
    let _a0 =  _a0.as_ptr() as *mut CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture>  ;
}
pub unsafe fn allocator_destroy_343(
    _a0: LvalueRef<
        CxxAllocator<std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame>,
    >,
    mut object: *mut std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame,
) {
    let _a0 = _a0.as_ptr()
        as *mut CxxAllocator<
            std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame,
        >;
}
pub unsafe fn allocator_destroy_344(
    _a0: LvalueRef<
        CxxAllocator<
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame,
        >,
    >,
    mut object : *mut std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame,
) {
    let _a0 = _a0.as_ptr()
        as *mut CxxAllocator<
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame,
        >;
}
pub unsafe fn allocator_destroy_345(
    _a0: LvalueRef<CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame> >,
    mut object : *mut std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame,
) {
    let _a0 =  _a0.as_ptr() as *mut CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame>  ;
}
pub unsafe fn array_begin_191(self_: LvalueRef<[[i32; 3]; 2]>) -> *mut [i32; 3] {
    let self_ = self_.as_ptr() as *mut [[i32; 3]; 2];
    return (*self_).as_mut_ptr();
}
pub unsafe fn array_end_192(self_: LvalueRef<[[i32; 3]; 2]>) -> *mut [i32; 3] {
    let self_ = self_.as_ptr() as *mut [[i32; 3]; 2];
    return (*self_).as_mut_ptr().offset((2_u64) as isize);
}
pub unsafe fn allocator_operator_EqualEqual_346(
    _a0: LvalueRef<Const<CxxAllocator<libc::c_char>>>,
    _a1: LvalueRef<Const<CxxAllocator<libc::c_char>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<libc::c_char>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<libc::c_char>;
    return true;
}
pub unsafe fn allocator_operator_EqualEqual_347(
    _a0: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    _a1: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    return true;
}
pub unsafe fn allocator_operator_EqualEqual_348(
    _a0: LvalueRef<Const<CxxAllocator<u32>>>,
    _a1: LvalueRef<Const<CxxAllocator<u32>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<u32>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<u32>;
    return true;
}
pub unsafe fn allocator_operator_EqualEqual_349(
    _a0: LvalueRef<Const<CxxAllocator<bool>>>,
    _a1: LvalueRef<Const<CxxAllocator<bool>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<bool>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<bool>;
    return true;
}
pub unsafe fn allocator_operator_EqualEqual_350(
    _a0: LvalueRef<Const<CxxAllocator<i32>>>,
    _a1: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<i32>;
    return true;
}
pub unsafe fn allocator_operator_EqualEqual_351(
    _a0: LvalueRef<
        Const<
            CxxAllocator<
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
            >,
        >,
    >,
    _a1: LvalueRef<
        Const<
            CxxAllocator<
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
            >,
        >,
    >,
) -> bool {
    let _a0 = _a0.as_ptr()
        as *const CxxAllocator<
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        >;
    let _a1 = _a1.as_ptr()
        as *const CxxAllocator<
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        >;
    return true;
}
pub unsafe fn allocator_operator_EqualEqual_352(
    _a0: LvalueRef<Const<CxxAllocator<std___cpp2rust_regex_state>>>,
    _a1: LvalueRef<Const<CxxAllocator<std___cpp2rust_regex_state>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<std___cpp2rust_regex_state>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<std___cpp2rust_regex_state>;
    return true;
}
pub unsafe fn allocator_operator_EqualEqual_353(
    _a0: LvalueRef<Const<CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_char__>>>,
    _a1: LvalueRef<Const<CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_char__>>>,
) -> bool {
    let _a0 =
        _a0.as_ptr() as *const CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_char__>;
    let _a1 =
        _a1.as_ptr() as *const CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_char__>;
    return true;
}
pub unsafe fn allocator_operator_EqualEqual_354(
    _a0: LvalueRef<Const<CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__>>>,
    _a1: LvalueRef<Const<CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__>>>,
) -> bool {
    let _a0 = _a0.as_ptr()
        as *const CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__>;
    let _a1 = _a1.as_ptr()
        as *const CxxAllocator<std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__>;
    return true;
}
pub unsafe fn allocator_operator_EqualEqual_355(
    _a0: LvalueRef<Const<CxxAllocator<std_sub_match_const_char_ptr_>>>,
    _a1: LvalueRef<Const<CxxAllocator<std_sub_match_const_char_ptr_>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<std_sub_match_const_char_ptr_>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<std_sub_match_const_char_ptr_>;
    return true;
}
pub unsafe fn allocator_operator_EqualEqual_356(
    _a0: LvalueRef<Const<CxxAllocator<std_sub_match_const_wchar_t_ptr_>>>,
    _a1: LvalueRef<Const<CxxAllocator<std_sub_match_const_wchar_t_ptr_>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<std_sub_match_const_wchar_t_ptr_>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<std_sub_match_const_wchar_t_ptr_>;
    return true;
}
pub unsafe fn allocator_operator_EqualEqual_357(
    _a0: LvalueRef<
        Const<
            CxxAllocator<
                std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
            >,
        >,
    >,
    _a1: LvalueRef<
        Const<
            CxxAllocator<
                std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
            >,
        >,
    >,
) -> bool {
    let _a0 = _a0.as_ptr()
        as *const CxxAllocator<
            std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
        >;
    let _a1 = _a1.as_ptr()
        as *const CxxAllocator<
            std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___,
        >;
    return true;
}
pub unsafe fn allocator_operator_EqualEqual_358(
    _a0: LvalueRef<Const<CxxAllocator<i32>>>,
    _a1: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<i32>;
    return true;
}
pub unsafe fn allocator_operator_EqualEqual_359(
    _a0: LvalueRef<Const<CxxAllocator<std_shared_ptr_std_filesystem___cpp2rust_directory_>>>,
    _a1: LvalueRef<Const<CxxAllocator<std_shared_ptr_std_filesystem___cpp2rust_directory_>>>,
) -> bool {
    let _a0 =
        _a0.as_ptr() as *const CxxAllocator<std_shared_ptr_std_filesystem___cpp2rust_directory_>;
    let _a1 =
        _a1.as_ptr() as *const CxxAllocator<std_shared_ptr_std_filesystem___cpp2rust_directory_>;
    return true;
}
pub unsafe fn allocator_operator_EqualEqual_360(
    _a0: LvalueRef<
        Const<
            CxxAllocator<
                std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture,
            >,
        >,
    >,
    _a1: LvalueRef<
        Const<
            CxxAllocator<
                std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture,
            >,
        >,
    >,
) -> bool {
    let _a0 = _a0.as_ptr()
        as *const CxxAllocator<
            std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture,
        >;
    let _a1 = _a1.as_ptr()
        as *const CxxAllocator<
            std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture,
        >;
    return true;
}
pub unsafe fn allocator_operator_EqualEqual_361(
    _a0: LvalueRef<Const<CxxAllocator<i64>>>,
    _a1: LvalueRef<Const<CxxAllocator<i64>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i64>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<i64>;
    return true;
}
pub unsafe fn allocator_operator_EqualEqual_362(
    _a0: LvalueRef<
        Const<
            CxxAllocator<
                std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
            >,
        >,
    >,
    _a1: LvalueRef<
        Const<
            CxxAllocator<
                std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
            >,
        >,
    >,
) -> bool {
    let _a0 = _a0.as_ptr()
        as *const CxxAllocator<
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
        >;
    let _a1 = _a1.as_ptr()
        as *const CxxAllocator<
            std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture,
        >;
    return true;
}
pub unsafe fn allocator_operator_EqualEqual_363(
    _a0: LvalueRef<Const<CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture> >>,
    _a1: LvalueRef<Const<CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture> >>,
) -> bool {
    let _a0 =  _a0.as_ptr() as *const CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture>  ;
    let _a1 =  _a1.as_ptr() as *const CxxAllocator<std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture>  ;
    return true;
}
pub unsafe fn basic_string_construct_99(
    __return: *mut Vec<libc::c_char>,
    first: ParameterObject<RandomAccessIterator<libc::c_char>>,
    last: ParameterObject<RandomAccessIterator<libc::c_char>>,
    _a2: LvalueRef<Const<CxxAllocator<libc::c_char>>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
    let last = last.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
    let _a2 = _a2.as_ptr() as *const CxxAllocator<libc::c_char>;
    let mut string: Vec<libc::c_char> = vec![0];
    let _dtor_string = DestroyGuard::new(&raw mut string);
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            {
                let mut __tmp_221 = {
                    *((Indirection::indirection((first).bind_lvalue_const())).as_ptr()
                        as *const libc::c_char)
                };
                (string).pop();
                (string).push(__tmp_221);
                (string).push(0)
            };
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    __return.write(std::mem::replace(&mut string, vec![0]));
    return;
}
pub unsafe fn basic_string_swap_148(
    self_: LvalueRef<Vec<libc::c_char>>,
    other: LvalueRef<Vec<libc::c_char>>,
) {
    let self_ = self_.as_ptr() as *mut Vec<libc::c_char>;
    let other = other.as_ptr() as *mut Vec<libc::c_char>;
    swap((self_).bind_lvalue(), (other).bind_lvalue());
}
pub unsafe fn basic_string_construct_146(
    __return: *mut Vec<libc::c_char>,
    view: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
    _a1: LvalueRef<Const<CxxAllocator<libc::c_char>>>,
) {
    let view = view.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<libc::c_char>;
    __return.write(
        std::slice::from_raw_parts(
            std_basic_string_view_char__std_char_traits_char__::data(LvalueRef::bind(
                &raw const (*view),
            )),
            std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                &raw const (*view),
            )),
        )
        .to_vec()
        .iter()
        .copied()
        .chain(std::iter::once(0))
        .collect::<Vec<_>>(),
    );
    return;
}
pub unsafe fn basic_string_operator_PlusEqual_147(
    self_: LvalueRef<Vec<libc::c_char>>,
    view: LvalueRef<Const<std_basic_string_view_char__std_char_traits_char__>>,
) -> LvalueRef<Vec<libc::c_char>> {
    let self_ = self_.as_ptr() as *mut Vec<libc::c_char>;
    let view = view.as_ptr() as *const std_basic_string_view_char__std_char_traits_char__;
    return LvalueRef::bind({
        let mut __tmp_222 = {
            std_basic_string_view_char__std_char_traits_char__::data(LvalueRef::bind(
                &raw const (*view),
            ))
        };
        let mut __tmp_223 = {
            std_basic_string_view_char__std_char_traits_char__::size(LvalueRef::bind(
                &raw const (*view),
            ))
        };
        {
            (*self_).splice((*self_).len().saturating_sub(1)..(*self_).len(), {
                let mut v = ::std::slice::from_raw_parts(__tmp_222, __tmp_223).to_vec();
                v.push(0);
                v
            });
            &raw mut (*self_)
        }
    });
}
pub unsafe fn char_traits_eq_9(a: LvalueRef<Const<u16>>, b: LvalueRef<Const<u16>>) -> bool {
    let a = a.as_ptr() as *const u16;
    let b = b.as_ptr() as *const u16;
    return ((*a) as i32) == ((*b) as i32);
}
pub unsafe fn char_traits_eq_11(a: LvalueRef<Const<u32>>, b: LvalueRef<Const<u32>>) -> bool {
    let a = a.as_ptr() as *const u32;
    let b = b.as_ptr() as *const u32;
    return (*a) == (*b);
}
pub unsafe fn char_traits_eq_16(a: LvalueRef<Const<i32>>, b: LvalueRef<Const<i32>>) -> bool {
    let a = a.as_ptr() as *const i32;
    let b = b.as_ptr() as *const i32;
    return (*a) == (*b);
}
pub unsafe fn char_traits_lt_17(a: LvalueRef<Const<i32>>, b: LvalueRef<Const<i32>>) -> bool {
    let a = a.as_ptr() as *const i32;
    let b = b.as_ptr() as *const i32;
    {
        return (*a) < (*b);
    }
    panic!("ub: non-void function does not return a value")
}
pub struct OrphanRuleMarker;
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<(i32, i32)>,
        (RvalueRef<i32>, RvalueRef<i32>),
        OrphanRuleMarker,
    > for (i32, i32)
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<(i32, i32)>>,
        p: *mut (i32, i32),
        __args: (RvalueRef<i32>, RvalueRef<i32>),
    ) {
        let (args_2, args_3) = __args;
        let a = a.as_ptr() as *mut CxxAllocator<(i32, i32)>;
        let args_2 = args_2.as_ptr() as *mut i32;
        let args_3 = args_3.as_ptr() as *mut i32;
        &({
            let __p: *mut (i32, i32) = (p as *mut ::libc::c_void).cast();
            (__p).write((*args_2, *args_3));
            __p
        });
    }
}
impl Swappable for std_regex_iterator_const_char_ptr__char__std_regex_traits_char__ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std_regex_iterator_const_char_ptr__char__std_regex_traits_char__
{
    type IndirectionResult = LvalueRef<
        Const<std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___>,
    >;
    unsafe fn indirection(
        a: LvalueRef<Const<Self>>,
    ) -> LvalueRef<
        Const<std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___>,
    > {
        let a = a.as_ptr() as *const Self;
        LvalueRef ::bind ( & ( * ((Self :: operator_deref ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *const std_match_results_const_char_ptr__std_allocator_std_sub_match_const_char_ptr___ ) ) )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std_regex_iterator_const_char_ptr__char__std_regex_traits_char__
{
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_ptr() as *mut Self;
        LvalueRef::bind(
            &mut (*((Self::operator_inc_8(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std_regex_iterator_const_char_ptr__char__std_regex_traits_char__
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        Self::operator_post_inc_9(LvalueRef::bind(&raw mut (*a)), __return, 0);
    }
}
impl Swappable for std_regex_iterator_const_wchar_t_ptr__wchar_t__std_regex_traits_wchar_t__ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std_regex_iterator_const_wchar_t_ptr__wchar_t__std_regex_traits_wchar_t__
{
    type IndirectionResult = LvalueRef<
        Const<
            std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___,
        >,
    >;
    unsafe fn indirection(
        a: LvalueRef<Const<Self>>,
    ) -> LvalueRef<
        Const<
            std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___,
        >,
    > {
        let a = a.as_ptr() as *const Self;
        LvalueRef ::bind ( & ( * ((Self :: operator_deref ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *const std_match_results_const_wchar_t_ptr__std_allocator_std_sub_match_const_wchar_t_ptr___ ) ) )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std_regex_iterator_const_wchar_t_ptr__wchar_t__std_regex_traits_wchar_t__
{
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_ptr() as *mut Self;
        LvalueRef::bind(
            &mut (*((Self::operator_inc_8(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std_regex_iterator_const_wchar_t_ptr__wchar_t__std_regex_traits_wchar_t__
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        Self::operator_post_inc_9(LvalueRef::bind(&raw mut (*a)), __return, 0);
    }
}
impl Swappable for std_regex_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____char__std_regex_traits_char__ { unsafe fn swap ( t: LvalueRef<Self >, u: LvalueRef<Self >, ) { let t =  t.as_ptr() as *mut Self  ; let u =  u.as_ptr() as *mut Self  ; swap((t ).bind_lvalue(), (u ).bind_lvalue()) ;
} }
impl Indirection<LvalueRef<Const<Self >>> for std_regex_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____char__std_regex_traits_char__ { type IndirectionResult = LvalueRef<Const<std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____ >>; unsafe fn indirection ( a: LvalueRef<Const<Self >>, ) -> LvalueRef<Const<std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____ >> { let a =  a.as_ptr() as *const Self  ; LvalueRef ::bind ( & ( * ((Self :: operator_deref ( LvalueRef::bind(&raw const ( * a ) ) , ) ).as_ptr() as *const std_match_results___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_allocator_std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char_____ ) ) ) } }
impl PrefixIncrement<LvalueRef<Self >> for std_regex_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____char__std_regex_traits_char__ { type PrefixIncrementResult = LvalueRef<Self >; unsafe fn prefix_increment ( a: LvalueRef<Self >, ) -> LvalueRef<Self > { let a =  a.as_ptr() as *mut Self  ; LvalueRef ::bind ( & mut ( * ((Self :: operator_inc_8 ( LvalueRef::bind(&raw mut ( * a ) ) , ) ).as_ptr() as *mut Self ) ) ) } }
impl PostfixIncrement<LvalueRef<Self >> for std_regex_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____char__std_regex_traits_char__ { type PostfixIncrementResult = Self ; unsafe fn postfix_increment ( __return: *mut Self , a: LvalueRef<Self >, ) { let a =  a.as_ptr() as *mut Self  ; Self :: operator_post_inc_9 ( LvalueRef::bind(&raw mut ( * a ) ) , __return , 0 , ) ;
} }
impl Constructor<(RvalueRef<Self>,)> for mint {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_3(
            __return,
            LvalueRef::bind(args),
        );
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std___cpp2rust_regex_state {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_regex_matcher_std_regex_traits_char__
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write((*args).clone());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__::constructor_3(
            __return,
            LvalueRef::bind(args),
        );
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std_sub_match_const_char_ptr_ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std_sub_match_const_wchar_t_ptr_ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write((*args).clone());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std_regex_iterator_const_char_ptr__char__std_regex_traits_char__
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write((*args).clone());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std_regex_iterator_const_wchar_t_ptr__wchar_t__std_regex_traits_wchar_t__
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write((*args).clone());
    }
}
impl Constructor<(LvalueRef<Const<Self >>,)> for std_regex_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____char__std_regex_traits_char__ { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args =  args.as_ptr() as *const Self  ; __return .write ( ( * args ) .clone() ) ;
} }
impl Constructor<(LvalueRef<Const<Self>>,)> for std_filesystem_path {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write((*args).clone());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std_shared_ptr_std_filesystem___cpp2rust_directory_
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        std_shared_ptr_std_filesystem___cpp2rust_directory_::constructor_9(
            __return,
            LvalueRef::bind(args),
        );
    }
}
impl Constructor<()> for mint {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        mint::constructor_1(__return, 0_i64);
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_4(
            __return,
            RvalueRef::bind(args),
        );
    }
}
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_regex_state {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_regex_matcher_std_regex_traits_char__ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        std___cpp2rust_regex_matcher_std_regex_traits_char__::constructor_4(
            __return,
            RvalueRef::bind(args),
        );
    }
}
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        std___cpp2rust_regex_matcher_std_regex_traits_wchar_t__::constructor_4(
            __return,
            RvalueRef::bind(args),
        );
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_sub_match_const_char_ptr_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_sub_match_const_wchar_t_ptr_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std_sub_match___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write((*args).clone());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std_regex_iterator_const_char_ptr__char__std_regex_traits_char__
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        std_regex_iterator_const_char_ptr__char__std_regex_traits_char__::constructor_6(
            __return,
            RvalueRef::bind(args),
        );
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std_regex_iterator_const_wchar_t_ptr__wchar_t__std_regex_traits_wchar_t__
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        std_regex_iterator_const_wchar_t_ptr__wchar_t__std_regex_traits_wchar_t__::constructor_6(
            __return,
            RvalueRef::bind(args),
        );
    }
}
impl Constructor<(RvalueRef<Self >,)> for std_regex_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____char__std_regex_traits_char__ { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args =  args.as_ptr() as *mut Self  ; std_regex_iterator___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____char__std_regex_traits_char__::constructor_6(__return, RvalueRef::bind(args )) ;
} }
impl Constructor<(RvalueRef<Self>,)> for std_filesystem_path {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        std_filesystem_path::constructor_3(__return, RvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_shared_ptr_std_filesystem___cpp2rust_directory_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        std_shared_ptr_std_filesystem___cpp2rust_directory_::constructor_11(
            __return,
            RvalueRef::bind(args),
        );
    }
}
impl Constructor<()>
    for std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture
{
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<()>
    for std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture
{
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<()> for std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture { unsafe fn construct ( __return: *mut Self , __args: () ) { let () = __args; __return .write ( <Self >::default() ) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args =  args.as_ptr() as *const Self  ; __return .write (   * args   ) ;
} }
impl Constructor<(LvalueRef<Const<Self >>,)> for std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame { unsafe fn construct ( __return: *mut Self , __args: (LvalueRef<Const<Self >>,) ) { let (args,) = __args; let args =  args.as_ptr() as *const Self  ; __return .write (   * args   ) ;
} }
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___capture
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_regex_executor_const_char_ptr__std_regex_traits_char___frame
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___capture
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std___cpp2rust_regex_executor_const_wchar_t_ptr__std_regex_traits_wchar_t___frame
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___capture { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args =  args.as_ptr() as *mut Self  ; __return .write (   * args   ) ;
} }
impl Constructor<(RvalueRef<Self >,)> for std___cpp2rust_regex_executor___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char____std_regex_traits_char___frame { unsafe fn construct ( __return: *mut Self , __args: (RvalueRef<Self >,) ) { let (args,) = __args; let args =  args.as_ptr() as *mut Self  ; __return .write (   * args   ) ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_is_array_std_filesystem_filesystem_error___state_ {
    __empty: EmptyObject,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_is_array_std_filesystem___cpp2rust_directory_ {
    __empty: EmptyObject,
}
impl CopyAssignable
    for std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__
{
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::copy_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__
{
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::move_assign is never defined"
        )
    }
}
impl CopyAssignable
    for std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__
{
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::copy_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__
{
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::move_assign is never defined"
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
impl MoveAssignable for std_shared_ptr_const_std_filesystem_filesystem_error___state_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_shared_ptr_const_std_filesystem_filesystem_error___state_::move_assign is never defined"
        )
    }
}
impl CopyAssignable for std_shared_ptr_std_filesystem_filesystem_error___state_ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_shared_ptr_std_filesystem_filesystem_error___state_::copy_assign is never defined"
        )
    }
}
impl MoveAssignable for std_shared_ptr_std_filesystem_filesystem_error___state_ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_shared_ptr_std_filesystem_filesystem_error___state_::move_assign is never defined"
        )
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const npos_12);
    std::cell::LazyCell::force(&*&raw const npos_18);
    std::cell::LazyCell::force(&*&raw const npos_20);
    std::cell::LazyCell::force(&*&raw const num_36);
    std::cell::LazyCell::force(&*&raw const den_38);
    std::cell::LazyCell::force(&*&raw const num_40);
    std::cell::LazyCell::force(&*&raw const den_41);
    std::cell::LazyCell::force(&*&raw const is_steady_50);
    std::cell::LazyCell::force(&*&raw const is_steady_51);
    std::cell::LazyCell::force(&*&raw const is_steady_52);
    std::cell::LazyCell::force(&*&raw const icase_67);
    std::cell::LazyCell::force(&*&raw const collate_68);
    std::cell::LazyCell::force(&*&raw const ECMAScript_69);
    std::cell::LazyCell::force(&*&raw const __multiline_70);
    std::cell::LazyCell::force(&*&raw const match_default_72);
    std::cell::LazyCell::force(&*&raw const match_not_bol_73);
    std::cell::LazyCell::force(&*&raw const match_not_eol_74);
    std::cell::LazyCell::force(&*&raw const match_not_bow_75);
    std::cell::LazyCell::force(&*&raw const match_not_eow_76);
    std::cell::LazyCell::force(&*&raw const match_not_null_77);
    std::cell::LazyCell::force(&*&raw const match_continuous_78);
    std::cell::LazyCell::force(&*&raw const match_prev_avail_79);
    std::cell::LazyCell::force(&*&raw const format_default_80);
    std::cell::LazyCell::force(&*&raw const upper_86);
    std::cell::LazyCell::force(&*&raw const lower_87);
    std::cell::LazyCell::force(&*&raw const alpha_88);
    std::cell::LazyCell::force(&*&raw const digit_89);
    std::cell::LazyCell::force(&*&raw const xdigit_90);
    std::cell::LazyCell::force(&*&raw const space_91);
    std::cell::LazyCell::force(&*&raw const print_92);
    std::cell::LazyCell::force(&*&raw const graph_93);
    std::cell::LazyCell::force(&*&raw const cntrl_94);
    std::cell::LazyCell::force(&*&raw const punct_95);
    std::cell::LazyCell::force(&*&raw const alnum_96);
    std::cell::LazyCell::force(&*&raw const blank_97);
    std::cell::LazyCell::force(&*&raw const underscore_98);
    std::cell::LazyCell::force(&*&raw const preferred_separator_138);
    std::cell::LazyCell::force(&*&raw const P_185);
}
