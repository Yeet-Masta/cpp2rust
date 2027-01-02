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
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_const_char_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    base_: Ptr<i8>,
}
impl std_reverse_iterator_const_char_ptr_ {}
impl IteratorTraits for std_reverse_iterator_const_char_ptr_ {
    type DifferenceType = isize;
    type ValueType = i8;
    type Pointer = Ptr<i8>;
    type Reference = LvalueRef<Const<i8>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_const_wchar_t_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    base_: Ptr<i32>,
}
impl std_reverse_iterator_const_wchar_t_ptr_ {}
impl IteratorTraits for std_reverse_iterator_const_wchar_t_ptr_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_wchar_t_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    base_: Ptr<i32>,
}
impl std_reverse_iterator_wchar_t_ptr_ {}
impl IteratorTraits for std_reverse_iterator_wchar_t_ptr_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_char_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    base_: Ptr<i8>,
}
impl std_reverse_iterator_char_ptr_ {}
impl IteratorTraits for std_reverse_iterator_char_ptr_ {
    type DifferenceType = isize;
    type ValueType = i8;
    type Pointer = Ptr<i8>;
    type Reference = LvalueRef<i8>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_short_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    base_: Ptr<i16>,
}
impl std_reverse_iterator_short_ptr_ {}
impl IteratorTraits for std_reverse_iterator_short_ptr_ {
    type DifferenceType = isize;
    type ValueType = i16;
    type Pointer = Ptr<i16>;
    type Reference = LvalueRef<i16>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_const_short_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    base_: Ptr<i16>,
}
impl std_reverse_iterator_const_short_ptr_ {}
impl IteratorTraits for std_reverse_iterator_const_short_ptr_ {
    type DifferenceType = isize;
    type ValueType = i16;
    type Pointer = Ptr<i16>;
    type Reference = LvalueRef<Const<i16>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
thread_local!(
    pub static in_place_index_0: Value<std_in_place_index_t_0_> =
        Rc::new(RefCell::new(<std_in_place_index_t_0_>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_hash_std_basic_string_char__ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ {
}
impl std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ {
    pub fn operator_call_1_class_std_basic_string_char_(
        this: LvalueRef<Const<Self>>,
        chars: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
    ) -> usize {
        let this = this.const_cast();
        let chars = chars.const_cast();
        let self_: Ptr<
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        > = (chars).clone();
        return {
            temporary!(__tmp_0: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            StringHash::hash( &(*temporary!(__tmp_0 = Rc::new(RefCell::new({ let mut __tmp_1 = { ( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind((self_ ).clone()) , ) } ) .reinterpret_cast::<i8>()  };let mut __tmp_2 = {   (   ( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::size ( LvalueRef::bind((self_ ).clone()) , ) } ) as u64   ) . wrapping_mul (   ::std::mem::size_of::<i32>() as u64   ) as usize    }; let mut __v = Vec::with_capacity((__tmp_2 ) + 1); (__tmp_1 ).with_slice( __tmp_2  , |__s| __v.extend_from_slice(__s)); __v.push(0); __v } ))) .upgrade().deref())  )
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_string_view_char__std_char_traits_char__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<i8>,
    #[offset(8)]
    size_: usize,
}
impl std_basic_string_view_char__std_char_traits_char__ {
    pub fn constructor_3(this: Ptr<Self>, mut chars: Ptr<i8>, mut n: usize) {
        field!(this, data_).write((chars).clone());
        field!(this, size_).write(n);
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return field!(this, size_).read();
    }
    pub fn data(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field!(this, data_).cloned();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_string_view_wchar_t__std_char_traits_wchar_t__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<i32>,
    #[offset(8)]
    size_: usize,
}
impl std_basic_string_view_wchar_t__std_char_traits_wchar_t__ {
    pub fn constructor_3(this: Ptr<Self>, mut chars: Ptr<i32>, mut n: usize) {
        field!(this, data_).write((chars).clone());
        field!(this, size_).write(n);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_string_view_char__Tr_ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<i8>,
    #[offset(8)]
    size_: usize,
}
impl std_basic_string_view_char__Tr_ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_string_view_short__std_char_traits_short__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<i16>,
    #[offset(8)]
    size_: usize,
}
impl std_basic_string_view_short__std_char_traits_short__ {}
pub fn operator_shl_5(
    out: LvalueRef<Stream>,
    chars: std_basic_string_view_char__std_char_traits_char__,
) -> LvalueRef<Stream> {
    let out = out.as_pointer();
    let chars: Value<std_basic_string_view_char__std_char_traits_char__> =
        Rc::new(RefCell::new(chars));
    {
        return LvalueRef::bind({
            let mut __tmp_3 = {
                {
                    let mut __tmp_4 = {
                        {
                            std_basic_string_view_char__std_char_traits_char__::data(
                                LvalueRef::bind(chars.as_pointer()),
                            )
                        }
                    };
                    let mut __tmp_5 = {
                        {
                            std_basic_string_view_char__std_char_traits_char__::size(
                                LvalueRef::bind(chars.as_pointer()),
                            )
                        }
                    };
                    let mut __v = Vec::with_capacity((__tmp_5) + 1);
                    (__tmp_4).with_slice(__tmp_5, |__s| __v.extend_from_slice(__s));
                    __v.push(0);
                    __v
                }
            };
            out.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes(&__tmp_3)));
            (out).clone()
        });
    }
    panic!("ub: non-void function does not return a value")
}
impl std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    pub fn constructor_12_1(
        this: Ptr<Self>,
        mut first: Ptr<i8>,
        mut last: Ptr<i8>,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let allocator = allocator.const_cast();
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(
            this.clone(),
            LvalueRef::bind((allocator).clone()),
        );
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_61_const_char_ptr_void ( LvalueRef::bind(this.clone()) , (first ).clone() , (last ).clone() , )
        };
    }
}
thread_local!(
    pub static npos_6: Value<usize> = Rc::new(RefCell::new(-1_i32 as usize));
);
pub fn operator_eq_7(
    a: LvalueRef<
        Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
    mut b: Ptr<i32>,
) -> bool {
    let a = a.const_cast();
    return ({
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::compare_148(
            LvalueRef::bind((a).clone()),
            b,
        )
    }) == 0;
}
pub type anon_8 = usize;
pub const anon_8___local: anon_8 = 3;
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(32)]
pub struct std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<i32>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    capacity_: usize,
    #[offset(24)]
    empty_: i32,
    #[offset(28)]
    #[byte_size(1)]
    allocator_: CxxAllocator<i32>,
}
impl std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, data_).write(Ptr::<i32>::null());
        field!(this, size_).write(0_usize);
        field!(this, capacity_).write(0_usize);
        field!(this, empty_).write(0_i32);
        field!(this, allocator_).write(CxxAllocator::zero_init());
    }
    pub fn constructor_2(this: Ptr<Self>, allocator: LvalueRef<Const<CxxAllocator<i32>>>) {
        let allocator = allocator.const_cast();
        field!(this, data_).write(Ptr::<i32>::null());
        field!(this, size_).write(0_usize);
        field!(this, capacity_).write(0_usize);
        field!(this, empty_).write(0_i32);
        field!(this, allocator_).write(Default::default());
    }
    pub fn constructor_9(
        this: Ptr<Self>,
        mut chars: Ptr<i32>,
        mut n: usize,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let allocator = allocator.const_cast();
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(
            this.clone(),
            LvalueRef::bind((allocator).clone()),
        );
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56(
                LvalueRef::bind(this.clone()),
                (chars).clone(),
                n,
            )
        };
    }
    pub fn constructor_10(
        this: Ptr<Self>,
        mut chars: Ptr<i32>,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let allocator = allocator.const_cast();
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(
            this.clone(),
            LvalueRef::bind((allocator).clone()),
        );
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56(
                LvalueRef::bind(this.clone()),
                (chars).clone(),
                {
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__length ( (chars ).clone() , )
                },
            )
        };
    }
    pub fn constructor_11(
        this: Ptr<Self>,
        mut n: usize,
        mut c: i32,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let allocator = allocator.const_cast();
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(
            this.clone(),
            LvalueRef::bind((allocator).clone()),
        );
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_60(
                LvalueRef::bind(this.clone()),
                n,
                c,
            )
        };
    }
    pub fn begin_24(this: LvalueRef<Self>) -> Ptr<i32> {
        let this = this.as_pointer();
        return {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__data(
                LvalueRef::bind(this.clone()),
            )
        };
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return field!(this, size_).read();
    }
    pub fn max_size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return (((18446744073709551615 as usize).wrapping_div(2_usize) as u64)
            .wrapping_div(::std::mem::size_of::<i32>() as u64) as u64)
            .wrapping_sub(1_u64) as usize;
    }
    pub fn capacity(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return if field!(this, capacity_).read() > (anon_8___local as usize) {
            field!(this, capacity_).read()
        } else {
            anon_8___local as usize
        };
    }
    pub fn append_56(
        this: LvalueRef<Self>,
        mut chars: Ptr<i32>,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        if n > (field!(this, capacity_).read()).wrapping_sub(field!(this, size_).read()) {
            let mut old_capacity: usize = field!(this, capacity_).read();
            let mut old: Ptr<i32> = {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__grow(
                    LvalueRef::bind(this.clone()),
                    (field!(this, size_).read()).wrapping_add(n),
                )
            };
            {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                    field!(this, data_)
                        .cloned()
                        .offset((field!(this, size_).read()) as isize),
                    (chars).clone(),
                    n,
                )
            };
            {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__deallocate ( LvalueRef::bind(this.clone()) , (old ).clone() , old_capacity , )
            };
        } else {
            {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                    field!(this, data_)
                        .cloned()
                        .offset((field!(this, size_).read()) as isize),
                    (chars).clone(),
                    n,
                )
            };
        }
        if n != 0_usize {
            {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size ( LvalueRef::bind(this.clone()) , ( field!(this , size_).read() ) . wrapping_add ( n ) , )
            };
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn append_58(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        let other = other.const_cast();
        return LvalueRef ::bind ( (  { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56 ( LvalueRef::bind(this.clone()) ,   { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind((other ).clone()) , ) }   , field!(other, size_).read() , ) }   ).as_pointer() ) ;
    }
    pub fn append_60(
        this: LvalueRef<Self>,
        mut n: usize,
        mut c: i32,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        if n > (field!(this, capacity_).read()).wrapping_sub(field!(this, size_).read()) {
            {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__reallocate ( LvalueRef::bind(this.clone()) ,   { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__next_capacity ( LvalueRef::bind(this.clone()) , ( field!(this , size_).read() ) . wrapping_add ( n ) , ) }   , )
            };
        }
        {
            let mut i: usize = 0_usize;
            'loop_: while i < n {
                'for_body: {
                    elem!(
                        field!(this, data_).cloned(),
                        (field!(this, size_).read()).wrapping_add(i)
                    )
                    .write(c);
                }
                i.prefix_inc();
            }
        }
        if n != 0_usize {
            {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size ( LvalueRef::bind(this.clone()) , ( field!(this , size_).read() ) . wrapping_add ( n ) , )
            };
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn push_back(this: LvalueRef<Self>, mut c: i32) {
        let this = this.as_pointer();
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_60(
                LvalueRef::bind(this.clone()),
                1_usize,
                c,
            )
        };
    }
    pub fn insert_82(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut chars: Ptr<i32>,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__check(
                LvalueRef::bind(this.clone()),
                pos,
                Ptr::<i8>::from_string_literal(b"basic_string::insert"),
            )
        };
        return LvalueRef ::bind ( (  { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::replace_96 ( LvalueRef::bind(this.clone()) , pos , 0_usize , chars , n , ) }   ).as_pointer() ) ;
    }
    pub fn insert_84(
        this: LvalueRef<Self>,
        mut pos: usize,
        other: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        let other = other.const_cast();
        return LvalueRef ::bind ( (  { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::insert_82 ( LvalueRef::bind(this.clone()) , pos ,   { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind((other ).clone()) , ) }   , field!(other, size_).read() , ) }   ).as_pointer() ) ;
    }
    pub fn insert_86(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
        mut c: i32,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        return LvalueRef::bind({
            temporary!(__tmp_7: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_6: Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (  { let __object = this.clone(); temporary!(__tmp_6, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_11(__tmp_6.as_pointer(), n , c , LvalueRef::bind(temporary!(__tmp_7 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) )) ); std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::insert_84 ( LvalueRef::bind(__object) , pos , LvalueRef ::bind ( __tmp_6.as_pointer() ) , ) }   ).as_pointer()
        });
    }
    pub fn erase(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__check(
                LvalueRef::bind(this.clone()),
                pos,
                Ptr::<i8>::from_string_literal(b"basic_string::erase"),
            )
        };
        n = {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__limit(
                LvalueRef::bind(this.clone()),
                pos,
                n,
            )
        };
        if n != 0_usize {
            {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                    field!(this, data_).cloned().offset((pos) as isize),
                    field!(this, data_)
                        .cloned()
                        .offset((pos) as isize)
                        .offset((n) as isize),
                    ((field!(this, size_).read()).wrapping_sub(pos)).wrapping_sub(n),
                )
            };
            {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size ( LvalueRef::bind(this.clone()) , ( field!(this , size_).read() ) . wrapping_sub ( n ) , )
            };
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn replace_96(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
        mut chars: Ptr<i32>,
        mut chars_n: usize,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__check(
                LvalueRef::bind(this.clone()),
                pos,
                Ptr::<i8>::from_string_literal(b"basic_string::replace"),
            )
        };
        n = {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__limit(
                LvalueRef::bind(this.clone()),
                pos,
                n,
            )
        };
        if chars_n == 0_usize {
            return LvalueRef ::bind ( (  { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::erase ( LvalueRef::bind(this.clone()) , pos , n , ) }   ).as_pointer() ) ;
        }
        let mut size: usize = ((field!(this, size_).read()).wrapping_sub(n)).wrapping_add(chars_n);
        let mut capacity: usize = if size > field!(this, capacity_).read() {
            {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__next_capacity ( LvalueRef::bind(this.clone()) , size , )
            }
        } else {
            field!(this, capacity_).read()
        };
        let mut replaced: Ptr<i32> = {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__allocate(
                LvalueRef::bind(this.clone()),
                capacity,
            )
        };
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                (replaced).clone(),
                {
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_114 ( LvalueRef::bind(this.clone()) , )
                },
                pos,
            )
        };
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                replaced.offset((pos) as isize),
                (chars).clone(),
                chars_n,
            )
        };
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy ( replaced . offset ( ( pos ) as isize ) . offset ( ( chars_n ) as isize ) , ( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_114 ( LvalueRef::bind(this.clone()) , ) } ) . offset ( ( pos ) as isize ) . offset ( ( n ) as isize ) , ( ( field!(this , size_).read() ) . wrapping_sub ( pos ) ) . wrapping_sub ( n ) , )
        };
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__deallocate ( LvalueRef::bind(this.clone()) , field!(this , data_).cloned() , field!(this , capacity_).read() , )
        };
        field!(this, capacity_).write(capacity);
        field!(this, data_).write((replaced).clone());
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size(
                LvalueRef::bind(this.clone()),
                size,
            )
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn c_str(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113(
                LvalueRef::bind(this.clone()),
            )
        };
    }
    pub fn data_113(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return if !(field!(this, data_).cloned()).is_null() {
            field!(this, data_).cloned()
        } else {
            field_ptr!(this, empty_)
        };
    }
    pub fn data_114(this: LvalueRef<Self>) -> Ptr<i32> {
        let this = this.as_pointer();
        return {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__data(
                LvalueRef::bind(this.clone()),
            )
        };
    }
    pub fn substr(
        this: LvalueRef<Const<Self>>,
        __return: Ptr<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        mut pos: usize,
        mut n: usize,
    ) {
        let this = this.const_cast();
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__check(
                LvalueRef::bind(this.clone()),
                pos,
                Ptr::<i8>::from_string_literal(b"basic_string::substr"),
            )
        };
        {
            temporary!(__tmp_8: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_9(__return.clone(), ( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind(this.clone()) , ) } ) . offset ( ( pos ) as isize ) ,   { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__limit ( LvalueRef::bind(this.clone()) , pos , n , ) }   , LvalueRef::bind(temporary!(__tmp_8 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) ))
        };
        return;
    }
    pub fn compare_148(this: LvalueRef<Const<Self>>, mut chars: Ptr<i32>) -> i32 {
        let this = this.const_cast();
        return {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__compare(
                {
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind(this.clone()) , )
                },
                field!(this, size_).read(),
                (chars).clone(),
                {
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__length ( (chars ).clone() , )
                },
            )
        };
    }
    fn __length(mut chars: Ptr<i32>) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_9: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !({
                temporary!(__tmp_9 = Rc::new(RefCell::new(0_i32)));
                char_traits_eq_9(
                    LvalueRef::bind(chars.offset((n) as isize)),
                    LvalueRef::bind(__tmp_9.as_pointer()),
                )
            })
        } {
            n.prefix_inc();
        }
        return n;
    }
    fn __copy(mut to: Ptr<i32>, mut from: Ptr<i32>, mut n: usize) {
        {
            let mut i: usize = 0_usize;
            'loop_: while i < n {
                'for_body: {
                    elem!(to, i).write(elem!(from, i).read());
                }
                i.prefix_inc();
            }
        }
    }
    fn __compare(mut a: Ptr<i32>, mut a_n: usize, mut b: Ptr<i32>, mut b_n: usize) -> i32 {
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < a_n) && (i < b_n) {
                'for_body: {
                    if {
                        char_traits_lt_10(
                            LvalueRef::bind(a.offset((i) as isize)),
                            LvalueRef::bind(b.offset((i) as isize)),
                        )
                    } {
                        return -1_i32;
                    }
                    if {
                        char_traits_lt_10(
                            LvalueRef::bind(b.offset((i) as isize)),
                            LvalueRef::bind(a.offset((i) as isize)),
                        )
                    } {
                        return 1;
                    }
                }
                i.prefix_inc();
            }
        }
        return if a_n < b_n {
            -1_i32
        } else {
            if a_n > b_n { 1 } else { 0 }
        };
    }
    fn __data(this: LvalueRef<Self>) -> Ptr<i32> {
        let this = this.as_pointer();
        return if !(field!(this, data_).cloned()).is_null() {
            field!(this, data_).cloned()
        } else {
            field_ptr!(this, empty_)
        };
    }
    fn __check(this: LvalueRef<Const<Self>>, mut pos: usize, mut what: Ptr<i8>) {
        let this = this.const_cast();
        if pos > field!(this, size_).read() {
            std::process::abort();
        }
    }
    fn __limit(this: LvalueRef<Const<Self>>, mut pos: usize, mut n: usize) -> usize {
        let this = this.const_cast();
        return if n < (field!(this, size_).read()).wrapping_sub(pos) {
            n
        } else {
            (field!(this, size_).read()).wrapping_sub(pos)
        };
    }
    fn __set_size(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        field!(this, size_).write(n);
        if !(field!(this, data_).cloned()).is_null() {
            elem!(field!(this, data_).cloned(), n).write(0_i32);
        }
    }
    fn __allocate(this: LvalueRef<Self>, mut n: usize) -> Ptr<i32> {
        let this = this.as_pointer();
        {
            return Ptr::alloc_array(
                (0..(n).wrapping_add(1_usize))
                    .map(|_| 0_i32)
                    .collect::<Box<[i32]>>(),
            );
        }
        panic!("ub: non-void function does not return a value")
    }
    fn __deallocate(this: LvalueRef<Self>, mut allocated: Ptr<i32>, mut n: usize) {
        let this = this.as_pointer();
        {
            allocated.delete();
        }
    }
    fn __next_capacity(this: LvalueRef<Const<Self>>, mut n: usize) -> usize {
        let this = this.const_cast();
        if n > ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::max_size(
                LvalueRef::bind(this.clone()),
            )
        }) {
            std::process::abort();
        }
        return if (n < (2_usize).wrapping_mul({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::capacity(
                LvalueRef::bind(this.clone()),
            )
        })) && (n > (anon_8___local as usize))
        {
            ( 2_usize ) . wrapping_mul (   { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::capacity ( LvalueRef::bind(this.clone()) , ) }   )
        } else {
            n
        };
    }
    fn __grow(this: LvalueRef<Self>, mut n: usize) -> Ptr<i32> {
        let this = this.as_pointer();
        let mut capacity: usize = {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__next_capacity ( LvalueRef::bind(this.clone()) , n , )
        };
        let mut grown: Ptr<i32> = {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__allocate(
                LvalueRef::bind(this.clone()),
                capacity,
            )
        };
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                (grown).clone(),
                field!(this, data_).cloned(),
                field!(this, size_).read(),
            )
        };
        field!(this, capacity_).write(capacity);
        let mut old: Ptr<i32> = field!(this, data_).cloned();
        field!(this, data_).write((grown).clone());
        return old;
    }
    fn __reallocate(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        let mut moved: Ptr<i32> = {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__allocate(
                LvalueRef::bind(this.clone()),
                n,
            )
        };
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                (moved).clone(),
                field!(this, data_).cloned(),
                field!(this, size_).read(),
            )
        };
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__deallocate ( LvalueRef::bind(this.clone()) , field!(this , data_).cloned() , field!(this , capacity_).read() , )
        };
        field!(this, data_).write((moved).clone());
        field!(this, capacity_).write(n);
    }
    pub fn append_61_const_char_ptr_void(
        this: LvalueRef<Self>,
        mut first: Ptr<i8>,
        mut last: Ptr<i8>,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        object!(chars, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1());
        'loop_: while { (first).clone() } != { (last).clone() } {
            'for_body: {
                {
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back ( LvalueRef::bind(chars .as_pointer() ) ,   ( first .read() ) as i32   , )
                };
            }
            first.prefix_inc();
        }
        return LvalueRef ::bind ( (  { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( chars .as_pointer() ) , ) }   ).as_pointer() ) ;
    }
    pub fn insert_87_wchar_t_ptr_0(
        this: LvalueRef<Self>,
        mut position: Ptr<i32>,
        mut c: i32,
    ) -> Ptr<i32> {
        let this = this.as_pointer();
        let mut pos: usize = (((position).clone()
            - ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_24 ( LvalueRef::bind(this.clone()) , )
            })) as i64) as usize;
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::insert_86(
                LvalueRef::bind(this.clone()),
                pos,
                1_usize,
                c,
            )
        };
        return ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_24(
                LvalueRef::bind(this.clone()),
            )
        })
        .offset((pos) as isize);
    }
}
impl Destructible for std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__deallocate ( LvalueRef::bind(this.clone()) , field!(this , data_).cloned() , field!(this , capacity_).read() , )
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
    }
}
thread_local!(
    pub static npos_11: Value<usize> = Rc::new(RefCell::new(-1_i32 as usize));
);
pub fn operator_add_12(
    __return: Ptr<std_basic_string_char__Tr__std_allocator_char__>,
    a: i8,
    b: LvalueRef<Const<std_basic_string_char__Tr__std_allocator_char__>>,
) {
    let b = b.const_cast();
    let a: Value<i8> = Rc::new(RefCell::new(a));
    {
        std_basic_string_char__Tr__std_allocator_char__::__concat(
            __return.clone(),
            a.as_pointer(),
            1_usize,
            {
                std_basic_string_char__Tr__std_allocator_char__::data_113(LvalueRef::bind(
                    (b).clone(),
                ))
            },
            field!(b, size_).read(),
        )
    };
    return;
}
pub fn operator_add_13(
    __return: Ptr<std_basic_string_char__Tr__std_allocator_char__>,
    a: RvalueRef<std_basic_string_char__Tr__std_allocator_char__>,
    b: LvalueRef<Const<std_basic_string_char__Tr__std_allocator_char__>>,
) {
    let a = a.as_pointer();
    let b = b.const_cast();
    std_basic_string_char__Tr__std_allocator_char__::constructor_4(
        __return.clone(),
        RvalueRef::bind(
            ({
                std_basic_string_char__Tr__std_allocator_char__::append_58(
                    LvalueRef::bind((a).clone()),
                    LvalueRef::bind((b).clone()),
                )
            })
            .as_pointer(),
        ),
    );
    return;
}
pub fn operator_add_14(
    __return: Ptr<std_basic_string_char__Tr__std_allocator_char__>,
    a: RvalueRef<std_basic_string_char__Tr__std_allocator_char__>,
    mut b: Ptr<i8>,
) {
    let a = a.as_pointer();
    std_basic_string_char__Tr__std_allocator_char__::constructor_4(
        __return.clone(),
        RvalueRef::bind(
            ({
                std_basic_string_char__Tr__std_allocator_char__::append_57(
                    LvalueRef::bind((a).clone()),
                    (b).clone(),
                )
            })
            .as_pointer(),
        ),
    );
    return;
}
pub fn operator_eq_15(
    a: LvalueRef<Const<std_basic_string_char__Tr__std_allocator_char__>>,
    b: LvalueRef<Const<std_basic_string_char__Tr__std_allocator_char__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ field!(a, size_).read() } == { field!(b, size_).read() })
        && (({
            std_basic_string_char__Tr__std_allocator_char__::compare_147(
                LvalueRef::bind((a).clone()),
                LvalueRef::bind((b).clone()),
            )
        }) == 0);
}
pub fn operator_lt_16(
    a: LvalueRef<Const<std_basic_string_char__Tr__std_allocator_char__>>,
    mut b: Ptr<i8>,
) -> bool {
    let a = a.const_cast();
    return ({
        std_basic_string_char__Tr__std_allocator_char__::compare_148(
            LvalueRef::bind((a).clone()),
            b,
        )
    }) < 0;
}
pub type anon_17 = usize;
pub const anon_17___local: anon_17 = 15;
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(32)]
pub struct std_basic_string_char__Tr__std_allocator_char__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<i8>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    capacity_: usize,
    #[offset(24)]
    empty_: i8,
    #[offset(25)]
    #[byte_size(1)]
    allocator_: CxxAllocator<i8>,
}
impl std_basic_string_char__Tr__std_allocator_char__ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, data_).write(Ptr::<i8>::null());
        field!(this, size_).write(0_usize);
        field!(this, capacity_).write(0_usize);
        field!(this, empty_).write(0_i8);
        field!(this, allocator_).write(CxxAllocator::zero_init());
    }
    pub fn constructor_2(this: Ptr<Self>, allocator: LvalueRef<Const<CxxAllocator<i8>>>) {
        let allocator = allocator.const_cast();
        field!(this, data_).write(Ptr::<i8>::null());
        field!(this, size_).write(0_usize);
        field!(this, capacity_).write(0_usize);
        field!(this, empty_).write(0_i8);
        field!(this, allocator_).write(Default::default());
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        other: RvalueRef<std_basic_string_char__Tr__std_allocator_char__>,
    ) {
        let other = other.as_pointer();
        field!(this, data_).write(field!(other, data_).cloned());
        field!(this, size_).write(field!(other, size_).read());
        field!(this, capacity_).write(field!(other, capacity_).read());
        field!(this, empty_).write(0_i8);
        field!(this, allocator_).write(Default::default());
        {
            std_basic_string_char__Tr__std_allocator_char__::__release(LvalueRef::bind(
                (other).clone(),
            ))
        };
    }
    pub fn constructor_10(
        this: Ptr<Self>,
        mut chars: Ptr<i8>,
        allocator: LvalueRef<Const<CxxAllocator<i8>>>,
    ) {
        let allocator = allocator.const_cast();
        std_basic_string_char__Tr__std_allocator_char__::constructor_2(
            this.clone(),
            LvalueRef::bind((allocator).clone()),
        );
        {
            std_basic_string_char__Tr__std_allocator_char__::append_56(
                LvalueRef::bind(this.clone()),
                (chars).clone(),
                { std_basic_string_char__Tr__std_allocator_char__::__length((chars).clone()) },
            )
        };
    }
    pub fn constructor_11(
        this: Ptr<Self>,
        mut n: usize,
        mut c: i8,
        allocator: LvalueRef<Const<CxxAllocator<i8>>>,
    ) {
        let allocator = allocator.const_cast();
        std_basic_string_char__Tr__std_allocator_char__::constructor_2(
            this.clone(),
            LvalueRef::bind((allocator).clone()),
        );
        {
            std_basic_string_char__Tr__std_allocator_char__::append_60(
                LvalueRef::bind(this.clone()),
                n,
                c,
            )
        };
    }
    pub fn begin_24(this: LvalueRef<Self>) -> Ptr<i8> {
        let this = this.as_pointer();
        return {
            std_basic_string_char__Tr__std_allocator_char__::__data(LvalueRef::bind(this.clone()))
        };
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return field!(this, size_).read();
    }
    pub fn max_size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return (((18446744073709551615 as usize).wrapping_div(2_usize) as u64)
            .wrapping_div(::std::mem::size_of::<i8>() as u64) as u64)
            .wrapping_sub(1_u64) as usize;
    }
    pub fn capacity(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return if field!(this, capacity_).read() > (anon_17___local as usize) {
            field!(this, capacity_).read()
        } else {
            anon_17___local as usize
        };
    }
    pub fn reserve_44(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        if n > field!(this, capacity_).read() {
            {
                std_basic_string_char__Tr__std_allocator_char__::__reallocate(
                    LvalueRef::bind(this.clone()),
                    n,
                )
            };
        }
    }
    pub fn append_56(
        this: LvalueRef<Self>,
        mut chars: Ptr<i8>,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_char__Tr__std_allocator_char__> {
        let this = this.as_pointer();
        if n > (field!(this, capacity_).read()).wrapping_sub(field!(this, size_).read()) {
            let mut old_capacity: usize = field!(this, capacity_).read();
            let mut old: Ptr<i8> = {
                std_basic_string_char__Tr__std_allocator_char__::__grow(
                    LvalueRef::bind(this.clone()),
                    (field!(this, size_).read()).wrapping_add(n),
                )
            };
            {
                std_basic_string_char__Tr__std_allocator_char__::__copy(
                    field!(this, data_)
                        .cloned()
                        .offset((field!(this, size_).read()) as isize),
                    (chars).clone(),
                    n,
                )
            };
            {
                std_basic_string_char__Tr__std_allocator_char__::__deallocate(
                    LvalueRef::bind(this.clone()),
                    (old).clone(),
                    old_capacity,
                )
            };
        } else {
            {
                std_basic_string_char__Tr__std_allocator_char__::__copy(
                    field!(this, data_)
                        .cloned()
                        .offset((field!(this, size_).read()) as isize),
                    (chars).clone(),
                    n,
                )
            };
        }
        if n != 0_usize {
            {
                std_basic_string_char__Tr__std_allocator_char__::__set_size(
                    LvalueRef::bind(this.clone()),
                    (field!(this, size_).read()).wrapping_add(n),
                )
            };
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn append_57(
        this: LvalueRef<Self>,
        mut chars: Ptr<i8>,
    ) -> LvalueRef<std_basic_string_char__Tr__std_allocator_char__> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            ({
                std_basic_string_char__Tr__std_allocator_char__::append_56(
                    LvalueRef::bind(this.clone()),
                    (chars).clone(),
                    { std_basic_string_char__Tr__std_allocator_char__::__length((chars).clone()) },
                )
            })
            .as_pointer(),
        );
    }
    pub fn append_58(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_basic_string_char__Tr__std_allocator_char__>>,
    ) -> LvalueRef<std_basic_string_char__Tr__std_allocator_char__> {
        let this = this.as_pointer();
        let other = other.const_cast();
        return LvalueRef::bind(
            ({
                std_basic_string_char__Tr__std_allocator_char__::append_56(
                    LvalueRef::bind(this.clone()),
                    {
                        std_basic_string_char__Tr__std_allocator_char__::data_113(LvalueRef::bind(
                            (other).clone(),
                        ))
                    },
                    field!(other, size_).read(),
                )
            })
            .as_pointer(),
        );
    }
    pub fn append_60(
        this: LvalueRef<Self>,
        mut n: usize,
        mut c: i8,
    ) -> LvalueRef<std_basic_string_char__Tr__std_allocator_char__> {
        let this = this.as_pointer();
        if n > (field!(this, capacity_).read()).wrapping_sub(field!(this, size_).read()) {
            {
                std_basic_string_char__Tr__std_allocator_char__::__reallocate(
                    LvalueRef::bind(this.clone()),
                    {
                        std_basic_string_char__Tr__std_allocator_char__::__next_capacity(
                            LvalueRef::bind(this.clone()),
                            (field!(this, size_).read()).wrapping_add(n),
                        )
                    },
                )
            };
        }
        {
            let mut i: usize = 0_usize;
            'loop_: while i < n {
                'for_body: {
                    elem!(
                        field!(this, data_).cloned(),
                        (field!(this, size_).read()).wrapping_add(i)
                    )
                    .write(c);
                }
                i.prefix_inc();
            }
        }
        if n != 0_usize {
            {
                std_basic_string_char__Tr__std_allocator_char__::__set_size(
                    LvalueRef::bind(this.clone()),
                    (field!(this, size_).read()).wrapping_add(n),
                )
            };
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn insert_82(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut chars: Ptr<i8>,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_char__Tr__std_allocator_char__> {
        let this = this.as_pointer();
        {
            std_basic_string_char__Tr__std_allocator_char__::__check(
                LvalueRef::bind(this.clone()),
                pos,
                Ptr::<i8>::from_string_literal(b"basic_string::insert"),
            )
        };
        return LvalueRef::bind(
            ({
                std_basic_string_char__Tr__std_allocator_char__::replace_96(
                    LvalueRef::bind(this.clone()),
                    pos,
                    0_usize,
                    chars,
                    n,
                )
            })
            .as_pointer(),
        );
    }
    pub fn insert_83(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut chars: Ptr<i8>,
    ) -> LvalueRef<std_basic_string_char__Tr__std_allocator_char__> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            ({
                std_basic_string_char__Tr__std_allocator_char__::insert_82(
                    LvalueRef::bind(this.clone()),
                    pos,
                    (chars).clone(),
                    { std_basic_string_char__Tr__std_allocator_char__::__length((chars).clone()) },
                )
            })
            .as_pointer(),
        );
    }
    pub fn insert_84(
        this: LvalueRef<Self>,
        mut pos: usize,
        other: LvalueRef<Const<std_basic_string_char__Tr__std_allocator_char__>>,
    ) -> LvalueRef<std_basic_string_char__Tr__std_allocator_char__> {
        let this = this.as_pointer();
        let other = other.const_cast();
        return LvalueRef::bind(
            ({
                std_basic_string_char__Tr__std_allocator_char__::insert_82(
                    LvalueRef::bind(this.clone()),
                    pos,
                    {
                        std_basic_string_char__Tr__std_allocator_char__::data_113(LvalueRef::bind(
                            (other).clone(),
                        ))
                    },
                    field!(other, size_).read(),
                )
            })
            .as_pointer(),
        );
    }
    pub fn insert_86(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
        mut c: i8,
    ) -> LvalueRef<std_basic_string_char__Tr__std_allocator_char__> {
        let this = this.as_pointer();
        return LvalueRef::bind({
            temporary!(__tmp_11: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_10: Value<std_basic_string_char__Tr__std_allocator_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                let __object = this.clone();
                temporary!(
                    __tmp_10,
                    std_basic_string_char__Tr__std_allocator_char__::constructor_11(
                        __tmp_10.as_pointer(),
                        n,
                        c,
                        LvalueRef::bind(temporary!(
                            __tmp_11 = Rc::new(RefCell::new(CxxAllocator::zero_init()))
                        ))
                    )
                );
                std_basic_string_char__Tr__std_allocator_char__::insert_84(
                    LvalueRef::bind(__object),
                    pos,
                    LvalueRef::bind(__tmp_10.as_pointer()),
                )
            })
            .as_pointer()
        });
    }
    pub fn erase(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_char__Tr__std_allocator_char__> {
        let this = this.as_pointer();
        {
            std_basic_string_char__Tr__std_allocator_char__::__check(
                LvalueRef::bind(this.clone()),
                pos,
                Ptr::<i8>::from_string_literal(b"basic_string::erase"),
            )
        };
        n = {
            std_basic_string_char__Tr__std_allocator_char__::__limit(
                LvalueRef::bind(this.clone()),
                pos,
                n,
            )
        };
        if n != 0_usize {
            {
                std_basic_string_char__Tr__std_allocator_char__::__copy(
                    field!(this, data_).cloned().offset((pos) as isize),
                    field!(this, data_)
                        .cloned()
                        .offset((pos) as isize)
                        .offset((n) as isize),
                    ((field!(this, size_).read()).wrapping_sub(pos)).wrapping_sub(n),
                )
            };
            {
                std_basic_string_char__Tr__std_allocator_char__::__set_size(
                    LvalueRef::bind(this.clone()),
                    (field!(this, size_).read()).wrapping_sub(n),
                )
            };
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn replace_96(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
        mut chars: Ptr<i8>,
        mut chars_n: usize,
    ) -> LvalueRef<std_basic_string_char__Tr__std_allocator_char__> {
        let this = this.as_pointer();
        {
            std_basic_string_char__Tr__std_allocator_char__::__check(
                LvalueRef::bind(this.clone()),
                pos,
                Ptr::<i8>::from_string_literal(b"basic_string::replace"),
            )
        };
        n = {
            std_basic_string_char__Tr__std_allocator_char__::__limit(
                LvalueRef::bind(this.clone()),
                pos,
                n,
            )
        };
        if chars_n == 0_usize {
            return LvalueRef::bind(
                ({
                    std_basic_string_char__Tr__std_allocator_char__::erase(
                        LvalueRef::bind(this.clone()),
                        pos,
                        n,
                    )
                })
                .as_pointer(),
            );
        }
        let mut size: usize = ((field!(this, size_).read()).wrapping_sub(n)).wrapping_add(chars_n);
        let mut capacity: usize = if size > field!(this, capacity_).read() {
            {
                std_basic_string_char__Tr__std_allocator_char__::__next_capacity(
                    LvalueRef::bind(this.clone()),
                    size,
                )
            }
        } else {
            field!(this, capacity_).read()
        };
        let mut replaced: Ptr<i8> = {
            std_basic_string_char__Tr__std_allocator_char__::__allocate(
                LvalueRef::bind(this.clone()),
                capacity,
            )
        };
        {
            std_basic_string_char__Tr__std_allocator_char__::__copy(
                (replaced).clone(),
                {
                    std_basic_string_char__Tr__std_allocator_char__::data_114(LvalueRef::bind(
                        this.clone(),
                    ))
                },
                pos,
            )
        };
        {
            std_basic_string_char__Tr__std_allocator_char__::__copy(
                replaced.offset((pos) as isize),
                (chars).clone(),
                chars_n,
            )
        };
        {
            std_basic_string_char__Tr__std_allocator_char__::__copy(
                replaced.offset((pos) as isize).offset((chars_n) as isize),
                ({
                    std_basic_string_char__Tr__std_allocator_char__::data_114(LvalueRef::bind(
                        this.clone(),
                    ))
                })
                .offset((pos) as isize)
                .offset((n) as isize),
                ((field!(this, size_).read()).wrapping_sub(pos)).wrapping_sub(n),
            )
        };
        {
            std_basic_string_char__Tr__std_allocator_char__::__deallocate(
                LvalueRef::bind(this.clone()),
                field!(this, data_).cloned(),
                field!(this, capacity_).read(),
            )
        };
        field!(this, capacity_).write(capacity);
        field!(this, data_).write((replaced).clone());
        {
            std_basic_string_char__Tr__std_allocator_char__::__set_size(
                LvalueRef::bind(this.clone()),
                size,
            )
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn replace_97(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
        mut chars: Ptr<i8>,
    ) -> LvalueRef<std_basic_string_char__Tr__std_allocator_char__> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            ({
                std_basic_string_char__Tr__std_allocator_char__::replace_96(
                    LvalueRef::bind(this.clone()),
                    pos,
                    n,
                    (chars).clone(),
                    { std_basic_string_char__Tr__std_allocator_char__::__length((chars).clone()) },
                )
            })
            .as_pointer(),
        );
    }
    pub fn replace_98(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
        other: LvalueRef<Const<std_basic_string_char__Tr__std_allocator_char__>>,
    ) -> LvalueRef<std_basic_string_char__Tr__std_allocator_char__> {
        let this = this.as_pointer();
        let other = other.const_cast();
        return LvalueRef::bind(
            ({
                std_basic_string_char__Tr__std_allocator_char__::replace_96(
                    LvalueRef::bind(this.clone()),
                    pos,
                    n,
                    {
                        std_basic_string_char__Tr__std_allocator_char__::data_113(LvalueRef::bind(
                            (other).clone(),
                        ))
                    },
                    field!(other, size_).read(),
                )
            })
            .as_pointer(),
        );
    }
    pub fn replace_100(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
        mut c_n: usize,
        mut c: i8,
    ) -> LvalueRef<std_basic_string_char__Tr__std_allocator_char__> {
        let this = this.as_pointer();
        return LvalueRef::bind({
            temporary!(__tmp_13: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_12: Value<std_basic_string_char__Tr__std_allocator_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                let __object = this.clone();
                temporary!(
                    __tmp_12,
                    std_basic_string_char__Tr__std_allocator_char__::constructor_11(
                        __tmp_12.as_pointer(),
                        c_n,
                        c,
                        LvalueRef::bind(temporary!(
                            __tmp_13 = Rc::new(RefCell::new(CxxAllocator::zero_init()))
                        ))
                    )
                );
                std_basic_string_char__Tr__std_allocator_char__::replace_98(
                    LvalueRef::bind(__object),
                    pos,
                    n,
                    LvalueRef::bind(__tmp_12.as_pointer()),
                )
            })
            .as_pointer()
        });
    }
    pub fn c_str(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return {
            std_basic_string_char__Tr__std_allocator_char__::data_113(LvalueRef::bind(this.clone()))
        };
    }
    pub fn data_113(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return if !(field!(this, data_).cloned()).is_null() {
            field!(this, data_).cloned()
        } else {
            field_ptr!(this, empty_)
        };
    }
    pub fn data_114(this: LvalueRef<Self>) -> Ptr<i8> {
        let this = this.as_pointer();
        return {
            std_basic_string_char__Tr__std_allocator_char__::__data(LvalueRef::bind(this.clone()))
        };
    }
    pub fn find_116(
        this: LvalueRef<Const<Self>>,
        mut chars: Ptr<i8>,
        mut pos: usize,
        mut n: usize,
    ) -> usize {
        let this = this.const_cast();
        'loop_: while (pos <= field!(this, size_).read())
            && (n <= (field!(this, size_).read()).wrapping_sub(pos))
        {
            'for_body: {
                if {
                    std_basic_string_char__Tr__std_allocator_char__::__has_at(
                        LvalueRef::bind(this.clone()),
                        pos,
                        (chars).clone(),
                        n,
                    )
                } {
                    return pos;
                }
            }
            pos.prefix_inc();
        }
        return 18446744073709551615 as usize;
    }
    pub fn find_123(this: LvalueRef<Const<Self>>, mut chars: Ptr<i8>, mut pos: usize) -> usize {
        let this = this.const_cast();
        return {
            std_basic_string_char__Tr__std_allocator_char__::find_116(
                LvalueRef::bind(this.clone()),
                (chars).clone(),
                pos,
                { std_basic_string_char__Tr__std_allocator_char__::__length((chars).clone()) },
            )
        };
    }
    pub fn find_124(this: LvalueRef<Const<Self>>, c: i8, mut pos: usize) -> usize {
        let this = this.const_cast();
        let c: Value<i8> = Rc::new(RefCell::new(c));
        return {
            std_basic_string_char__Tr__std_allocator_char__::find_116(
                LvalueRef::bind(this.clone()),
                c.as_pointer(),
                pos,
                1_usize,
            )
        };
    }
    pub fn compare_147(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_basic_string_char__Tr__std_allocator_char__>>,
    ) -> i32 {
        let this = this.const_cast();
        let other = other.const_cast();
        return {
            std_basic_string_char__Tr__std_allocator_char__::__compare(
                {
                    std_basic_string_char__Tr__std_allocator_char__::data_113(LvalueRef::bind(
                        this.clone(),
                    ))
                },
                field!(this, size_).read(),
                {
                    std_basic_string_char__Tr__std_allocator_char__::data_113(LvalueRef::bind(
                        (other).clone(),
                    ))
                },
                field!(other, size_).read(),
            )
        };
    }
    pub fn compare_148(this: LvalueRef<Const<Self>>, mut chars: Ptr<i8>) -> i32 {
        let this = this.const_cast();
        return {
            std_basic_string_char__Tr__std_allocator_char__::__compare(
                {
                    std_basic_string_char__Tr__std_allocator_char__::data_113(LvalueRef::bind(
                        this.clone(),
                    ))
                },
                field!(this, size_).read(),
                (chars).clone(),
                { std_basic_string_char__Tr__std_allocator_char__::__length((chars).clone()) },
            )
        };
    }
    fn __length(mut chars: Ptr<i8>) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while !({ Tr::eq(elem!(chars, n).read(), 0_i8) }) {
            n.prefix_inc();
        }
        return n;
    }
    fn __copy(mut to: Ptr<i8>, mut from: Ptr<i8>, mut n: usize) {
        {
            let mut i: usize = 0_usize;
            'loop_: while i < n {
                'for_body: {
                    elem!(to, i).write(elem!(from, i).read());
                }
                i.prefix_inc();
            }
        }
    }
    fn __compare(mut a: Ptr<i8>, mut a_n: usize, mut b: Ptr<i8>, mut b_n: usize) -> i32 {
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < a_n) && (i < b_n) {
                'for_body: {
                    if { Tr::lt(elem!(a, i).read(), elem!(b, i).read()) } {
                        return -1_i32;
                    }
                    if { Tr::lt(elem!(b, i).read(), elem!(a, i).read()) } {
                        return 1;
                    }
                }
                i.prefix_inc();
            }
        }
        return if a_n < b_n {
            -1_i32
        } else {
            if a_n > b_n { 1 } else { 0 }
        };
    }
    fn __concat(
        __return: Ptr<std_basic_string_char__Tr__std_allocator_char__>,
        mut a: Ptr<i8>,
        mut a_n: usize,
        mut b: Ptr<i8>,
        mut b_n: usize,
    ) {
        let string: Ptr<std_basic_string_char__Tr__std_allocator_char__> = __return.clone();
        std_basic_string_char__Tr__std_allocator_char__::constructor_1(__return.clone());
        let _returned_string = ::libcc2rs::ReturnGuard::new({
            let __object = __return.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.offset(0)));
            }
        });
        {
            std_basic_string_char__Tr__std_allocator_char__::reserve_44(
                LvalueRef::bind((string).clone()),
                (a_n).wrapping_add(b_n),
            )
        };
        {
            std_basic_string_char__Tr__std_allocator_char__::append_56(
                LvalueRef::bind((string).clone()),
                (a).clone(),
                a_n,
            )
        };
        {
            std_basic_string_char__Tr__std_allocator_char__::append_56(
                LvalueRef::bind((string).clone()),
                (b).clone(),
                b_n,
            )
        };
        _returned_string.release();
        return;
    }
    fn __data(this: LvalueRef<Self>) -> Ptr<i8> {
        let this = this.as_pointer();
        return if !(field!(this, data_).cloned()).is_null() {
            field!(this, data_).cloned()
        } else {
            field_ptr!(this, empty_)
        };
    }
    fn __check(this: LvalueRef<Const<Self>>, mut pos: usize, mut what: Ptr<i8>) {
        let this = this.const_cast();
        if pos > field!(this, size_).read() {
            std::process::abort();
        }
    }
    fn __limit(this: LvalueRef<Const<Self>>, mut pos: usize, mut n: usize) -> usize {
        let this = this.const_cast();
        return if n < (field!(this, size_).read()).wrapping_sub(pos) {
            n
        } else {
            (field!(this, size_).read()).wrapping_sub(pos)
        };
    }
    fn __set_size(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        field!(this, size_).write(n);
        if !(field!(this, data_).cloned()).is_null() {
            elem!(field!(this, data_).cloned(), n).write(0_i8);
        }
    }
    fn __release(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, data_).write(Ptr::<i8>::null());
        field!(this, size_).write(0_usize);
        field!(this, capacity_).write(0_usize);
    }
    fn __allocate(this: LvalueRef<Self>, mut n: usize) -> Ptr<i8> {
        let this = this.as_pointer();
        {
            return Ptr::alloc_array(
                (0..(n).wrapping_add(1_usize))
                    .map(|_| 0_i8)
                    .collect::<Box<[i8]>>(),
            );
        }
        panic!("ub: non-void function does not return a value")
    }
    fn __deallocate(this: LvalueRef<Self>, mut allocated: Ptr<i8>, mut n: usize) {
        let this = this.as_pointer();
        {
            allocated.delete();
        }
    }
    fn __next_capacity(this: LvalueRef<Const<Self>>, mut n: usize) -> usize {
        let this = this.const_cast();
        if n > ({
            std_basic_string_char__Tr__std_allocator_char__::max_size(LvalueRef::bind(this.clone()))
        }) {
            std::process::abort();
        }
        return if (n
            < (2_usize).wrapping_mul({
                std_basic_string_char__Tr__std_allocator_char__::capacity(LvalueRef::bind(
                    this.clone(),
                ))
            }))
            && (n > (anon_17___local as usize))
        {
            (2_usize).wrapping_mul({
                std_basic_string_char__Tr__std_allocator_char__::capacity(LvalueRef::bind(
                    this.clone(),
                ))
            })
        } else {
            n
        };
    }
    fn __grow(this: LvalueRef<Self>, mut n: usize) -> Ptr<i8> {
        let this = this.as_pointer();
        let mut capacity: usize = {
            std_basic_string_char__Tr__std_allocator_char__::__next_capacity(
                LvalueRef::bind(this.clone()),
                n,
            )
        };
        let mut grown: Ptr<i8> = {
            std_basic_string_char__Tr__std_allocator_char__::__allocate(
                LvalueRef::bind(this.clone()),
                capacity,
            )
        };
        {
            std_basic_string_char__Tr__std_allocator_char__::__copy(
                (grown).clone(),
                field!(this, data_).cloned(),
                field!(this, size_).read(),
            )
        };
        field!(this, capacity_).write(capacity);
        let mut old: Ptr<i8> = field!(this, data_).cloned();
        field!(this, data_).write((grown).clone());
        return old;
    }
    fn __reallocate(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        let mut moved: Ptr<i8> = {
            std_basic_string_char__Tr__std_allocator_char__::__allocate(
                LvalueRef::bind(this.clone()),
                n,
            )
        };
        {
            std_basic_string_char__Tr__std_allocator_char__::__copy(
                (moved).clone(),
                field!(this, data_).cloned(),
                field!(this, size_).read(),
            )
        };
        {
            std_basic_string_char__Tr__std_allocator_char__::__deallocate(
                LvalueRef::bind(this.clone()),
                field!(this, data_).cloned(),
                field!(this, capacity_).read(),
            )
        };
        field!(this, data_).write((moved).clone());
        field!(this, capacity_).write(n);
    }
    fn __has_at(
        this: LvalueRef<Const<Self>>,
        mut pos: usize,
        mut chars: Ptr<i8>,
        mut n: usize,
    ) -> bool {
        let this = this.const_cast();
        {
            let mut i: usize = 0_usize;
            'loop_: while i < n {
                'for_body: {
                    if !({
                        Tr::eq(
                            elem!(field!(this, data_).cloned(), (pos).wrapping_add(i)).read(),
                            elem!(chars, i).read(),
                        )
                    }) {
                        return false;
                    }
                }
                i.prefix_inc();
            }
        }
        return true;
    }
    pub fn insert_87_char_ptr_0(
        this: LvalueRef<Self>,
        mut position: Ptr<i8>,
        mut c: i8,
    ) -> Ptr<i8> {
        let this = this.as_pointer();
        let mut pos: usize = (((position).clone()
            - ({
                std_basic_string_char__Tr__std_allocator_char__::begin_24(LvalueRef::bind(
                    this.clone(),
                ))
            })) as i64) as usize;
        {
            std_basic_string_char__Tr__std_allocator_char__::insert_86(
                LvalueRef::bind(this.clone()),
                pos,
                1_usize,
                c,
            )
        };
        return ({
            std_basic_string_char__Tr__std_allocator_char__::begin_24(LvalueRef::bind(this.clone()))
        })
        .offset((pos) as isize);
    }
    pub fn erase_94_char_ptr_0(this: LvalueRef<Self>, mut position: Ptr<i8>) -> Ptr<i8> {
        let this = this.as_pointer();
        let mut pos: usize = (((position).clone()
            - ({
                std_basic_string_char__Tr__std_allocator_char__::begin_24(LvalueRef::bind(
                    this.clone(),
                ))
            })) as i64) as usize;
        {
            std_basic_string_char__Tr__std_allocator_char__::erase(
                LvalueRef::bind(this.clone()),
                pos,
                1_usize,
            )
        };
        return ({
            std_basic_string_char__Tr__std_allocator_char__::begin_24(LvalueRef::bind(this.clone()))
        })
        .offset((pos) as isize);
    }
    pub fn replace_104_char_ptr_char_ptr_0_0(
        this: LvalueRef<Self>,
        mut first: Ptr<i8>,
        mut last: Ptr<i8>,
        mut n: usize,
        mut c: i8,
    ) -> LvalueRef<std_basic_string_char__Tr__std_allocator_char__> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            ({
                std_basic_string_char__Tr__std_allocator_char__::replace_100(
                    LvalueRef::bind(this.clone()),
                    (((first).clone()
                        - ({
                            std_basic_string_char__Tr__std_allocator_char__::begin_24(
                                LvalueRef::bind(this.clone()),
                            )
                        })) as i64) as usize,
                    ((last - (first).clone()) as i64) as usize,
                    n,
                    c,
                )
            })
            .as_pointer(),
        );
    }
}
impl Destructible for std_basic_string_char__Tr__std_allocator_char__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_basic_string_char__Tr__std_allocator_char__::__deallocate(
                LvalueRef::bind(this.clone()),
                field!(this, data_).cloned(),
                field!(this, capacity_).read(),
            )
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
    }
}
thread_local!(
    pub static npos_18: Value<usize> = Rc::new(RefCell::new(-1_i32 as usize));
);
pub fn operator_add_19(
    __return: Ptr<std_basic_string_char__std_char_traits_char___Al_char__>,
    a: LvalueRef<Const<std_basic_string_char__std_char_traits_char___Al_char__>>,
    mut b: Ptr<i8>,
) {
    let a = a.const_cast();
    {
        std_basic_string_char__std_char_traits_char___Al_char__::__concat(
            __return.clone(),
            {
                std_basic_string_char__std_char_traits_char___Al_char__::data_113(LvalueRef::bind(
                    (a).clone(),
                ))
            },
            field!(a, size_).read(),
            (b).clone(),
            { std_basic_string_char__std_char_traits_char___Al_char__::__length((b).clone()) },
        )
    };
    return;
}
pub fn operator_shl_20(
    os: LvalueRef<Stream>,
    s: LvalueRef<Const<std_basic_string_char__std_char_traits_char___Al_char__>>,
) -> LvalueRef<Stream> {
    let os = os.as_pointer();
    let s = s.const_cast();
    return LvalueRef ::bind ( (  { operator_shl_5 ( LvalueRef ::bind ( (os ).clone() ) ,   { std_basic_string_char__std_char_traits_char___Al_char__::to_std_basic_string_view_char__std_char_traits_char__ ( LvalueRef::bind((s ).clone()) , ) }   , ) }   ).as_pointer() ) ;
}
pub fn operator_shr_21(
    is: LvalueRef<Stream>,
    s: LvalueRef<std_basic_string_char__std_char_traits_char___Al_char__>,
) -> LvalueRef<Stream> {
    let is = is.as_pointer();
    let s = s.as_pointer();
    {
        let read: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_read = DestroyGuard::new(&read);
        {
            is.with_mut(|__v: &mut Stream| __v.extract_string(&mut (*read.borrow_mut())));
        };
        {
            std_basic_string_char__std_char_traits_char___Al_char__::assign_74(
                LvalueRef::bind((s).clone()),
                read.decay(),
                { (*read.borrow()).len() - 1 },
            )
        };
    }
    return LvalueRef::bind((is).clone());
}
pub fn getline_22(
    is: LvalueRef<Stream>,
    s: LvalueRef<std_basic_string_char__std_char_traits_char___Al_char__>,
    mut delimiter: i8,
) -> LvalueRef<Stream> {
    let is = is.as_pointer();
    let s = s.as_pointer();
    {
        let read: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_read = DestroyGuard::new(&read);
        {
            is.with_mut(|__v: &mut Stream| {
                __v.get_line(&mut (*read.borrow_mut()), (delimiter) as u8)
            });
        };
        {
            std_basic_string_char__std_char_traits_char___Al_char__::assign_74(
                LvalueRef::bind((s).clone()),
                read.decay(),
                { (*read.borrow()).len() - 1 },
            )
        };
    }
    return LvalueRef::bind((is).clone());
}
pub type anon_23 = usize;
pub const anon_23___local: anon_23 = 15;
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(32)]
pub struct std_basic_string_char__std_char_traits_char___Al_char__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<i8>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    capacity_: usize,
    #[offset(24)]
    empty_: i8,
    #[offset(25)]
    #[byte_size(1)]
    allocator_: Al_char_,
}
impl std_basic_string_char__std_char_traits_char___Al_char__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, allocator: LvalueRef<Const<Al_char_>>) {
        let allocator = allocator.const_cast();
        field!(this, data_).write(Ptr::<i8>::null());
        field!(this, size_).write(0_usize);
        field!(this, capacity_).write(0_usize);
        field!(this, empty_).write(0_i8);
        field!(this, allocator_).write(allocator.read());
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        other: RvalueRef<std_basic_string_char__std_char_traits_char___Al_char__>,
    ) {
        let other = other.as_pointer();
        field!(this, data_).write(field!(other, data_).cloned());
        field!(this, size_).write(field!(other, size_).read());
        field!(this, capacity_).write(field!(other, capacity_).read());
        field!(this, empty_).write(0_i8);
        field!(this, allocator_).write(field!(other, allocator_).read());
        {
            std_basic_string_char__std_char_traits_char___Al_char__::__release(LvalueRef::bind(
                (other).clone(),
            ))
        };
    }
    pub fn constructor_10(
        this: Ptr<Self>,
        mut chars: Ptr<i8>,
        allocator: LvalueRef<Const<Al_char_>>,
    ) {
        let allocator = allocator.const_cast();
        std_basic_string_char__std_char_traits_char___Al_char__::constructor_2(
            this.clone(),
            LvalueRef::bind((allocator).clone()),
        );
        {
            std_basic_string_char__std_char_traits_char___Al_char__::append_56(
                LvalueRef::bind(this.clone()),
                (chars).clone(),
                {
                    std_basic_string_char__std_char_traits_char___Al_char__::__length(
                        (chars).clone(),
                    )
                },
            )
        };
    }
    pub fn to_std_basic_string_view_char__std_char_traits_char__(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char__std_char_traits_char__ {
        let this = this.const_cast();
        return {
            let __v: Value<std_basic_string_view_char__std_char_traits_char__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_basic_string_view_char__std_char_traits_char__::constructor_3(
                __v.as_pointer(),
                {
                    std_basic_string_char__std_char_traits_char___Al_char__::data_113(
                        LvalueRef::bind(this.clone()),
                    )
                },
                field!(this, size_).read(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn max_size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return (((18446744073709551615 as usize).wrapping_div(2_usize) as u64)
            .wrapping_div(::std::mem::size_of::<i8>() as u64) as u64)
            .wrapping_sub(1_u64) as usize;
    }
    pub fn capacity(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return if field!(this, capacity_).read() > (anon_23___local as usize) {
            field!(this, capacity_).read()
        } else {
            anon_23___local as usize
        };
    }
    pub fn reserve_44(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        if n > field!(this, capacity_).read() {
            {
                std_basic_string_char__std_char_traits_char___Al_char__::__reallocate(
                    LvalueRef::bind(this.clone()),
                    n,
                )
            };
        }
    }
    pub fn append_56(
        this: LvalueRef<Self>,
        mut chars: Ptr<i8>,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_char__std_char_traits_char___Al_char__> {
        let this = this.as_pointer();
        if n > (field!(this, capacity_).read()).wrapping_sub(field!(this, size_).read()) {
            let mut old_capacity: usize = field!(this, capacity_).read();
            let mut old: Ptr<i8> = {
                std_basic_string_char__std_char_traits_char___Al_char__::__grow(
                    LvalueRef::bind(this.clone()),
                    (field!(this, size_).read()).wrapping_add(n),
                )
            };
            {
                std_basic_string_char__std_char_traits_char___Al_char__::__copy(
                    field!(this, data_)
                        .cloned()
                        .offset((field!(this, size_).read()) as isize),
                    (chars).clone(),
                    n,
                )
            };
            {
                std_basic_string_char__std_char_traits_char___Al_char__::__deallocate(
                    LvalueRef::bind(this.clone()),
                    (old).clone(),
                    old_capacity,
                )
            };
        } else {
            {
                std_basic_string_char__std_char_traits_char___Al_char__::__copy(
                    field!(this, data_)
                        .cloned()
                        .offset((field!(this, size_).read()) as isize),
                    (chars).clone(),
                    n,
                )
            };
        }
        if n != 0_usize {
            {
                std_basic_string_char__std_char_traits_char___Al_char__::__set_size(
                    LvalueRef::bind(this.clone()),
                    (field!(this, size_).read()).wrapping_add(n),
                )
            };
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn assign_74(
        this: LvalueRef<Self>,
        mut chars: Ptr<i8>,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_char__std_char_traits_char___Al_char__> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            ({
                std_basic_string_char__std_char_traits_char___Al_char__::replace_96(
                    LvalueRef::bind(this.clone()),
                    0_usize,
                    field!(this, size_).read(),
                    chars,
                    n,
                )
            })
            .as_pointer(),
        );
    }
    pub fn erase(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_char__std_char_traits_char___Al_char__> {
        let this = this.as_pointer();
        {
            std_basic_string_char__std_char_traits_char___Al_char__::__check(
                LvalueRef::bind(this.clone()),
                pos,
                Ptr::<i8>::from_string_literal(b"basic_string::erase"),
            )
        };
        n = {
            std_basic_string_char__std_char_traits_char___Al_char__::__limit(
                LvalueRef::bind(this.clone()),
                pos,
                n,
            )
        };
        if n != 0_usize {
            {
                std_basic_string_char__std_char_traits_char___Al_char__::__copy(
                    field!(this, data_).cloned().offset((pos) as isize),
                    field!(this, data_)
                        .cloned()
                        .offset((pos) as isize)
                        .offset((n) as isize),
                    ((field!(this, size_).read()).wrapping_sub(pos)).wrapping_sub(n),
                )
            };
            {
                std_basic_string_char__std_char_traits_char___Al_char__::__set_size(
                    LvalueRef::bind(this.clone()),
                    (field!(this, size_).read()).wrapping_sub(n),
                )
            };
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn replace_96(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
        mut chars: Ptr<i8>,
        mut chars_n: usize,
    ) -> LvalueRef<std_basic_string_char__std_char_traits_char___Al_char__> {
        let this = this.as_pointer();
        {
            std_basic_string_char__std_char_traits_char___Al_char__::__check(
                LvalueRef::bind(this.clone()),
                pos,
                Ptr::<i8>::from_string_literal(b"basic_string::replace"),
            )
        };
        n = {
            std_basic_string_char__std_char_traits_char___Al_char__::__limit(
                LvalueRef::bind(this.clone()),
                pos,
                n,
            )
        };
        if chars_n == 0_usize {
            return LvalueRef::bind(
                ({
                    std_basic_string_char__std_char_traits_char___Al_char__::erase(
                        LvalueRef::bind(this.clone()),
                        pos,
                        n,
                    )
                })
                .as_pointer(),
            );
        }
        let mut size: usize = ((field!(this, size_).read()).wrapping_sub(n)).wrapping_add(chars_n);
        let mut capacity: usize = if size > field!(this, capacity_).read() {
            {
                std_basic_string_char__std_char_traits_char___Al_char__::__next_capacity(
                    LvalueRef::bind(this.clone()),
                    size,
                )
            }
        } else {
            field!(this, capacity_).read()
        };
        let mut replaced: Ptr<i8> = {
            std_basic_string_char__std_char_traits_char___Al_char__::__allocate(
                LvalueRef::bind(this.clone()),
                capacity,
            )
        };
        {
            std_basic_string_char__std_char_traits_char___Al_char__::__copy(
                (replaced).clone(),
                {
                    std_basic_string_char__std_char_traits_char___Al_char__::data_114(
                        LvalueRef::bind(this.clone()),
                    )
                },
                pos,
            )
        };
        {
            std_basic_string_char__std_char_traits_char___Al_char__::__copy(
                replaced.offset((pos) as isize),
                (chars).clone(),
                chars_n,
            )
        };
        {
            std_basic_string_char__std_char_traits_char___Al_char__::__copy(
                replaced.offset((pos) as isize).offset((chars_n) as isize),
                ({
                    std_basic_string_char__std_char_traits_char___Al_char__::data_114(
                        LvalueRef::bind(this.clone()),
                    )
                })
                .offset((pos) as isize)
                .offset((n) as isize),
                ((field!(this, size_).read()).wrapping_sub(pos)).wrapping_sub(n),
            )
        };
        {
            std_basic_string_char__std_char_traits_char___Al_char__::__deallocate(
                LvalueRef::bind(this.clone()),
                field!(this, data_).cloned(),
                field!(this, capacity_).read(),
            )
        };
        field!(this, capacity_).write(capacity);
        field!(this, data_).write((replaced).clone());
        {
            std_basic_string_char__std_char_traits_char___Al_char__::__set_size(
                LvalueRef::bind(this.clone()),
                size,
            )
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn data_113(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return if !(field!(this, data_).cloned()).is_null() {
            field!(this, data_).cloned()
        } else {
            field_ptr!(this, empty_)
        };
    }
    pub fn data_114(this: LvalueRef<Self>) -> Ptr<i8> {
        let this = this.as_pointer();
        return {
            std_basic_string_char__std_char_traits_char___Al_char__::__data(LvalueRef::bind(
                this.clone(),
            ))
        };
    }
    fn __length(mut chars: Ptr<i8>) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_14: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !({
                temporary!(__tmp_14 = Rc::new(RefCell::new(0_i8)));
                char_traits_eq_24(
                    LvalueRef::bind(chars.offset((n) as isize)),
                    LvalueRef::bind(__tmp_14.as_pointer()),
                )
            })
        } {
            n.prefix_inc();
        }
        return n;
    }
    fn __copy(mut to: Ptr<i8>, mut from: Ptr<i8>, mut n: usize) {
        {
            let mut i: usize = 0_usize;
            'loop_: while i < n {
                'for_body: {
                    elem!(to, i).write(elem!(from, i).read());
                }
                i.prefix_inc();
            }
        }
    }
    fn __concat(
        __return: Ptr<std_basic_string_char__std_char_traits_char___Al_char__>,
        mut a: Ptr<i8>,
        mut a_n: usize,
        mut b: Ptr<i8>,
        mut b_n: usize,
    ) {
        let string: Ptr<std_basic_string_char__std_char_traits_char___Al_char__> = __return.clone();
        __return.write(<std_basic_string_char__std_char_traits_char___Al_char__>::default());
        let _returned_string = ::libcc2rs::ReturnGuard::new({
            let __object = __return.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__object.offset(0)));
            }
        });
        {
            std_basic_string_char__std_char_traits_char___Al_char__::reserve_44(
                LvalueRef::bind((string).clone()),
                (a_n).wrapping_add(b_n),
            )
        };
        {
            std_basic_string_char__std_char_traits_char___Al_char__::append_56(
                LvalueRef::bind((string).clone()),
                (a).clone(),
                a_n,
            )
        };
        {
            std_basic_string_char__std_char_traits_char___Al_char__::append_56(
                LvalueRef::bind((string).clone()),
                (b).clone(),
                b_n,
            )
        };
        _returned_string.release();
        return;
    }
    fn __data(this: LvalueRef<Self>) -> Ptr<i8> {
        let this = this.as_pointer();
        return if !(field!(this, data_).cloned()).is_null() {
            field!(this, data_).cloned()
        } else {
            field_ptr!(this, empty_)
        };
    }
    fn __check(this: LvalueRef<Const<Self>>, mut pos: usize, mut what: Ptr<i8>) {
        let this = this.const_cast();
        if pos > field!(this, size_).read() {
            std::process::abort();
        }
    }
    fn __limit(this: LvalueRef<Const<Self>>, mut pos: usize, mut n: usize) -> usize {
        let this = this.const_cast();
        return if n < (field!(this, size_).read()).wrapping_sub(pos) {
            n
        } else {
            (field!(this, size_).read()).wrapping_sub(pos)
        };
    }
    fn __set_size(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        field!(this, size_).write(n);
        if !(field!(this, data_).cloned()).is_null() {
            elem!(field!(this, data_).cloned(), n).write(0_i8);
        }
    }
    fn __release(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, data_).write(Ptr::<i8>::null());
        field!(this, size_).write(0_usize);
        field!(this, capacity_).write(0_usize);
    }
    fn __allocate(this: LvalueRef<Self>, mut n: usize) -> Ptr<i8> {
        let this = this.as_pointer();
        {
            let mut allocated: Ptr<i8> = {
                allocator_traits_allocate_25(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    (n).wrapping_add(1_usize),
                )
            };
            {
                let mut i: usize = 0_usize;
                'loop_: while i <= n {
                    'for_body: {
                        {
                            allocator_traits_construct_26(
                                LvalueRef::bind(field_ptr!(this, allocator_)),
                                allocated.offset((i) as isize),
                            )
                        };
                    }
                    i.prefix_inc();
                }
            }
            return allocated;
        }
        panic!("ub: non-void function does not return a value")
    }
    fn __deallocate(this: LvalueRef<Self>, mut allocated: Ptr<i8>, mut n: usize) {
        let this = this.as_pointer();
        {
            if !((allocated).is_null()) {
                {
                    allocator_traits_deallocate_27(
                        LvalueRef::bind(field_ptr!(this, allocator_)),
                        (allocated).clone(),
                        (n).wrapping_add(1_usize),
                    )
                };
            }
        }
    }
    fn __next_capacity(this: LvalueRef<Const<Self>>, mut n: usize) -> usize {
        let this = this.const_cast();
        if n > ({
            std_basic_string_char__std_char_traits_char___Al_char__::max_size(LvalueRef::bind(
                this.clone(),
            ))
        }) {
            std::process::abort();
        }
        return if (n
            < (2_usize).wrapping_mul({
                std_basic_string_char__std_char_traits_char___Al_char__::capacity(LvalueRef::bind(
                    this.clone(),
                ))
            }))
            && (n > (anon_23___local as usize))
        {
            (2_usize).wrapping_mul({
                std_basic_string_char__std_char_traits_char___Al_char__::capacity(LvalueRef::bind(
                    this.clone(),
                ))
            })
        } else {
            n
        };
    }
    fn __grow(this: LvalueRef<Self>, mut n: usize) -> Ptr<i8> {
        let this = this.as_pointer();
        let mut capacity: usize = {
            std_basic_string_char__std_char_traits_char___Al_char__::__next_capacity(
                LvalueRef::bind(this.clone()),
                n,
            )
        };
        let mut grown: Ptr<i8> = {
            std_basic_string_char__std_char_traits_char___Al_char__::__allocate(
                LvalueRef::bind(this.clone()),
                capacity,
            )
        };
        {
            std_basic_string_char__std_char_traits_char___Al_char__::__copy(
                (grown).clone(),
                field!(this, data_).cloned(),
                field!(this, size_).read(),
            )
        };
        field!(this, capacity_).write(capacity);
        let mut old: Ptr<i8> = field!(this, data_).cloned();
        field!(this, data_).write((grown).clone());
        return old;
    }
    fn __reallocate(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        let mut moved: Ptr<i8> = {
            std_basic_string_char__std_char_traits_char___Al_char__::__allocate(
                LvalueRef::bind(this.clone()),
                n,
            )
        };
        {
            std_basic_string_char__std_char_traits_char___Al_char__::__copy(
                (moved).clone(),
                field!(this, data_).cloned(),
                field!(this, size_).read(),
            )
        };
        {
            std_basic_string_char__std_char_traits_char___Al_char__::__deallocate(
                LvalueRef::bind(this.clone()),
                field!(this, data_).cloned(),
                field!(this, capacity_).read(),
            )
        };
        field!(this, data_).write((moved).clone());
        field!(this, capacity_).write(n);
    }
}
impl Destructible for std_basic_string_char__std_char_traits_char___Al_char__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_basic_string_char__std_char_traits_char___Al_char__::__deallocate(
                LvalueRef::bind(this.clone()),
                field!(this, data_).cloned(),
                field!(this, capacity_).read(),
            )
        };
    }
}
impl Default for std_basic_string_char__std_char_traits_char___Al_char__ {
    fn default() -> Self {
        {
            std_basic_string_char__std_char_traits_char___Al_char__ {
                data_: Ptr::<i8>::null(),
                size_: 0_usize,
                capacity_: 0_usize,
                empty_: 0_i8,
                allocator_: <Al_char_>::default(),
            }
        }
    }
}
thread_local!(
    pub static npos_28: Value<usize> = Rc::new(RefCell::new(-1_i32 as usize));
);
pub type anon_29 = usize;
pub const anon_29___local: anon_29 = 7;
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(32)]
pub struct std_basic_string_short__std_char_traits_short___std_allocator_short__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<i16>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    capacity_: usize,
    #[offset(24)]
    empty_: i16,
    #[offset(26)]
    #[byte_size(1)]
    allocator_: CxxAllocator<i16>,
}
impl std_basic_string_short__std_char_traits_short___std_allocator_short__ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, data_).write(Ptr::<i16>::null());
        field!(this, size_).write(0_usize);
        field!(this, capacity_).write(0_usize);
        field!(this, empty_).write(0_i16);
        field!(this, allocator_).write(CxxAllocator::zero_init());
    }
    pub fn begin_24(this: LvalueRef<Self>) -> Ptr<i16> {
        let this = this.as_pointer();
        return {
            std_basic_string_short__std_char_traits_short___std_allocator_short__::__data(
                LvalueRef::bind(this.clone()),
            )
        };
    }
    pub fn end_26(this: LvalueRef<Self>) -> Ptr<i16> {
        let this = this.as_pointer();
        return ({
            std_basic_string_short__std_char_traits_short___std_allocator_short__::__data(
                LvalueRef::bind(this.clone()),
            )
        })
        .offset((field!(this, size_).read()) as isize);
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return field!(this, size_).read();
    }
    pub fn max_size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return (((18446744073709551615 as usize).wrapping_div(2_usize) as u64)
            .wrapping_div(::std::mem::size_of::<i16>() as u64) as u64)
            .wrapping_sub(1_u64) as usize;
    }
    pub fn capacity(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return if field!(this, capacity_).read() > (anon_29___local as usize) {
            field!(this, capacity_).read()
        } else {
            anon_29___local as usize
        };
    }
    pub fn append_56(
        this: LvalueRef<Self>,
        mut chars: Ptr<i16>,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_short__std_char_traits_short___std_allocator_short__> {
        let this = this.as_pointer();
        if n > (field!(this, capacity_).read()).wrapping_sub(field!(this, size_).read()) {
            let mut old_capacity: usize = field!(this, capacity_).read();
            let mut old: Ptr<i16> = {
                std_basic_string_short__std_char_traits_short___std_allocator_short__::__grow(
                    LvalueRef::bind(this.clone()),
                    (field!(this, size_).read()).wrapping_add(n),
                )
            };
            {
                std_basic_string_short__std_char_traits_short___std_allocator_short__::__copy(
                    field!(this, data_)
                        .cloned()
                        .offset((field!(this, size_).read()) as isize),
                    (chars).clone(),
                    n,
                )
            };
            {
                std_basic_string_short__std_char_traits_short___std_allocator_short__::__deallocate(
                    LvalueRef::bind(this.clone()),
                    (old).clone(),
                    old_capacity,
                )
            };
        } else {
            {
                std_basic_string_short__std_char_traits_short___std_allocator_short__::__copy(
                    field!(this, data_)
                        .cloned()
                        .offset((field!(this, size_).read()) as isize),
                    (chars).clone(),
                    n,
                )
            };
        }
        if n != 0_usize {
            {
                std_basic_string_short__std_char_traits_short___std_allocator_short__::__set_size(
                    LvalueRef::bind(this.clone()),
                    (field!(this, size_).read()).wrapping_add(n),
                )
            };
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn append_58(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<std_basic_string_short__std_char_traits_short___std_allocator_short__>,
        >,
    ) -> LvalueRef<std_basic_string_short__std_char_traits_short___std_allocator_short__> {
        let this = this.as_pointer();
        let other = other.const_cast();
        return LvalueRef ::bind ( (  { std_basic_string_short__std_char_traits_short___std_allocator_short__::append_56 ( LvalueRef::bind(this.clone()) ,   { std_basic_string_short__std_char_traits_short___std_allocator_short__::data_113 ( LvalueRef::bind((other ).clone()) , ) }   , field!(other, size_).read() , ) }   ).as_pointer() ) ;
    }
    pub fn append_60(
        this: LvalueRef<Self>,
        mut n: usize,
        mut c: i16,
    ) -> LvalueRef<std_basic_string_short__std_char_traits_short___std_allocator_short__> {
        let this = this.as_pointer();
        if n > (field!(this, capacity_).read()).wrapping_sub(field!(this, size_).read()) {
            {
                std_basic_string_short__std_char_traits_short___std_allocator_short__::__reallocate(
                    LvalueRef::bind(this.clone()),
                    {
                        std_basic_string_short__std_char_traits_short___std_allocator_short__::__next_capacity ( LvalueRef::bind(this.clone()) , ( field!(this , size_).read() ) . wrapping_add ( n ) , )
                    },
                )
            };
        }
        {
            let mut i: usize = 0_usize;
            'loop_: while i < n {
                'for_body: {
                    elem!(
                        field!(this, data_).cloned(),
                        (field!(this, size_).read()).wrapping_add(i)
                    )
                    .write(c);
                }
                i.prefix_inc();
            }
        }
        if n != 0_usize {
            {
                std_basic_string_short__std_char_traits_short___std_allocator_short__::__set_size(
                    LvalueRef::bind(this.clone()),
                    (field!(this, size_).read()).wrapping_add(n),
                )
            };
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_add_assign_65(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<std_basic_string_short__std_char_traits_short___std_allocator_short__>,
        >,
    ) -> LvalueRef<std_basic_string_short__std_char_traits_short___std_allocator_short__> {
        let this = this.as_pointer();
        let other = other.const_cast();
        return LvalueRef::bind(
            ({
                std_basic_string_short__std_char_traits_short___std_allocator_short__::append_58(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((other).clone()),
                )
            })
            .as_pointer(),
        );
    }
    pub fn push_back(this: LvalueRef<Self>, mut c: i16) {
        let this = this.as_pointer();
        {
            std_basic_string_short__std_char_traits_short___std_allocator_short__::append_60(
                LvalueRef::bind(this.clone()),
                1_usize,
                c,
            )
        };
    }
    pub fn data_113(this: LvalueRef<Const<Self>>) -> Ptr<i16> {
        let this = this.const_cast();
        return if !(field!(this, data_).cloned()).is_null() {
            field!(this, data_).cloned()
        } else {
            field_ptr!(this, empty_)
        };
    }
    fn __copy(mut to: Ptr<i16>, mut from: Ptr<i16>, mut n: usize) {
        {
            let mut i: usize = 0_usize;
            'loop_: while i < n {
                'for_body: {
                    elem!(to, i).write(elem!(from, i).read());
                }
                i.prefix_inc();
            }
        }
    }
    fn __data(this: LvalueRef<Self>) -> Ptr<i16> {
        let this = this.as_pointer();
        return if !(field!(this, data_).cloned()).is_null() {
            field!(this, data_).cloned()
        } else {
            field_ptr!(this, empty_)
        };
    }
    fn __set_size(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        field!(this, size_).write(n);
        if !(field!(this, data_).cloned()).is_null() {
            elem!(field!(this, data_).cloned(), n).write(0_i16);
        }
    }
    fn __allocate(this: LvalueRef<Self>, mut n: usize) -> Ptr<i16> {
        let this = this.as_pointer();
        {
            return Ptr::alloc_array(
                (0..(n).wrapping_add(1_usize))
                    .map(|_| 0_i16)
                    .collect::<Box<[i16]>>(),
            );
        }
        panic!("ub: non-void function does not return a value")
    }
    fn __deallocate(this: LvalueRef<Self>, mut allocated: Ptr<i16>, mut n: usize) {
        let this = this.as_pointer();
        {
            allocated.delete();
        }
    }
    fn __next_capacity(this: LvalueRef<Const<Self>>, mut n: usize) -> usize {
        let this = this.const_cast();
        if n > ({
            std_basic_string_short__std_char_traits_short___std_allocator_short__::max_size(
                LvalueRef::bind(this.clone()),
            )
        }) {
            std::process::abort();
        }
        return if (n
            < (2_usize).wrapping_mul({
                std_basic_string_short__std_char_traits_short___std_allocator_short__::capacity(
                    LvalueRef::bind(this.clone()),
                )
            }))
            && (n > (anon_29___local as usize))
        {
            (2_usize).wrapping_mul({
                std_basic_string_short__std_char_traits_short___std_allocator_short__::capacity(
                    LvalueRef::bind(this.clone()),
                )
            })
        } else {
            n
        };
    }
    fn __grow(this: LvalueRef<Self>, mut n: usize) -> Ptr<i16> {
        let this = this.as_pointer();
        let mut capacity: usize = {
            std_basic_string_short__std_char_traits_short___std_allocator_short__::__next_capacity(
                LvalueRef::bind(this.clone()),
                n,
            )
        };
        let mut grown: Ptr<i16> = {
            std_basic_string_short__std_char_traits_short___std_allocator_short__::__allocate(
                LvalueRef::bind(this.clone()),
                capacity,
            )
        };
        {
            std_basic_string_short__std_char_traits_short___std_allocator_short__::__copy(
                (grown).clone(),
                field!(this, data_).cloned(),
                field!(this, size_).read(),
            )
        };
        field!(this, capacity_).write(capacity);
        let mut old: Ptr<i16> = field!(this, data_).cloned();
        field!(this, data_).write((grown).clone());
        return old;
    }
    fn __reallocate(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        let mut moved: Ptr<i16> = {
            std_basic_string_short__std_char_traits_short___std_allocator_short__::__allocate(
                LvalueRef::bind(this.clone()),
                n,
            )
        };
        {
            std_basic_string_short__std_char_traits_short___std_allocator_short__::__copy(
                (moved).clone(),
                field!(this, data_).cloned(),
                field!(this, size_).read(),
            )
        };
        {
            std_basic_string_short__std_char_traits_short___std_allocator_short__::__deallocate(
                LvalueRef::bind(this.clone()),
                field!(this, data_).cloned(),
                field!(this, capacity_).read(),
            )
        };
        field!(this, data_).write((moved).clone());
        field!(this, capacity_).write(n);
    }
}
impl Destructible for std_basic_string_short__std_char_traits_short___std_allocator_short__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_basic_string_short__std_char_traits_short___std_allocator_short__::__deallocate(
                LvalueRef::bind(this.clone()),
                field!(this, data_).cloned(),
                field!(this, capacity_).read(),
            )
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Tr {}
impl Tr {
    pub fn up(mut c: i8) -> i8 {
        return if ((c as i32) >= (('a' as i8) as i32)) && ((c as i32) <= (('z' as i8) as i32)) {
            (c as i32) - 32
        } else {
            c as i32
        } as i8;
    }
    pub fn eq(mut a: i8, mut b: i8) -> bool {
        return (({ Tr::up(a) }) as i32) == (({ Tr::up(b) }) as i32);
    }
    pub fn lt(mut a: i8, mut b: i8) -> bool {
        return (({ Tr::up(a) }) as i32) < (({ Tr::up(b) }) as i32);
    }
    pub fn compare(mut a: Ptr<i8>, mut b: Ptr<i8>, mut n: usize) -> i32 {
        'loop_: while n != 0 {
            'for_body: {
                if { Tr::lt(a.read(), b.read()) } {
                    return -1_i32;
                }
                if { Tr::lt(b.read(), a.read()) } {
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
    pub fn find(mut s: Ptr<i8>, mut n: usize, c: LvalueRef<Const<i8>>) -> Ptr<i8> {
        let c = c.const_cast();
        'loop_: while n != 0 {
            'for_body: {
                if { Tr::eq(s.read(), c.read()) } {
                    return s;
                }
            }
            {
                n.prefix_dec();
                s.prefix_inc()
            };
        }
        return Ptr::<i8>::null();
    }
}
thread_local!(
    pub static count_30: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Al_char_ {}
impl Al_char_ {
    pub fn allocate(this: LvalueRef<Self>, mut n: usize) -> Ptr<i8> {
        let this = this.as_pointer();
        (*count_30.with(Value::clone).borrow_mut()).prefix_inc();
        return {
            temporary!(__tmp_15: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            <CxxAllocator<i8> as Cpp17Allocator>::allocate(
                (temporary!(__tmp_15 = Rc::new(RefCell::new(CxxAllocator::zero_init()))))
                    .bind_lvalue(),
                n,
            )
        };
    }
    pub fn deallocate(this: LvalueRef<Self>, mut p: Ptr<i8>, mut n: usize) {
        let this = this.as_pointer();
        (*count_30.with(Value::clone).borrow_mut()).prefix_dec();
        {
            temporary!(__tmp_16: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            <CxxAllocator<i8> as Cpp17Allocator>::deallocate(
                (temporary!(__tmp_16 = Rc::new(RefCell::new(CxxAllocator::zero_init()))))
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
    object!(a, std_basic_string_char__Tr__std_allocator_char__, |a| {
        temporary!(__tmp_17: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_basic_string_char__Tr__std_allocator_char__::constructor_10(
            a.clone(),
            Ptr::<i8>::from_string_literal(b"Hello"),
            LvalueRef::bind(temporary!(
                __tmp_17 = Rc::new(RefCell::new(CxxAllocator::zero_init()))
            )),
        )
    });
    object!(b, std_basic_string_char__Tr__std_allocator_char__, |b| {
        temporary!(__tmp_18: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_basic_string_char__Tr__std_allocator_char__::constructor_10(
            b.clone(),
            Ptr::<i8>::from_string_literal(b"hELLO"),
            LvalueRef::bind(temporary!(
                __tmp_18 = Rc::new(RefCell::new(CxxAllocator::zero_init()))
            )),
        )
    });
    {
        match (
            match (
                match (
                    {
                        let mut __tmp_22 = {
                            {
                                operator_eq_15(
                                    LvalueRef::bind(a.as_pointer()),
                                    LvalueRef::bind(b.as_pointer()),
                                )
                            }
                        };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_22));
                        libcc2rs::cout()
                    },
                    {
                        {
                            operator_lt_16(
                                LvalueRef::bind(a.as_pointer()),
                                Ptr::<i8>::from_string_literal(b"help"),
                            )
                        }
                    },
                ) {
                    (__tmp_21, mut __tmp_23) => {
                        __tmp_21.with_mut(|__v: &mut Stream| __v.put(__tmp_23));
                        (__tmp_21).clone()
                    }
                },
                {
                    ({
                        std_basic_string_char__Tr__std_allocator_char__::find_123(
                            LvalueRef::bind(a.as_pointer()),
                            Ptr::<i8>::from_string_literal(b"LL"),
                            0_usize,
                        )
                    }) as u64
                },
            ) {
                (__tmp_20, mut __tmp_24) => {
                    __tmp_20.with_mut(|__v: &mut Stream| __v.put(__tmp_24));
                    (__tmp_20).clone()
                }
            },
            {
                ({
                    std_basic_string_char__Tr__std_allocator_char__::find_124(
                        LvalueRef::bind(a.as_pointer()),
                        'O' as i8,
                        0_usize,
                    )
                }) as u64
            },
        ) {
            (__tmp_19, mut __tmp_25) => {
                __tmp_19.with_mut(|__v: &mut Stream| __v.put(__tmp_25));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    {
        std_basic_string_char__Tr__std_allocator_char__::insert_83(
            LvalueRef::bind(a.as_pointer()),
            0_usize,
            Ptr::<i8>::from_string_literal(b"zz"),
        )
    };
    {
        std_basic_string_char__Tr__std_allocator_char__::insert_87_char_ptr_0(
            LvalueRef::bind(a.as_pointer()),
            {
                std_basic_string_char__Tr__std_allocator_char__::begin_24(LvalueRef::bind(
                    a.as_pointer(),
                ))
            },
            'c' as i8,
        )
    };
    {
        std_basic_string_char__Tr__std_allocator_char__::insert_86(
            LvalueRef::bind(a.as_pointer()),
            0_usize,
            1_usize,
            'd' as i8,
        )
    };
    {
        std_basic_string_char__Tr__std_allocator_char__::erase(
            LvalueRef::bind(a.as_pointer()),
            0_usize,
            1_usize,
        )
    };
    {
        std_basic_string_char__Tr__std_allocator_char__::erase_94_char_ptr_0(
            LvalueRef::bind(a.as_pointer()),
            {
                std_basic_string_char__Tr__std_allocator_char__::begin_24(LvalueRef::bind(
                    a.as_pointer(),
                ))
            },
        )
    };
    {
        std_basic_string_char__Tr__std_allocator_char__::replace_97(
            LvalueRef::bind(a.as_pointer()),
            0_usize,
            1_usize,
            Ptr::<i8>::from_string_literal(b"b"),
        )
    };
    {
        std_basic_string_char__Tr__std_allocator_char__::replace_104_char_ptr_char_ptr_0_0(
            LvalueRef::bind(a.as_pointer()),
            {
                std_basic_string_char__Tr__std_allocator_char__::begin_24(LvalueRef::bind(
                    a.as_pointer(),
                ))
            },
            ({
                std_basic_string_char__Tr__std_allocator_char__::begin_24(LvalueRef::bind(
                    a.as_pointer(),
                ))
            })
            .offset((1) as isize),
            2_usize,
            'c' as i8,
        )
    };
    object!(c, std_basic_string_char__Tr__std_allocator_char__, |c| {
        temporary!(__tmp_27: Value<std_basic_string_char__Tr__std_allocator_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_26: Value<std_basic_string_char__Tr__std_allocator_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_26, {
                temporary!(
                    __tmp_27,
                    operator_add_12(
                        __tmp_27.as_pointer(),
                        'c' as i8,
                        LvalueRef::bind(a.as_pointer()),
                    )
                );
                operator_add_13(
                    __tmp_26.as_pointer(),
                    RvalueRef::bind(__tmp_27.as_pointer()),
                    LvalueRef::bind(b.as_pointer()),
                )
            });
            operator_add_14(
                c.clone(),
                RvalueRef::bind(__tmp_26.as_pointer()),
                Ptr::<i8>::from_string_literal(b"d"),
            )
        }
    });
    {
        match (
            {
                {
                    let mut __tmp_29 = {
                        {
                            std_basic_string_char__Tr__std_allocator_char__::c_str(LvalueRef::bind(
                                c.as_pointer(),
                            ))
                        }
                    };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_c_string(&(__tmp_29)));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                    libcc2rs::cout()
                }
            },
            {
                ({
                    std_basic_string_char__Tr__std_allocator_char__::size(LvalueRef::bind(
                        c.as_pointer(),
                    ))
                }) as u64
            },
        ) {
            (__tmp_28, mut __tmp_30) => {
                __tmp_28.with_mut(|__v: &mut Stream| __v.put(__tmp_30));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    {
        object!(
            x,
            std_basic_string_char__std_char_traits_char___Al_char__,
            |x| {
                temporary!(__tmp_31: Value<Al_char_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                std_basic_string_char__std_char_traits_char___Al_char__::constructor_10(
                    x.clone(),
                    Ptr::<i8>::from_string_literal(b"some long string, longer than any buffer"),
                    LvalueRef::bind(temporary!(
                        __tmp_31 = Rc::new(RefCell::new(<Al_char_>::default()))
                    )),
                )
            }
        );
        object!(
            y,
            std_basic_string_char__std_char_traits_char___Al_char__,
            |y| operator_add_19(
                y.clone(),
                LvalueRef::bind(x.as_pointer()),
                Ptr::<i8>::from_string_literal(b"!"),
            )
        );
        match (({
            operator_shl_20(
                LvalueRef::bind(
                    ({
                        operator_shl_20(
                            LvalueRef::bind(libcc2rs::cout()),
                            LvalueRef::bind(x.as_pointer()),
                        )
                    })
                    .as_pointer(),
                ),
                LvalueRef::bind(y.as_pointer()),
            )
        })
        .as_pointer(),)
        {
            (__tmp_32,) => {
                __tmp_32.with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        };
        let in_: Value<Stream> = Rc::new(RefCell::new({
            temporary!(__tmp_33: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            Stream::from_bytes(
                string_bytes(
                    &(*temporary!(
                        __tmp_33 = Rc::new(RefCell::new({
                            let mut __bytes =
                                (Ptr::<i8>::from_string_literal(b"first second,third"))
                                    .to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        }))
                    )
                    .upgrade()
                    .deref()),
                ),
                (Stream::IN) | Stream::IN,
            )
        }));
        let _dtor_in_ = DestroyGuard::new(&in_);
        operator_shr_21(
            LvalueRef::bind(in_.as_pointer()),
            LvalueRef::bind(x.as_pointer()),
        );
        {
            getline_22(
                LvalueRef::bind(in_.as_pointer()),
                LvalueRef::bind(y.as_pointer()),
                ',' as i8,
            )
        };
        match (({
            operator_shl_20(
                LvalueRef::bind(
                    match (({
                        operator_shl_20(
                            LvalueRef::bind(libcc2rs::cout()),
                            LvalueRef::bind(x.as_pointer()),
                        )
                    })
                    .as_pointer(),)
                    {
                        (__tmp_35,) => {
                            __tmp_35.with_mut(|__v: &mut Stream| __v.put('|' as i8));
                            (__tmp_35).clone()
                        }
                    },
                ),
                LvalueRef::bind(y.as_pointer()),
            )
        })
        .as_pointer(),)
        {
            (__tmp_34,) => {
                __tmp_34.with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        };
    }
    {
        {
            let mut __tmp_36 = { count_30.with(|rc| *rc.borrow()) };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_36));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    object!(
        sh,
        std_basic_string_short__std_char_traits_short___std_allocator_short__::constructor_1()
    );
    {
        std_basic_string_short__std_char_traits_short___std_allocator_short__::push_back(
            LvalueRef::bind(sh.as_pointer()),
            3_i16,
        )
    };
    {
        std_basic_string_short__std_char_traits_short___std_allocator_short__::append_60(
            LvalueRef::bind(sh.as_pointer()),
            3_usize,
            4_i16,
        )
    };
    std_basic_string_short__std_char_traits_short___std_allocator_short__::operator_add_assign_65(
        LvalueRef::bind(sh.as_pointer()),
        LvalueRef::bind(sh.as_pointer()),
    );
    {
        let __begin1: Value<Ptr<i16>> = Rc::new(RefCell::new({
            std_basic_string_short__std_char_traits_short___std_allocator_short__::begin_24(
                LvalueRef::bind(sh.as_pointer()),
            )
        }));
        let __end1: Value<Ptr<i16>> = Rc::new(RefCell::new({
            std_basic_string_short__std_char_traits_short___std_allocator_short__::end_26(
                LvalueRef::bind(sh.as_pointer()),
            )
        }));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut v: i16 = (*__begin1.borrow()).read();
            {
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(v));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                }
            };
        }
    }
    {
        {
            let mut __tmp_37 = {
                ({
                    std_basic_string_short__std_char_traits_short___std_allocator_short__::size(
                        LvalueRef::bind(sh.as_pointer()),
                    )
                }) as u64
            };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_37));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    object!(
        w,
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        |w| {
            temporary!(__tmp_38: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_10(w.clone(), Ptr::<i32 >::from_string_literal(&[97 as i32 , 98 as i32 , 99 as i32 , 0 as i32 , ] ) , LvalueRef::bind(temporary!(__tmp_38 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) ))
        }
    );
    {
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::insert_87_wchar_t_ptr_0 ( LvalueRef::bind(w .as_pointer() ) ,   { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_24 ( LvalueRef::bind(w .as_pointer() ) , ) }   ,   99 as i32   , )
    };
    {
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::insert_86(
            LvalueRef::bind(w.as_pointer()),
            0_usize,
            2_usize,
            100 as i32,
        )
    };
    object!(
        w2,
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        |w2| ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::substr(
                LvalueRef::bind(w.as_pointer()),
                w2.clone(),
                1_usize,
                18446744073709551615 as usize,
            )
        })
    );
    {
        temporary!(__tmp_44: Value<std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                match (
                    {
                        let mut __tmp_41 = {
                            ({
                                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::size ( LvalueRef::bind(w2 .as_pointer() ) , )
                            }) as u64
                        };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_41));
                        libcc2rs::cout()
                    },
                    {
                        {
                            operator_eq_7(
                                LvalueRef::bind(w2.as_pointer()),
                                Ptr::<i32>::from_string_literal(&[
                                    100 as i32, 99 as i32, 97 as i32, 98 as i32, 99 as i32,
                                    0 as i32,
                                ]),
                            )
                        }
                    },
                ) {
                    (__tmp_40, mut __tmp_42) => {
                        __tmp_40.with_mut(|__v: &mut Stream| __v.put(__tmp_42));
                        (__tmp_40).clone()
                    }
                },
                {
                    (   { std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ :: operator_call_1_class_std_basic_string_char_ ( LvalueRef::bind(temporary!(__tmp_44 = Rc::new(RefCell::new(<std_hash_std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t___ >::default() )))) , LvalueRef ::bind ( w .as_pointer() ) , ) }   ) . wrapping_rem ( 7_usize ) as u64
                },
            ) {
                (__tmp_39, mut __tmp_43) => {
                    __tmp_39.with_mut(|__v: &mut Stream| __v.put(__tmp_43));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
    0
}
pub fn allocator_traits_allocate_25(allocator: LvalueRef<Al_char_>, mut size: usize) -> Ptr<i8> {
    let allocator = allocator.as_pointer();
    return { Al_char_::allocate(LvalueRef::bind((allocator).clone()), size) };
}
pub fn allocator_traits_deallocate_27(
    allocator: LvalueRef<Al_char_>,
    mut pointer: Ptr<i8>,
    mut size: usize,
) {
    let allocator = allocator.as_pointer();
    {
        Al_char_::deallocate(
            LvalueRef::bind((allocator).clone()),
            (pointer).clone(),
            size,
        )
    };
}
pub fn __allocator_construct_31(mut _a0: i64, _a1: LvalueRef<Al_char_>, mut object: Ptr<i8>) {
    let _a1 = _a1.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<i8>();
        (__p.clone()).write(0_i8);
        __p
    };
}
pub fn allocator_traits_construct_26(allocator: LvalueRef<Al_char_>, mut object: Ptr<i8>) {
    let allocator = allocator.as_pointer();
    {
        __allocator_construct_31(
            0_i64,
            LvalueRef::bind((allocator).clone()),
            (object).clone(),
        )
    };
}
pub fn char_traits_eq_9(a: LvalueRef<Const<i32>>, b: LvalueRef<Const<i32>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { a.read() } == { b.read() };
}
pub fn char_traits_eq_24(a: LvalueRef<Const<i8>>, b: LvalueRef<Const<i8>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { (a.read()) as i32 } == { (b.read()) as i32 };
}
pub fn char_traits_lt_10(a: LvalueRef<Const<i32>>, b: LvalueRef<Const<i32>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return { a.read() } < { b.read() };
    }
    panic!("ub: non-void function does not return a value")
}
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
impl CopyAssignable for std_basic_string_char__Tr__std_allocator_char__ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_char__Tr__std_allocator_char__::copy_assign is never defined"
        )
    }
}
impl MoveAssignable for std_basic_string_char__Tr__std_allocator_char__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_char__Tr__std_allocator_char__::move_assign is never defined"
        )
    }
}
impl CopyAssignable for std_basic_string_char__std_char_traits_char___Al_char__ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_char__std_char_traits_char___Al_char__::copy_assign is never defined"
        )
    }
}
impl MoveAssignable for std_basic_string_char__std_char_traits_char___Al_char__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_char__std_char_traits_char___Al_char__::move_assign is never defined"
        )
    }
}
impl CopyAssignable for std_basic_string_short__std_char_traits_short___std_allocator_short__ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_short__std_char_traits_short___std_allocator_short__::copy_assign is never defined"
        )
    }
}
impl MoveAssignable for std_basic_string_short__std_char_traits_short___std_allocator_short__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_short__std_char_traits_short___std_allocator_short__::move_assign is never defined"
        )
    }
}
impl CopyAssignable
    for std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__
{
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::copy_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__
{
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::move_assign is never defined"
        )
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = in_place_index_0.with(|_| ());
    let _ = npos_6.with(|_| ());
    let _ = npos_11.with(|_| ());
    let _ = npos_18.with(|_| ());
    let _ = npos_28.with(|_| ());
    let _ = count_30.with(|_| ());
}
