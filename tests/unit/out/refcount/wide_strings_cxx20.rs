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
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(32)]
pub struct itimerspec {
    #[offset(0)]
    #[byte_size(16)]
    pub it_interval: libcc2rs::Timespec,
    #[offset(16)]
    #[byte_size(16)]
    pub it_value: libcc2rs::Timespec,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct sigval {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl sigval {
    pub fn sival_int(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn sival_ptr(this: Ptr<Self>) -> Ptr<AnyPtr> {
        this.reinterpret_cast()
    }
}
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
pub struct std_reverse_iterator_const_char16_t_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    base_: Ptr<u16>,
}
impl std_reverse_iterator_const_char16_t_ptr_ {}
impl IteratorTraits for std_reverse_iterator_const_char16_t_ptr_ {
    type DifferenceType = isize;
    type ValueType = u16;
    type Pointer = Ptr<u16>;
    type Reference = LvalueRef<Const<u16>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_const_char32_t_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    base_: Ptr<u32>,
}
impl std_reverse_iterator_const_char32_t_ptr_ {}
impl IteratorTraits for std_reverse_iterator_const_char32_t_ptr_ {
    type DifferenceType = isize;
    type ValueType = u32;
    type Pointer = Ptr<u32>;
    type Reference = LvalueRef<Const<u32>>;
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
pub struct std_reverse_iterator_char16_t_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    base_: Ptr<u16>,
}
impl std_reverse_iterator_char16_t_ptr_ {}
impl IteratorTraits for std_reverse_iterator_char16_t_ptr_ {
    type DifferenceType = isize;
    type ValueType = u16;
    type Pointer = Ptr<u16>;
    type Reference = LvalueRef<u16>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_char32_t_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    base_: Ptr<u32>,
}
impl std_reverse_iterator_char32_t_ptr_ {}
impl IteratorTraits for std_reverse_iterator_char32_t_ptr_ {
    type DifferenceType = isize;
    type ValueType = u32;
    type Pointer = Ptr<u32>;
    type Reference = LvalueRef<u32>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_char8_t_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    base_: Ptr<u8>,
}
impl std_reverse_iterator_char8_t_ptr_ {}
impl IteratorTraits for std_reverse_iterator_char8_t_ptr_ {
    type DifferenceType = isize;
    type ValueType = u8;
    type Pointer = Ptr<u8>;
    type Reference = LvalueRef<u8>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_const_char8_t_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    base_: Ptr<u8>,
}
impl std_reverse_iterator_const_char8_t_ptr_ {}
impl IteratorTraits for std_reverse_iterator_const_char8_t_ptr_ {
    type DifferenceType = isize;
    type ValueType = u8;
    type Pointer = Ptr<u8>;
    type Reference = LvalueRef<Const<u8>>;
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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_hash_std_basic_string_char__std_char_traits_char___std_allocator_char___ {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___
{}
impl std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___ {
    pub fn operator_call_1_class_std_basic_string_char_(
        this: LvalueRef<Const<Self>>,
        chars: LvalueRef<
            Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>,
        >,
    ) -> usize {
        let this = this.const_cast();
        let chars = chars.const_cast();
        let self_: Ptr<
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__,
        > = (chars).clone();
        return {
            temporary!(__tmp_0: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            StringHash::hash((&(*temporary!(__tmp_0 = Rc::new(RefCell::new({ let mut __tmp_1 = { ( { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::data_113 ( LvalueRef::bind((self_ ).clone()) , ) } ) .reinterpret_cast::<i8>()  };let mut __tmp_2 = { ( ( ( ( { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::size ( LvalueRef::bind((self_ ).clone()) , ) } ) as u64 ) ) . wrapping_mul ( ( ::std::mem::size_of::<u16>() as u64 ) ) as usize )  }; let mut __v = Vec::with_capacity((__tmp_2 ) + 1); (__tmp_1 ).with_slice((__tmp_2 ), |__s| __v.extend_from_slice(__s)); __v.push(0); __v } ))) .upgrade().deref()) ))
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_hash_std_basic_string_view_char16_t__std_char_traits_char16_t___ {}
impl std_hash_std_basic_string_view_char16_t__std_char_traits_char16_t___ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        chars: LvalueRef<Const<std_basic_string_view_char16_t__std_char_traits_char16_t__>>,
    ) -> usize {
        let this = this.const_cast();
        let chars = chars.const_cast();
        return {
            temporary!(__tmp_3: Value<std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_5: Value<CxxAllocator<u16> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_4: Value<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(__tmp_4, std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_9(__tmp_4.as_pointer(), ( { std_basic_string_view_char16_t__std_char_traits_char16_t__::data ( LvalueRef::bind((chars ).clone()) , ) } ) , ( { std_basic_string_view_char16_t__std_char_traits_char16_t__::size ( LvalueRef::bind((chars ).clone()) , ) } ) , LvalueRef::bind(temporary!(__tmp_5 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) )) );
                std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___ :: operator_call_1_class_std_basic_string_char_ ( LvalueRef::bind(temporary!(__tmp_3 = Rc::new(RefCell::new(<std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___ >::default() )))) , LvalueRef ::bind ( __tmp_4.as_pointer() ) , )
            })
        };
    }
}
libcc2rs::shared_static!(
    pub static npos_0: Value<usize> = Rc::new(RefCell::new((-1_i32 as usize)));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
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
    pub fn constructor_4(this: Ptr<Self>, mut chars: Ptr<i32>) {
        field!(this, data_).write((chars).clone());
        field!(this, size_).write(
            ({
                std_basic_string_view_wchar_t__std_char_traits_wchar_t__::__length((chars).clone())
            }),
        );
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return this.with(|__s| __s.size_);
    }
    pub fn data(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return this.with(|__s| __s.data_.clone());
    }
    pub fn substr(
        this: LvalueRef<Const<Self>>,
        mut pos: usize,
        mut n: usize,
    ) -> std_basic_string_view_wchar_t__std_char_traits_wchar_t__ {
        let this = this.const_cast();
        if (pos > this.with(|__s| __s.size_)) {
            std::process::abort();
        }
        return {
            let __v: Value<std_basic_string_view_wchar_t__std_char_traits_wchar_t__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_basic_string_view_wchar_t__std_char_traits_wchar_t__::constructor_3(
                __v.as_pointer(),
                this.with(|__s| __s.data_.clone()).offset((pos) as isize),
                if (n < (this.with(|__s| __s.size_)).wrapping_sub(pos)) {
                    n
                } else {
                    (this.with(|__s| __s.size_)).wrapping_sub(pos)
                },
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn compare_29(
        this: LvalueRef<Const<Self>>,
        mut other: std_basic_string_view_wchar_t__std_char_traits_wchar_t__,
    ) -> i32 {
        let this = this.const_cast();
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < this.with(|__s| __s.size_)) && (i < other.size_) {
                'for_body: {
                    if ({
                        char_traits_lt_1(
                            LvalueRef::bind(
                                this.with(|__s| __s.data_.clone()).offset((i) as isize),
                            ),
                            LvalueRef::bind(other.data_.offset((i) as isize)),
                        )
                    }) {
                        return -1_i32;
                    }
                    if ({
                        char_traits_lt_1(
                            LvalueRef::bind(other.data_.offset((i) as isize)),
                            LvalueRef::bind(
                                this.with(|__s| __s.data_.clone()).offset((i) as isize),
                            ),
                        )
                    }) {
                        return 1;
                    }
                }
                i.prefix_inc();
            }
        }
        return if (this.with(|__s| __s.size_) < other.size_) {
            -1_i32
        } else {
            if (this.with(|__s| __s.size_) > other.size_) {
                1
            } else {
                0
            }
        };
    }
    pub fn starts_with_35(
        this: LvalueRef<Const<Self>>,
        mut other: std_basic_string_view_wchar_t__std_char_traits_wchar_t__,
    ) -> bool {
        let this = this.const_cast();
        return (this.with(|__s| __s.size_) >= other.size_)
            && ({
                std_basic_string_view_wchar_t__std_char_traits_wchar_t__::__has_at(
                    LvalueRef::bind(this.clone()),
                    0_usize,
                    (other).clone(),
                )
            });
    }
    fn __length(mut chars: Ptr<i32>) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_6: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !({
                temporary!(__tmp_6 = Rc::new(RefCell::new(0_i32)));
                char_traits_eq_2(
                    LvalueRef::bind(chars.offset((n) as isize)),
                    LvalueRef::bind(__tmp_6.as_pointer()),
                )
            })
        } {
            n.prefix_inc();
        }
        return n;
    }
    fn __has_at(
        this: LvalueRef<Const<Self>>,
        mut pos: usize,
        mut other: std_basic_string_view_wchar_t__std_char_traits_wchar_t__,
    ) -> bool {
        let this = this.const_cast();
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < other.size_) {
                'for_body: {
                    if !({
                        char_traits_eq_2(
                            LvalueRef::bind(
                                this.with(|__s| __s.data_.clone())
                                    .offset(((pos).wrapping_add(i)) as isize),
                            ),
                            LvalueRef::bind(other.data_.offset((i) as isize)),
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
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_string_view_char16_t__std_char_traits_char16_t__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<u16>,
    #[offset(8)]
    size_: usize,
}
impl std_basic_string_view_char16_t__std_char_traits_char16_t__ {
    pub fn constructor_3(this: Ptr<Self>, mut chars: Ptr<u16>, mut n: usize) {
        field!(this, data_).write((chars).clone());
        field!(this, size_).write(n);
    }
    pub fn constructor_4(this: Ptr<Self>, mut chars: Ptr<u16>) {
        field!(this, data_).write((chars).clone());
        field!(this, size_).write(
            ({
                std_basic_string_view_char16_t__std_char_traits_char16_t__::__length(
                    (chars).clone(),
                )
            }),
        );
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return this.with(|__s| __s.size_);
    }
    pub fn data(this: LvalueRef<Const<Self>>) -> Ptr<u16> {
        let this = this.const_cast();
        return this.with(|__s| __s.data_.clone());
    }
    pub fn compare_29(
        this: LvalueRef<Const<Self>>,
        mut other: std_basic_string_view_char16_t__std_char_traits_char16_t__,
    ) -> i32 {
        let this = this.const_cast();
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < this.with(|__s| __s.size_)) && (i < other.size_) {
                'for_body: {
                    if ({
                        char_traits_lt_4(
                            LvalueRef::bind(
                                this.with(|__s| __s.data_.clone()).offset((i) as isize),
                            ),
                            LvalueRef::bind(other.data_.offset((i) as isize)),
                        )
                    }) {
                        return -1_i32;
                    }
                    if ({
                        char_traits_lt_4(
                            LvalueRef::bind(other.data_.offset((i) as isize)),
                            LvalueRef::bind(
                                this.with(|__s| __s.data_.clone()).offset((i) as isize),
                            ),
                        )
                    }) {
                        return 1;
                    }
                }
                i.prefix_inc();
            }
        }
        return if (this.with(|__s| __s.size_) < other.size_) {
            -1_i32
        } else {
            if (this.with(|__s| __s.size_) > other.size_) {
                1
            } else {
                0
            }
        };
    }
    fn __length(mut chars: Ptr<u16>) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_7: Value<u16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !({
                temporary!(__tmp_7 = Rc::new(RefCell::new(0_u16)));
                char_traits_eq_5(
                    LvalueRef::bind(chars.offset((n) as isize)),
                    LvalueRef::bind(__tmp_7.as_pointer()),
                )
            })
        } {
            n.prefix_inc();
        }
        return n;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_string_view_char32_t__std_char_traits_char32_t__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<u32>,
    #[offset(8)]
    size_: usize,
}
impl std_basic_string_view_char32_t__std_char_traits_char32_t__ {
    pub fn constructor_3(this: Ptr<Self>, mut chars: Ptr<u32>, mut n: usize) {
        field!(this, data_).write((chars).clone());
        field!(this, size_).write(n);
    }
    pub fn compare_29(
        this: LvalueRef<Const<Self>>,
        mut other: std_basic_string_view_char32_t__std_char_traits_char32_t__,
    ) -> i32 {
        let this = this.const_cast();
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < this.with(|__s| __s.size_)) && (i < other.size_) {
                'for_body: {
                    if ({
                        char_traits_lt_7(
                            LvalueRef::bind(
                                this.with(|__s| __s.data_.clone()).offset((i) as isize),
                            ),
                            LvalueRef::bind(other.data_.offset((i) as isize)),
                        )
                    }) {
                        return -1_i32;
                    }
                    if ({
                        char_traits_lt_7(
                            LvalueRef::bind(other.data_.offset((i) as isize)),
                            LvalueRef::bind(
                                this.with(|__s| __s.data_.clone()).offset((i) as isize),
                            ),
                        )
                    }) {
                        return 1;
                    }
                }
                i.prefix_inc();
            }
        }
        return if (this.with(|__s| __s.size_) < other.size_) {
            -1_i32
        } else {
            if (this.with(|__s| __s.size_) > other.size_) {
                1
            } else {
                0
            }
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_string_view_char8_t__std_char_traits_char8_t__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<u8>,
    #[offset(8)]
    size_: usize,
}
impl std_basic_string_view_char8_t__std_char_traits_char8_t__ {
    pub fn constructor_3(this: Ptr<Self>, mut chars: Ptr<u8>, mut n: usize) {
        field!(this, data_).write((chars).clone());
        field!(this, size_).write(n);
    }
    pub fn compare_29(
        this: LvalueRef<Const<Self>>,
        mut other: std_basic_string_view_char8_t__std_char_traits_char8_t__,
    ) -> i32 {
        let this = this.const_cast();
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < this.with(|__s| __s.size_)) && (i < other.size_) {
                'for_body: {
                    if ({
                        char_traits_lt_9(
                            LvalueRef::bind(
                                this.with(|__s| __s.data_.clone()).offset((i) as isize),
                            ),
                            LvalueRef::bind(other.data_.offset((i) as isize)),
                        )
                    }) {
                        return -1_i32;
                    }
                    if ({
                        char_traits_lt_9(
                            LvalueRef::bind(other.data_.offset((i) as isize)),
                            LvalueRef::bind(
                                this.with(|__s| __s.data_.clone()).offset((i) as isize),
                            ),
                        )
                    }) {
                        return 1;
                    }
                }
                i.prefix_inc();
            }
        }
        return if (this.with(|__s| __s.size_) < other.size_) {
            -1_i32
        } else {
            if (this.with(|__s| __s.size_) > other.size_) {
                1
            } else {
                0
            }
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_string_view_char__ci_ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<i8>,
    #[offset(8)]
    size_: usize,
}
impl std_basic_string_view_char__ci_ {
    pub fn constructor_3(this: Ptr<Self>, mut chars: Ptr<i8>, mut n: usize) {
        field!(this, data_).write((chars).clone());
        field!(this, size_).write(n);
    }
    pub fn compare_29(
        this: LvalueRef<Const<Self>>,
        mut other: std_basic_string_view_char__ci_,
    ) -> i32 {
        let this = this.const_cast();
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < this.with(|__s| __s.size_)) && (i < other.size_) {
                'for_body: {
                    if ({
                        ci::lt(
                            (elem!(this.with(|__s| __s.data_.clone()), i).read()),
                            (elem!(other.data_, i).read()),
                        )
                    }) {
                        return -1_i32;
                    }
                    if ({
                        ci::lt(
                            (elem!(other.data_, i).read()),
                            (elem!(this.with(|__s| __s.data_.clone()), i).read()),
                        )
                    }) {
                        return 1;
                    }
                }
                i.prefix_inc();
            }
        }
        return if (this.with(|__s| __s.size_) < other.size_) {
            -1_i32
        } else {
            if (this.with(|__s| __s.size_) > other.size_) {
                1
            } else {
                0
            }
        };
    }
}
pub fn operator_eq_11(
    a: std_basic_string_view_wchar_t__std_char_traits_wchar_t__,
    b: std_basic_string_view_wchar_t__std_char_traits_wchar_t__,
) -> bool {
    let a: Value<std_basic_string_view_wchar_t__std_char_traits_wchar_t__> =
        Rc::new(RefCell::new(a));
    let b: Value<std_basic_string_view_wchar_t__std_char_traits_wchar_t__> =
        Rc::new(RefCell::new(b));
    return (({
        std_basic_string_view_wchar_t__std_char_traits_wchar_t__::size(LvalueRef::bind(
            a.as_pointer(),
        ))
    }) == ({
        std_basic_string_view_wchar_t__std_char_traits_wchar_t__::size(LvalueRef::bind(
            b.as_pointer(),
        ))
    })) && (({
        std_basic_string_view_wchar_t__std_char_traits_wchar_t__::compare_29(
            LvalueRef::bind(a.as_pointer()),
            { (*b.borrow()).clone() },
        )
    }) == 0);
}
pub fn operator_cmp_12(
    a: std_basic_string_view_char__ci_,
    mut b: std_basic_string_view_char__ci_,
) -> libcc2rs::StrongOrdering {
    let a: Value<std_basic_string_view_char__ci_> = Rc::new(RefCell::new(a));
    let mut order: i32 = ({
        std_basic_string_view_char__ci_::compare_29(LvalueRef::bind(a.as_pointer()), (b).clone())
    });
    return if (order < 0) {
        (*libcc2rs::strong_ordering_less().upgrade().deref())
    } else {
        if (order > 0) {
            (*libcc2rs::strong_ordering_greater().upgrade().deref())
        } else {
            (*libcc2rs::strong_ordering_equivalent().upgrade().deref())
        }
    };
}
pub fn operator_cmp_13(
    a: std_basic_string_view_char16_t__std_char_traits_char16_t__,
    mut b: std_basic_string_view_char16_t__std_char_traits_char16_t__,
) -> libcc2rs::StrongOrdering {
    let a: Value<std_basic_string_view_char16_t__std_char_traits_char16_t__> =
        Rc::new(RefCell::new(a));
    let mut order: i32 = ({
        std_basic_string_view_char16_t__std_char_traits_char16_t__::compare_29(
            LvalueRef::bind(a.as_pointer()),
            (b).clone(),
        )
    });
    return if (order < 0) {
        (*libcc2rs::strong_ordering_less().upgrade().deref())
    } else {
        if (order > 0) {
            (*libcc2rs::strong_ordering_greater().upgrade().deref())
        } else {
            (*libcc2rs::strong_ordering_equivalent().upgrade().deref())
        }
    };
}
pub fn operator_cmp_14(
    a: std_basic_string_view_wchar_t__std_char_traits_wchar_t__,
    mut b: std_basic_string_view_wchar_t__std_char_traits_wchar_t__,
) -> libcc2rs::StrongOrdering {
    let a: Value<std_basic_string_view_wchar_t__std_char_traits_wchar_t__> =
        Rc::new(RefCell::new(a));
    let mut order: i32 = ({
        std_basic_string_view_wchar_t__std_char_traits_wchar_t__::compare_29(
            LvalueRef::bind(a.as_pointer()),
            (b).clone(),
        )
    });
    return if (order < 0) {
        (*libcc2rs::strong_ordering_less().upgrade().deref())
    } else {
        if (order > 0) {
            (*libcc2rs::strong_ordering_greater().upgrade().deref())
        } else {
            (*libcc2rs::strong_ordering_equivalent().upgrade().deref())
        }
    };
}
pub fn operator_cmp_15(
    a: std_basic_string_view_char8_t__std_char_traits_char8_t__,
    mut b: std_basic_string_view_char8_t__std_char_traits_char8_t__,
) -> libcc2rs::StrongOrdering {
    let a: Value<std_basic_string_view_char8_t__std_char_traits_char8_t__> =
        Rc::new(RefCell::new(a));
    let mut order: i32 = ({
        std_basic_string_view_char8_t__std_char_traits_char8_t__::compare_29(
            LvalueRef::bind(a.as_pointer()),
            (b).clone(),
        )
    });
    return if (order < 0) {
        (*libcc2rs::strong_ordering_less().upgrade().deref())
    } else {
        if (order > 0) {
            (*libcc2rs::strong_ordering_greater().upgrade().deref())
        } else {
            (*libcc2rs::strong_ordering_equivalent().upgrade().deref())
        }
    };
}
pub fn operator_cmp_16(
    a: std_basic_string_view_char32_t__std_char_traits_char32_t__,
    mut b: std_basic_string_view_char32_t__std_char_traits_char32_t__,
) -> libcc2rs::StrongOrdering {
    let a: Value<std_basic_string_view_char32_t__std_char_traits_char32_t__> =
        Rc::new(RefCell::new(a));
    let mut order: i32 = ({
        std_basic_string_view_char32_t__std_char_traits_char32_t__::compare_29(
            LvalueRef::bind(a.as_pointer()),
            (b).clone(),
        )
    });
    return if (order < 0) {
        (*libcc2rs::strong_ordering_less().upgrade().deref())
    } else {
        if (order > 0) {
            (*libcc2rs::strong_ordering_greater().upgrade().deref())
        } else {
            (*libcc2rs::strong_ordering_equivalent().upgrade().deref())
        }
    };
}
pub fn operator_literal_sv_17(
    mut chars: Ptr<i32>,
    mut n: usize,
) -> std_basic_string_view_wchar_t__std_char_traits_wchar_t__ {
    return {
        let __v: Value<std_basic_string_view_wchar_t__std_char_traits_wchar_t__> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_basic_string_view_wchar_t__std_char_traits_wchar_t__::constructor_3(
            __v.as_pointer(),
            (chars).clone(),
            n,
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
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
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_61_const_char_ptr_void ( LvalueRef::bind(this.clone()) , (first ).clone() , (last ).clone() , )
        });
    }
}
impl std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    pub fn constructor_14_2(
        this: Ptr<Self>,
        chars: LvalueRef<Const<std_basic_string_view_wchar_t__std_char_traits_wchar_t__>>,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let chars = chars.const_cast();
        let allocator = allocator.const_cast();
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(
            this.clone(),
            LvalueRef::bind((allocator).clone()),
        );
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_63_class_std_basic_string_view_wchar_t_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (chars ).clone() ) , )
        });
    }
}
libcc2rs::shared_static!(
    pub static npos_18: Value<usize> = Rc::new(RefCell::new((-1_i32 as usize)));
);
pub fn operator_add_19(
    __return: Ptr<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    a: RvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    mut b: Ptr<i32>,
) {
    let a = a.as_pointer();
    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_4(__return.clone(), RvalueRef::bind((( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_57 ( LvalueRef::bind((a ).clone()) , (b ).clone() , ) } ) ).as_pointer() )) ;
    return;
}
pub fn operator_cmp_20(
    a: LvalueRef<
        Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
    b: LvalueRef<
        Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({
        operator_cmp_14(
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::to_std_basic_string_view_wchar_t__std_char_traits_wchar_t__ ( LvalueRef::bind((a ).clone()) , )
            }),
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::to_std_basic_string_view_wchar_t__std_char_traits_wchar_t__ ( LvalueRef::bind((b ).clone()) , )
            }),
        )
    });
}
pub type anon_21 = usize;
pub const anon_21___local: anon_21 = 3;
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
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
    pub fn constructor_4(
        this: Ptr<Self>,
        other: RvalueRef<
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        >,
    ) {
        let other = other.as_pointer();
        field!(this, data_).write(other.with(|__s| __s.data_.clone()));
        field!(this, size_).write(other.with(|__s| __s.size_));
        field!(this, capacity_).write(other.with(|__s| __s.capacity_));
        field!(this, empty_).write(0_i32);
        field!(this, allocator_).write(Default::default());
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__release(
                LvalueRef::bind((other).clone()),
            )
        });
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
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56(
                LvalueRef::bind(this.clone()),
                (chars).clone(),
                n,
            )
        });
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
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56(
                LvalueRef::bind(this.clone()),
                (chars).clone(),
                ({
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__length ( (chars ).clone() , )
                }),
            )
        });
    }
    pub fn to_std_basic_string_view_wchar_t__std_char_traits_wchar_t__(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_wchar_t__std_char_traits_wchar_t__ {
        let this = this.const_cast();
        return {
            let __v: Value<std_basic_string_view_wchar_t__std_char_traits_wchar_t__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_basic_string_view_wchar_t__std_char_traits_wchar_t__::constructor_3(
                __v.as_pointer(),
                ({
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind(this.clone()) , )
                }),
                this.with(|__s| __s.size_),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn begin_24(this: LvalueRef<Self>) -> Ptr<i32> {
        let this = this.as_pointer();
        return ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__data(
                LvalueRef::bind(this.clone()),
            )
        });
    }
    pub fn begin_25(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113(
                LvalueRef::bind(this.clone()),
            )
        });
    }
    pub fn end_26(this: LvalueRef<Self>) -> Ptr<i32> {
        let this = this.as_pointer();
        return ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__data(
                LvalueRef::bind(this.clone()),
            )
        })
        .offset((this.with(|__s| __s.size_)) as isize);
    }
    pub fn end_27(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113(
                LvalueRef::bind(this.clone()),
            )
        })
        .offset((this.with(|__s| __s.size_)) as isize);
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return this.with(|__s| __s.size_);
    }
    pub fn max_size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return ((((18446744073709551615 as usize).wrapping_div(2_usize) as u64)
            .wrapping_div((::std::mem::size_of::<i32>() as u64)) as u64)
            .wrapping_sub(1_u64) as usize);
    }
    pub fn capacity(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return if (this.with(|__s| __s.capacity_) > (anon_21___local as usize)) {
            this.with(|__s| __s.capacity_)
        } else {
            (anon_21___local as usize)
        };
    }
    pub fn resize_41(this: LvalueRef<Self>, mut n: usize, mut c: i32) {
        let this = this.as_pointer();
        if (n > this.with(|__s| __s.size_)) {
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_60 ( LvalueRef::bind(this.clone()) , ( n ) . wrapping_sub ( this .with(|__s| __s . size_ ) ) , c , )
            });
        } else {
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size ( LvalueRef::bind(this.clone()) , n , )
            });
        }
    }
    pub fn resize_42(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::resize_41(
                LvalueRef::bind(this.clone()),
                n,
                0_i32,
            )
        });
    }
    pub fn operator_index_48(this: LvalueRef<Self>, mut pos: usize) -> LvalueRef<i32> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__data(
                    LvalueRef::bind(this.clone()),
                )
            })
            .offset((pos) as isize),
        );
    }
    pub fn append_56(
        this: LvalueRef<Self>,
        mut chars: Ptr<i32>,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        if (n > (this.with(|__s| __s.capacity_)).wrapping_sub(this.with(|__s| __s.size_))) {
            let mut old_capacity: usize = this.with(|__s| __s.capacity_);
            let mut old: Ptr<i32> = ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__grow(
                    LvalueRef::bind(this.clone()),
                    (this.with(|__s| __s.size_)).wrapping_add(n),
                )
            });
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                    this.with(|__s| __s.data_.clone())
                        .offset((this.with(|__s| __s.size_)) as isize),
                    (chars).clone(),
                    n,
                )
            });
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__deallocate ( LvalueRef::bind(this.clone()) , (old ).clone() , old_capacity , )
            });
        } else {
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                    this.with(|__s| __s.data_.clone())
                        .offset((this.with(|__s| __s.size_)) as isize),
                    (chars).clone(),
                    n,
                )
            });
        }
        if (n != 0_usize) {
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size ( LvalueRef::bind(this.clone()) , ( this .with(|__s| __s . size_ ) ) . wrapping_add ( n ) , )
            });
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn append_57(
        this: LvalueRef<Self>,
        mut chars: Ptr<i32>,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        return LvalueRef ::bind ( (( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56 ( LvalueRef::bind(this.clone()) , (chars ).clone() , ( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__length ( (chars ).clone() , ) } ) , ) } ) ).as_pointer() ) ;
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
        return LvalueRef ::bind ( (( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56 ( LvalueRef::bind(this.clone()) , ( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind((other ).clone()) , ) } ) , other.with(|__s| __s . size_ ) , ) } ) ).as_pointer() ) ;
    }
    pub fn append_60(
        this: LvalueRef<Self>,
        mut n: usize,
        mut c: i32,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        if (n > (this.with(|__s| __s.capacity_)).wrapping_sub(this.with(|__s| __s.size_))) {
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__reallocate ( LvalueRef::bind(this.clone()) , ( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__next_capacity ( LvalueRef::bind(this.clone()) , ( this .with(|__s| __s . size_ ) ) . wrapping_add ( n ) , ) } ) , )
            });
        }
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < n) {
                'for_body: {
                    elem!(
                        this.with(|__s| __s.data_.clone()),
                        (this.with(|__s| __s.size_)).wrapping_add(i)
                    )
                    .write(c);
                }
                i.prefix_inc();
            }
        }
        if (n != 0_usize) {
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size ( LvalueRef::bind(this.clone()) , ( this .with(|__s| __s . size_ ) ) . wrapping_add ( n ) , )
            });
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn push_back(this: LvalueRef<Self>, mut c: i32) {
        let this = this.as_pointer();
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_60(
                LvalueRef::bind(this.clone()),
                1_usize,
                c,
            )
        });
    }
    pub fn assign_74(
        this: LvalueRef<Self>,
        mut chars: Ptr<i32>,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        return LvalueRef ::bind ( (( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::replace_96 ( LvalueRef::bind(this.clone()) , 0_usize , this .with(|__s| __s . size_ ) , chars , n , ) } ) ).as_pointer() ) ;
    }
    pub fn erase_93(
        this: LvalueRef<Self>,
        mut pos: usize,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__check(
                LvalueRef::bind(this.clone()),
                pos,
                Ptr::<i8>::from_string_literal(b"basic_string::erase"),
            )
        });
        n = ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__limit(
                LvalueRef::bind(this.clone()),
                pos,
                n,
            )
        });
        if (n != 0_usize) {
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                    this.with(|__s| __s.data_.clone()).offset((pos) as isize),
                    this.with(|__s| __s.data_.clone())
                        .offset((pos) as isize)
                        .offset((n) as isize),
                    ((this.with(|__s| __s.size_)).wrapping_sub(pos)).wrapping_sub(n),
                )
            });
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size ( LvalueRef::bind(this.clone()) , ( this .with(|__s| __s . size_ ) ) . wrapping_sub ( n ) , )
            });
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn erase_95(this: LvalueRef<Self>, mut first: Ptr<i32>, mut last: Ptr<i32>) -> Ptr<i32> {
        let this = this.as_pointer();
        let mut pos: usize = ((((first).clone()
            - ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_24 ( LvalueRef::bind(this.clone()) , )
            })) as i64) as usize);
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::erase_93(
                LvalueRef::bind(this.clone()),
                pos,
                ((((last).clone() - (first).clone()) as i64) as usize),
            )
        });
        return ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_24(
                LvalueRef::bind(this.clone()),
            )
        })
        .offset((pos) as isize);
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
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__check(
                LvalueRef::bind(this.clone()),
                pos,
                Ptr::<i8>::from_string_literal(b"basic_string::replace"),
            )
        });
        n = ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__limit(
                LvalueRef::bind(this.clone()),
                pos,
                n,
            )
        });
        if (chars_n == 0_usize) {
            return LvalueRef ::bind ( (( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::erase_93 ( LvalueRef::bind(this.clone()) , pos , n , ) } ) ).as_pointer() ) ;
        }
        let mut size: usize = ((this.with(|__s| __s.size_)).wrapping_sub(n)).wrapping_add(chars_n);
        let mut capacity: usize = if (size > this.with(|__s| __s.capacity_)) {
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__next_capacity ( LvalueRef::bind(this.clone()) , size , )
            })
        } else {
            this.with(|__s| __s.capacity_)
        };
        let mut replaced: Ptr<i32> = ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__allocate(
                LvalueRef::bind(this.clone()),
                capacity,
            )
        });
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                (replaced).clone(),
                ({
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_114 ( LvalueRef::bind(this.clone()) , )
                }),
                pos,
            )
        });
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                replaced.offset((pos) as isize),
                (chars).clone(),
                chars_n,
            )
        });
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy ( replaced . offset ( ( pos ) as isize ) . offset ( ( chars_n ) as isize ) , ( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_114 ( LvalueRef::bind(this.clone()) , ) } ) . offset ( ( pos ) as isize ) . offset ( ( n ) as isize ) , ( ( this .with(|__s| __s . size_ ) ) . wrapping_sub ( pos ) ) . wrapping_sub ( n ) , )
        });
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__deallocate ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . data_ .clone()) , this .with(|__s| __s . capacity_ ) , )
        });
        field!(this, capacity_).write(capacity);
        field!(this, data_).write((replaced).clone());
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size(
                LvalueRef::bind(this.clone()),
                size,
            )
        });
        return LvalueRef::bind((this).clone());
    }
    pub fn c_str(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113(
                LvalueRef::bind(this.clone()),
            )
        });
    }
    pub fn data_113(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return if !(this.with(|__s| __s.data_.clone())).is_null() {
            this.with(|__s| __s.data_.clone())
        } else {
            (field_ptr!(this, empty_))
        };
    }
    pub fn data_114(this: LvalueRef<Self>) -> Ptr<i32> {
        let this = this.as_pointer();
        return ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__data(
                LvalueRef::bind(this.clone()),
            )
        });
    }
    pub fn starts_with_156(
        this: LvalueRef<Const<Self>>,
        mut chars: std_basic_string_view_wchar_t__std_char_traits_wchar_t__,
    ) -> bool {
        let this = this.const_cast();
        return {
            temporary!(__tmp_8: Value<std_basic_string_view_wchar_t__std_char_traits_wchar_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                std_basic_string_view_wchar_t__std_char_traits_wchar_t__::starts_with_35(
                    LvalueRef::bind(temporary!(
                        __tmp_8 = Rc::new(RefCell::new(
                            ({
                                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::to_std_basic_string_view_wchar_t__std_char_traits_wchar_t__ ( LvalueRef::bind((this ).clone()) , )
                            })
                        ))
                    )),
                    chars,
                )
            })
        };
    }
    pub fn starts_with_158(this: LvalueRef<Const<Self>>, mut chars: Ptr<i32>) -> bool {
        let this = this.const_cast();
        return ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::starts_with_156 ( LvalueRef::bind(this.clone()) , { let __v: Value<std_basic_string_view_wchar_t__std_char_traits_wchar_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std_basic_string_view_wchar_t__std_char_traits_wchar_t__::constructor_4(__v.as_pointer(), (chars ).clone() ) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , )
        });
    }
    pub fn ends_with_160(this: LvalueRef<Const<Self>>, c: i32) -> bool {
        let this = this.const_cast();
        let c: Value<i32> = Rc::new(RefCell::new(c));
        return (this.with(|__s| __s.size_) != 0_usize)
            && ({
                char_traits_eq_2(
                    LvalueRef::bind(
                        this.with(|__s| __s.data_.clone())
                            .offset(((this.with(|__s| __s.size_)).wrapping_sub(1_usize)) as isize),
                    ),
                    LvalueRef::bind(c.as_pointer()),
                )
            });
    }
    fn __length(mut chars: Ptr<i32>) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_9: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !({
                temporary!(__tmp_9 = Rc::new(RefCell::new(0_i32)));
                char_traits_eq_2(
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
            'loop_: while (i < n) {
                'for_body: {
                    elem!(to, i).write((elem!(from, i).read()));
                }
                i.prefix_inc();
            }
        }
    }
    fn __data(this: LvalueRef<Self>) -> Ptr<i32> {
        let this = this.as_pointer();
        return if !(this.with(|__s| __s.data_.clone())).is_null() {
            this.with(|__s| __s.data_.clone())
        } else {
            (field_ptr!(this, empty_))
        };
    }
    fn __check(this: LvalueRef<Const<Self>>, mut pos: usize, mut what: Ptr<i8>) {
        let this = this.const_cast();
        if (pos > this.with(|__s| __s.size_)) {
            std::process::abort();
        }
    }
    fn __limit(this: LvalueRef<Const<Self>>, mut pos: usize, mut n: usize) -> usize {
        let this = this.const_cast();
        return if (n < (this.with(|__s| __s.size_)).wrapping_sub(pos)) {
            n
        } else {
            (this.with(|__s| __s.size_)).wrapping_sub(pos)
        };
    }
    fn __set_size(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        field!(this, size_).write(n);
        if !(this.with(|__s| __s.data_.clone())).is_null() {
            elem!(this.with(|__s| __s.data_.clone()), n).write(0_i32);
        }
    }
    fn __release(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, data_).write(Ptr::<i32>::null());
        field!(this, size_).write(0_usize);
        field!(this, capacity_).write(0_usize);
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
        if (n
            > ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::max_size ( LvalueRef::bind(this.clone()) , )
            }))
        {
            std::process::abort();
        }
        return if ( ( n < ( 2_usize ) . wrapping_mul ( ( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::capacity ( LvalueRef::bind(this.clone()) , ) } ) ) ) ) && ( ( n > ( anon_21___local as usize ) ) ) { ( 2_usize ) . wrapping_mul ( ( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::capacity ( LvalueRef::bind(this.clone()) , ) } ) ) } else { n } ;
    }
    fn __grow(this: LvalueRef<Self>, mut n: usize) -> Ptr<i32> {
        let this = this.as_pointer();
        let mut capacity: usize = ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__next_capacity ( LvalueRef::bind(this.clone()) , n , )
        });
        let mut grown: Ptr<i32> = ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__allocate(
                LvalueRef::bind(this.clone()),
                capacity,
            )
        });
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                (grown).clone(),
                this.with(|__s| __s.data_.clone()),
                this.with(|__s| __s.size_),
            )
        });
        field!(this, capacity_).write(capacity);
        let mut old: Ptr<i32> = this.with(|__s| __s.data_.clone());
        field!(this, data_).write((grown).clone());
        return old;
    }
    fn __reallocate(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        let mut moved: Ptr<i32> = ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__allocate(
                LvalueRef::bind(this.clone()),
                n,
            )
        });
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                (moved).clone(),
                this.with(|__s| __s.data_.clone()),
                this.with(|__s| __s.size_),
            )
        });
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__deallocate ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . data_ .clone()) , this .with(|__s| __s . capacity_ ) , )
        });
        field!(this, data_).write((moved).clone());
        field!(this, capacity_).write(n);
    }
    pub fn operator_assign_22_class_std_basic_string_view_wchar_t_(
        this: LvalueRef<Self>,
        chars: LvalueRef<Const<std_basic_string_view_wchar_t__std_char_traits_wchar_t__>>,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        let chars = chars.const_cast();
        return LvalueRef ::bind ( (( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::assign_80_class_std_basic_string_view_wchar_t_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (chars ).clone() ) , ) } ) ).as_pointer() ) ;
    }
    pub fn __resize_and_overwrite_43_class__lambda_at__usr_lib_gcc_x86_64neglinuxneggnu_14_____________include_c___14_bits_basic_string_h_4535_9_(
        this: LvalueRef<Self>,
        mut n: usize,
        f: FnPtr<fn(Ptr<i32>, i32) -> i32>,
    ) {
        let this = this.as_pointer();
        let f: Value<FnPtr<fn(Ptr<i32>, i32) -> i32>> = Rc::new(RefCell::new(f));
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::resize_42(
                LvalueRef::bind(this.clone()),
                n,
            )
        });
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size(
                LvalueRef::bind(this.clone()),
                {
                    (({
                        (*f.borrow()) .call ( ( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__data ( LvalueRef::bind(this.clone()) , ) } ) , ( n as i32 ) , )
                    }) as usize)
                },
            )
        });
    }
    pub fn append_61_const_char_ptr_void(
        this: LvalueRef<Self>,
        mut first: Ptr<i8>,
        mut last: Ptr<i8>,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        object!(chars, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1());
        'loop_: while ({ (first).clone() } != { (last).clone() }) {
            'for_body: {
                ({
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back ( LvalueRef::bind(chars .as_pointer() ) , ( ( first .read() ) as i32 ) , )
                });
            }
            first.prefix_inc();
        }
        return LvalueRef ::bind ( (( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( chars .as_pointer() ) , ) } ) ).as_pointer() ) ;
    }
    pub fn append_63_class_std_basic_string_view_wchar_t_(
        this: LvalueRef<Self>,
        chars: LvalueRef<Const<std_basic_string_view_wchar_t__std_char_traits_wchar_t__>>,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        let chars = chars.const_cast();
        let view: Value<std_basic_string_view_wchar_t__std_char_traits_wchar_t__> =
            Rc::new(RefCell::new(chars.read()));
        return LvalueRef ::bind ( (( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56 ( LvalueRef::bind(this.clone()) , ( { std_basic_string_view_wchar_t__std_char_traits_wchar_t__::data ( LvalueRef::bind(view .as_pointer() ) , ) } ) , ( { std_basic_string_view_wchar_t__std_char_traits_wchar_t__::size ( LvalueRef::bind(view .as_pointer() ) , ) } ) , ) } ) ).as_pointer() ) ;
    }
    pub fn operator_add_assign_69_class_std_basic_string_view_wchar_t_(
        this: LvalueRef<Self>,
        chars: LvalueRef<Const<std_basic_string_view_wchar_t__std_char_traits_wchar_t__>>,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        let chars = chars.const_cast();
        return LvalueRef ::bind ( (( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_63_class_std_basic_string_view_wchar_t_ ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (chars ).clone() ) , ) } ) ).as_pointer() ) ;
    }
    pub fn assign_80_class_std_basic_string_view_wchar_t_(
        this: LvalueRef<Self>,
        chars: LvalueRef<Const<std_basic_string_view_wchar_t__std_char_traits_wchar_t__>>,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        let chars = chars.const_cast();
        let view: Value<std_basic_string_view_wchar_t__std_char_traits_wchar_t__> =
            Rc::new(RefCell::new(chars.read()));
        return LvalueRef ::bind ( (( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::assign_74 ( LvalueRef::bind(this.clone()) , ( { std_basic_string_view_wchar_t__std_char_traits_wchar_t__::data ( LvalueRef::bind(view .as_pointer() ) , ) } ) , ( { std_basic_string_view_wchar_t__std_char_traits_wchar_t__::size ( LvalueRef::bind(view .as_pointer() ) , ) } ) , ) } ) ).as_pointer() ) ;
    }
}
impl Destructible for std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__deallocate ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . data_ .clone()) , this .with(|__s| __s . capacity_ ) , )
        });
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
    }
}
libcc2rs::shared_static!(
    pub static npos_22: Value<usize> = Rc::new(RefCell::new((-1_i32 as usize)));
);
pub fn operator_cmp_23(
    a: LvalueRef<
        Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>,
    >,
    b: LvalueRef<
        Const<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>,
    >,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({
        operator_cmp_13(
            ({
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::to_std_basic_string_view_char16_t__std_char_traits_char16_t__ ( LvalueRef::bind((a ).clone()) , )
            }),
            ({
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::to_std_basic_string_view_char16_t__std_char_traits_char16_t__ ( LvalueRef::bind((b ).clone()) , )
            }),
        )
    });
}
pub type anon_24 = usize;
pub const anon_24___local: anon_24 = 7;
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(32)]
pub struct std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<u16>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    capacity_: usize,
    #[offset(24)]
    empty_: u16,
    #[offset(26)]
    #[byte_size(1)]
    allocator_: CxxAllocator<u16>,
}
impl std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ {
    pub fn constructor_2(this: Ptr<Self>, allocator: LvalueRef<Const<CxxAllocator<u16>>>) {
        let allocator = allocator.const_cast();
        field!(this, data_).write(Ptr::<u16>::null());
        field!(this, size_).write(0_usize);
        field!(this, capacity_).write(0_usize);
        field!(this, empty_).write(0_u16);
        field!(this, allocator_).write(Default::default());
    }
    pub fn constructor_9(
        this: Ptr<Self>,
        mut chars: Ptr<u16>,
        mut n: usize,
        allocator: LvalueRef<Const<CxxAllocator<u16>>>,
    ) {
        let allocator = allocator.const_cast();
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_2(this.clone(), LvalueRef::bind((allocator ).clone() )) ;
        ({
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::append_56 ( LvalueRef::bind(this.clone()) , (chars ).clone() , n , )
        });
    }
    pub fn constructor_10(
        this: Ptr<Self>,
        mut chars: Ptr<u16>,
        allocator: LvalueRef<Const<CxxAllocator<u16>>>,
    ) {
        let allocator = allocator.const_cast();
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_2(this.clone(), LvalueRef::bind((allocator ).clone() )) ;
        ({
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::append_56 ( LvalueRef::bind(this.clone()) , (chars ).clone() , ( { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__length ( (chars ).clone() , ) } ) , )
        });
    }
    pub fn to_std_basic_string_view_char16_t__std_char_traits_char16_t__(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char16_t__std_char_traits_char16_t__ {
        let this = this.const_cast();
        return {
            let __v: Value<std_basic_string_view_char16_t__std_char_traits_char16_t__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_basic_string_view_char16_t__std_char_traits_char16_t__::constructor_3(
                __v.as_pointer(),
                ({
                    std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::data_113 ( LvalueRef::bind(this.clone()) , )
                }),
                this.with(|__s| __s.size_),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return this.with(|__s| __s.size_);
    }
    pub fn max_size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return ((((18446744073709551615 as usize).wrapping_div(2_usize) as u64)
            .wrapping_div((::std::mem::size_of::<u16>() as u64)) as u64)
            .wrapping_sub(1_u64) as usize);
    }
    pub fn capacity(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return if (this.with(|__s| __s.capacity_) > (anon_24___local as usize)) {
            this.with(|__s| __s.capacity_)
        } else {
            (anon_24___local as usize)
        };
    }
    pub fn append_56(
        this: LvalueRef<Self>,
        mut chars: Ptr<u16>,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>
    {
        let this = this.as_pointer();
        if (n > (this.with(|__s| __s.capacity_)).wrapping_sub(this.with(|__s| __s.size_))) {
            let mut old_capacity: usize = this.with(|__s| __s.capacity_);
            let mut old: Ptr<u16> = ({
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__grow ( LvalueRef::bind(this.clone()) , ( this .with(|__s| __s . size_ ) ) . wrapping_add ( n ) , )
            });
            ({
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__copy ( this .with(|__s| __s . data_ .clone()) . offset ( ( this .with(|__s| __s . size_ ) ) as isize ) , (chars ).clone() , n , )
            });
            ({
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__deallocate ( LvalueRef::bind(this.clone()) , (old ).clone() , old_capacity , )
            });
        } else {
            ({
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__copy ( this .with(|__s| __s . data_ .clone()) . offset ( ( this .with(|__s| __s . size_ ) ) as isize ) , (chars ).clone() , n , )
            });
        }
        if (n != 0_usize) {
            ({
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__set_size ( LvalueRef::bind(this.clone()) , ( this .with(|__s| __s . size_ ) ) . wrapping_add ( n ) , )
            });
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn data_113(this: LvalueRef<Const<Self>>) -> Ptr<u16> {
        let this = this.const_cast();
        return if !(this.with(|__s| __s.data_.clone())).is_null() {
            this.with(|__s| __s.data_.clone())
        } else {
            (field_ptr!(this, empty_))
        };
    }
    fn __length(mut chars: Ptr<u16>) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_10: Value<u16 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !({
                temporary!(__tmp_10 = Rc::new(RefCell::new(0_u16)));
                char_traits_eq_5(
                    LvalueRef::bind(chars.offset((n) as isize)),
                    LvalueRef::bind(__tmp_10.as_pointer()),
                )
            })
        } {
            n.prefix_inc();
        }
        return n;
    }
    fn __copy(mut to: Ptr<u16>, mut from: Ptr<u16>, mut n: usize) {
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < n) {
                'for_body: {
                    elem!(to, i).write((elem!(from, i).read()));
                }
                i.prefix_inc();
            }
        }
    }
    fn __set_size(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        field!(this, size_).write(n);
        if !(this.with(|__s| __s.data_.clone())).is_null() {
            elem!(this.with(|__s| __s.data_.clone()), n).write(0_u16);
        }
    }
    fn __allocate(this: LvalueRef<Self>, mut n: usize) -> Ptr<u16> {
        let this = this.as_pointer();
        {
            return Ptr::alloc_array(
                (0..(n).wrapping_add(1_usize))
                    .map(|_| 0_u16)
                    .collect::<Box<[u16]>>(),
            );
        }
        panic!("ub: non-void function does not return a value")
    }
    fn __deallocate(this: LvalueRef<Self>, mut allocated: Ptr<u16>, mut n: usize) {
        let this = this.as_pointer();
        {
            allocated.delete();
        }
    }
    fn __next_capacity(this: LvalueRef<Const<Self>>, mut n: usize) -> usize {
        let this = this.const_cast();
        if (n
            > ({
                std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::max_size ( LvalueRef::bind(this.clone()) , )
            }))
        {
            std::process::abort();
        }
        return if ( ( n < ( 2_usize ) . wrapping_mul ( ( { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::capacity ( LvalueRef::bind(this.clone()) , ) } ) ) ) ) && ( ( n > ( anon_24___local as usize ) ) ) { ( 2_usize ) . wrapping_mul ( ( { std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::capacity ( LvalueRef::bind(this.clone()) , ) } ) ) } else { n } ;
    }
    fn __grow(this: LvalueRef<Self>, mut n: usize) -> Ptr<u16> {
        let this = this.as_pointer();
        let mut capacity: usize = ({
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__next_capacity ( LvalueRef::bind(this.clone()) , n , )
        });
        let mut grown: Ptr<u16> = ({
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__allocate ( LvalueRef::bind(this.clone()) , capacity , )
        });
        ({
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__copy(
                (grown).clone(),
                this.with(|__s| __s.data_.clone()),
                this.with(|__s| __s.size_),
            )
        });
        field!(this, capacity_).write(capacity);
        let mut old: Ptr<u16> = this.with(|__s| __s.data_.clone());
        field!(this, data_).write((grown).clone());
        return old;
    }
}
impl Destructible
    for std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__
{
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({
            std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::__deallocate ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . data_ .clone()) , this .with(|__s| __s . capacity_ ) , )
        });
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
    }
}
libcc2rs::shared_static!(
    pub static npos_25: Value<usize> = Rc::new(RefCell::new((-1_i32 as usize)));
);
pub fn operator_cmp_26(
    a: LvalueRef<
        Const<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>,
    >,
    b: LvalueRef<
        Const<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>,
    >,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({
        operator_cmp_16(
            ({
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::to_std_basic_string_view_char32_t__std_char_traits_char32_t__ ( LvalueRef::bind((a ).clone()) , )
            }),
            ({
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::to_std_basic_string_view_char32_t__std_char_traits_char32_t__ ( LvalueRef::bind((b ).clone()) , )
            }),
        )
    });
}
pub type anon_27 = usize;
pub const anon_27___local: anon_27 = 3;
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(32)]
pub struct std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<u32>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    capacity_: usize,
    #[offset(24)]
    empty_: u32,
    #[offset(28)]
    #[byte_size(1)]
    allocator_: CxxAllocator<u32>,
}
impl std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ {
    pub fn constructor_2(this: Ptr<Self>, allocator: LvalueRef<Const<CxxAllocator<u32>>>) {
        let allocator = allocator.const_cast();
        field!(this, data_).write(Ptr::<u32>::null());
        field!(this, size_).write(0_usize);
        field!(this, capacity_).write(0_usize);
        field!(this, empty_).write(0_u32);
        field!(this, allocator_).write(Default::default());
    }
    pub fn constructor_9(
        this: Ptr<Self>,
        mut chars: Ptr<u32>,
        mut n: usize,
        allocator: LvalueRef<Const<CxxAllocator<u32>>>,
    ) {
        let allocator = allocator.const_cast();
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_2(this.clone(), LvalueRef::bind((allocator ).clone() )) ;
        ({
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_56 ( LvalueRef::bind(this.clone()) , (chars ).clone() , n , )
        });
    }
    pub fn constructor_10(
        this: Ptr<Self>,
        mut chars: Ptr<u32>,
        allocator: LvalueRef<Const<CxxAllocator<u32>>>,
    ) {
        let allocator = allocator.const_cast();
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_2(this.clone(), LvalueRef::bind((allocator ).clone() )) ;
        ({
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_56 ( LvalueRef::bind(this.clone()) , (chars ).clone() , ( { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__length ( (chars ).clone() , ) } ) , )
        });
    }
    pub fn to_std_basic_string_view_char32_t__std_char_traits_char32_t__(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char32_t__std_char_traits_char32_t__ {
        let this = this.const_cast();
        return {
            let __v: Value<std_basic_string_view_char32_t__std_char_traits_char32_t__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_basic_string_view_char32_t__std_char_traits_char32_t__::constructor_3(
                __v.as_pointer(),
                ({
                    std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::data_113 ( LvalueRef::bind(this.clone()) , )
                }),
                this.with(|__s| __s.size_),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return this.with(|__s| __s.size_);
    }
    pub fn max_size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return ((((18446744073709551615 as usize).wrapping_div(2_usize) as u64)
            .wrapping_div((::std::mem::size_of::<u32>() as u64)) as u64)
            .wrapping_sub(1_u64) as usize);
    }
    pub fn capacity(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return if (this.with(|__s| __s.capacity_) > (anon_27___local as usize)) {
            this.with(|__s| __s.capacity_)
        } else {
            (anon_27___local as usize)
        };
    }
    pub fn append_56(
        this: LvalueRef<Self>,
        mut chars: Ptr<u32>,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>
    {
        let this = this.as_pointer();
        if (n > (this.with(|__s| __s.capacity_)).wrapping_sub(this.with(|__s| __s.size_))) {
            let mut old_capacity: usize = this.with(|__s| __s.capacity_);
            let mut old: Ptr<u32> = ({
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__grow ( LvalueRef::bind(this.clone()) , ( this .with(|__s| __s . size_ ) ) . wrapping_add ( n ) , )
            });
            ({
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__copy ( this .with(|__s| __s . data_ .clone()) . offset ( ( this .with(|__s| __s . size_ ) ) as isize ) , (chars ).clone() , n , )
            });
            ({
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__deallocate ( LvalueRef::bind(this.clone()) , (old ).clone() , old_capacity , )
            });
        } else {
            ({
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__copy ( this .with(|__s| __s . data_ .clone()) . offset ( ( this .with(|__s| __s . size_ ) ) as isize ) , (chars ).clone() , n , )
            });
        }
        if (n != 0_usize) {
            ({
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__set_size ( LvalueRef::bind(this.clone()) , ( this .with(|__s| __s . size_ ) ) . wrapping_add ( n ) , )
            });
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn append_57(
        this: LvalueRef<Self>,
        mut chars: Ptr<u32>,
    ) -> LvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>
    {
        let this = this.as_pointer();
        return LvalueRef ::bind ( (( { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_56 ( LvalueRef::bind(this.clone()) , (chars ).clone() , ( { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__length ( (chars ).clone() , ) } ) , ) } ) ).as_pointer() ) ;
    }
    pub fn operator_add_assign_66(
        this: LvalueRef<Self>,
        mut chars: Ptr<u32>,
    ) -> LvalueRef<std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__>
    {
        let this = this.as_pointer();
        return LvalueRef ::bind ( (( { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::append_57 ( LvalueRef::bind(this.clone()) , chars , ) } ) ).as_pointer() ) ;
    }
    pub fn data_113(this: LvalueRef<Const<Self>>) -> Ptr<u32> {
        let this = this.const_cast();
        return if !(this.with(|__s| __s.data_.clone())).is_null() {
            this.with(|__s| __s.data_.clone())
        } else {
            (field_ptr!(this, empty_))
        };
    }
    pub fn find_116(
        this: LvalueRef<Const<Self>>,
        mut chars: Ptr<u32>,
        mut pos: usize,
        mut n: usize,
    ) -> usize {
        let this = this.const_cast();
        'loop_: while (pos <= this.with(|__s| __s.size_))
            && (n <= (this.with(|__s| __s.size_)).wrapping_sub(pos))
        {
            'for_body: {
                if ({
                    std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__has_at ( LvalueRef::bind(this.clone()) , pos , (chars ).clone() , n , )
                }) {
                    return pos;
                }
            }
            pos.prefix_inc();
        }
        return (18446744073709551615 as usize);
    }
    pub fn find_124(this: LvalueRef<Const<Self>>, c: u32, mut pos: usize) -> usize {
        let this = this.const_cast();
        let c: Value<u32> = Rc::new(RefCell::new(c));
        return ({
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::find_116(
                LvalueRef::bind(this.clone()),
                (c.as_pointer()),
                pos,
                1_usize,
            )
        });
    }
    fn __length(mut chars: Ptr<u32>) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_11: Value<u32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !({
                temporary!(__tmp_11 = Rc::new(RefCell::new(0_u32)));
                char_traits_eq_28(
                    LvalueRef::bind(chars.offset((n) as isize)),
                    LvalueRef::bind(__tmp_11.as_pointer()),
                )
            })
        } {
            n.prefix_inc();
        }
        return n;
    }
    fn __copy(mut to: Ptr<u32>, mut from: Ptr<u32>, mut n: usize) {
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < n) {
                'for_body: {
                    elem!(to, i).write((elem!(from, i).read()));
                }
                i.prefix_inc();
            }
        }
    }
    fn __set_size(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        field!(this, size_).write(n);
        if !(this.with(|__s| __s.data_.clone())).is_null() {
            elem!(this.with(|__s| __s.data_.clone()), n).write(0_u32);
        }
    }
    fn __allocate(this: LvalueRef<Self>, mut n: usize) -> Ptr<u32> {
        let this = this.as_pointer();
        {
            return Ptr::alloc_array(
                (0..(n).wrapping_add(1_usize))
                    .map(|_| 0_u32)
                    .collect::<Box<[u32]>>(),
            );
        }
        panic!("ub: non-void function does not return a value")
    }
    fn __deallocate(this: LvalueRef<Self>, mut allocated: Ptr<u32>, mut n: usize) {
        let this = this.as_pointer();
        {
            allocated.delete();
        }
    }
    fn __next_capacity(this: LvalueRef<Const<Self>>, mut n: usize) -> usize {
        let this = this.const_cast();
        if (n
            > ({
                std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::max_size ( LvalueRef::bind(this.clone()) , )
            }))
        {
            std::process::abort();
        }
        return if ( ( n < ( 2_usize ) . wrapping_mul ( ( { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::capacity ( LvalueRef::bind(this.clone()) , ) } ) ) ) ) && ( ( n > ( anon_27___local as usize ) ) ) { ( 2_usize ) . wrapping_mul ( ( { std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::capacity ( LvalueRef::bind(this.clone()) , ) } ) ) } else { n } ;
    }
    fn __grow(this: LvalueRef<Self>, mut n: usize) -> Ptr<u32> {
        let this = this.as_pointer();
        let mut capacity: usize = ({
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__next_capacity ( LvalueRef::bind(this.clone()) , n , )
        });
        let mut grown: Ptr<u32> = ({
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__allocate ( LvalueRef::bind(this.clone()) , capacity , )
        });
        ({
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__copy(
                (grown).clone(),
                this.with(|__s| __s.data_.clone()),
                this.with(|__s| __s.size_),
            )
        });
        field!(this, capacity_).write(capacity);
        let mut old: Ptr<u32> = this.with(|__s| __s.data_.clone());
        field!(this, data_).write((grown).clone());
        return old;
    }
    fn __has_at(
        this: LvalueRef<Const<Self>>,
        mut pos: usize,
        mut chars: Ptr<u32>,
        mut n: usize,
    ) -> bool {
        let this = this.const_cast();
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < n) {
                'for_body: {
                    if !({
                        char_traits_eq_28(
                            LvalueRef::bind(
                                this.with(|__s| __s.data_.clone())
                                    .offset(((pos).wrapping_add(i)) as isize),
                            ),
                            LvalueRef::bind(chars.offset((i) as isize)),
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
}
impl Destructible
    for std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__
{
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::__deallocate ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . data_ .clone()) , this .with(|__s| __s . capacity_ ) , )
        });
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
    }
}
libcc2rs::shared_static!(
    pub static npos_29: Value<usize> = Rc::new(RefCell::new((-1_i32 as usize)));
);
pub fn operator_cmp_30(
    a: LvalueRef<
        Const<std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__>,
    >,
    b: LvalueRef<
        Const<std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__>,
    >,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({
        operator_cmp_15(
            ({
                std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::to_std_basic_string_view_char8_t__std_char_traits_char8_t__ ( LvalueRef::bind((a ).clone()) , )
            }),
            ({
                std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::to_std_basic_string_view_char8_t__std_char_traits_char8_t__ ( LvalueRef::bind((b ).clone()) , )
            }),
        )
    });
}
pub type anon_31 = usize;
pub const anon_31___local: anon_31 = 15;
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(32)]
pub struct std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<u8>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    capacity_: usize,
    #[offset(24)]
    empty_: u8,
    #[offset(25)]
    #[byte_size(1)]
    allocator_: CxxAllocator<u8>,
}
impl std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__ {
    pub fn constructor_2(this: Ptr<Self>, allocator: LvalueRef<Const<CxxAllocator<u8>>>) {
        let allocator = allocator.const_cast();
        field!(this, data_).write(Ptr::<u8>::null());
        field!(this, size_).write(0_usize);
        field!(this, capacity_).write(0_usize);
        field!(this, empty_).write(0_u8);
        field!(this, allocator_).write(Default::default());
    }
    pub fn constructor_9(
        this: Ptr<Self>,
        mut chars: Ptr<u8>,
        mut n: usize,
        allocator: LvalueRef<Const<CxxAllocator<u8>>>,
    ) {
        let allocator = allocator.const_cast();
        std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::constructor_2(
            this.clone(),
            LvalueRef::bind((allocator).clone()),
        );
        ({
            std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::append_56(
                LvalueRef::bind(this.clone()),
                (chars).clone(),
                n,
            )
        });
    }
    pub fn constructor_10(
        this: Ptr<Self>,
        mut chars: Ptr<u8>,
        allocator: LvalueRef<Const<CxxAllocator<u8>>>,
    ) {
        let allocator = allocator.const_cast();
        std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::constructor_2(
            this.clone(),
            LvalueRef::bind((allocator).clone()),
        );
        ({
            std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::append_56(
                LvalueRef::bind(this.clone()),
                (chars).clone(),
                ({
                    std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::__length ( (chars ).clone() , )
                }),
            )
        });
    }
    pub fn to_std_basic_string_view_char8_t__std_char_traits_char8_t__(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char8_t__std_char_traits_char8_t__ {
        let this = this.const_cast();
        return {
            let __v: Value<std_basic_string_view_char8_t__std_char_traits_char8_t__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_basic_string_view_char8_t__std_char_traits_char8_t__::constructor_3(
                __v.as_pointer(),
                ({
                    std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::data_113 ( LvalueRef::bind(this.clone()) , )
                }),
                this.with(|__s| __s.size_),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return this.with(|__s| __s.size_);
    }
    pub fn max_size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return ((((18446744073709551615 as usize).wrapping_div(2_usize) as u64)
            .wrapping_div((::std::mem::size_of::<u8>() as u64)) as u64)
            .wrapping_sub(1_u64) as usize);
    }
    pub fn capacity(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return if (this.with(|__s| __s.capacity_) > (anon_31___local as usize)) {
            this.with(|__s| __s.capacity_)
        } else {
            (anon_31___local as usize)
        };
    }
    pub fn append_56(
        this: LvalueRef<Self>,
        mut chars: Ptr<u8>,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__>
    {
        let this = this.as_pointer();
        if (n > (this.with(|__s| __s.capacity_)).wrapping_sub(this.with(|__s| __s.size_))) {
            let mut old_capacity: usize = this.with(|__s| __s.capacity_);
            let mut old: Ptr<u8> = ({
                std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::__grow(
                    LvalueRef::bind(this.clone()),
                    (this.with(|__s| __s.size_)).wrapping_add(n),
                )
            });
            ({
                std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::__copy(
                    this.with(|__s| __s.data_.clone())
                        .offset((this.with(|__s| __s.size_)) as isize),
                    (chars).clone(),
                    n,
                )
            });
            ({
                std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::__deallocate ( LvalueRef::bind(this.clone()) , (old ).clone() , old_capacity , )
            });
        } else {
            ({
                std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::__copy(
                    this.with(|__s| __s.data_.clone())
                        .offset((this.with(|__s| __s.size_)) as isize),
                    (chars).clone(),
                    n,
                )
            });
        }
        if (n != 0_usize) {
            ({
                std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::__set_size ( LvalueRef::bind(this.clone()) , ( this .with(|__s| __s . size_ ) ) . wrapping_add ( n ) , )
            });
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn c_str(this: LvalueRef<Const<Self>>) -> Ptr<u8> {
        let this = this.const_cast();
        return ({
            std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::data_113(
                LvalueRef::bind(this.clone()),
            )
        });
    }
    pub fn data_113(this: LvalueRef<Const<Self>>) -> Ptr<u8> {
        let this = this.const_cast();
        return if !(this.with(|__s| __s.data_.clone())).is_null() {
            this.with(|__s| __s.data_.clone())
        } else {
            (field_ptr!(this, empty_))
        };
    }
    fn __length(mut chars: Ptr<u8>) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_12: Value<u8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !({
                temporary!(__tmp_12 = Rc::new(RefCell::new(0_u8)));
                char_traits_eq_32(
                    LvalueRef::bind(chars.offset((n) as isize)),
                    LvalueRef::bind(__tmp_12.as_pointer()),
                )
            })
        } {
            n.prefix_inc();
        }
        return n;
    }
    fn __copy(mut to: Ptr<u8>, mut from: Ptr<u8>, mut n: usize) {
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < n) {
                'for_body: {
                    elem!(to, i).write((elem!(from, i).read()));
                }
                i.prefix_inc();
            }
        }
    }
    fn __set_size(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        field!(this, size_).write(n);
        if !(this.with(|__s| __s.data_.clone())).is_null() {
            elem!(this.with(|__s| __s.data_.clone()), n).write(0_u8);
        }
    }
    fn __allocate(this: LvalueRef<Self>, mut n: usize) -> Ptr<u8> {
        let this = this.as_pointer();
        {
            return Ptr::alloc_array(
                (0..(n).wrapping_add(1_usize))
                    .map(|_| 0_u8)
                    .collect::<Box<[u8]>>(),
            );
        }
        panic!("ub: non-void function does not return a value")
    }
    fn __deallocate(this: LvalueRef<Self>, mut allocated: Ptr<u8>, mut n: usize) {
        let this = this.as_pointer();
        {
            allocated.delete();
        }
    }
    fn __next_capacity(this: LvalueRef<Const<Self>>, mut n: usize) -> usize {
        let this = this.const_cast();
        if (n
            > ({
                std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::max_size ( LvalueRef::bind(this.clone()) , )
            }))
        {
            std::process::abort();
        }
        return if ( ( n < ( 2_usize ) . wrapping_mul ( ( { std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::capacity ( LvalueRef::bind(this.clone()) , ) } ) ) ) ) && ( ( n > ( anon_31___local as usize ) ) ) { ( 2_usize ) . wrapping_mul ( ( { std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::capacity ( LvalueRef::bind(this.clone()) , ) } ) ) } else { n } ;
    }
    fn __grow(this: LvalueRef<Self>, mut n: usize) -> Ptr<u8> {
        let this = this.as_pointer();
        let mut capacity: usize = ({
            std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::__next_capacity ( LvalueRef::bind(this.clone()) , n , )
        });
        let mut grown: Ptr<u8> = ({
            std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::__allocate(
                LvalueRef::bind(this.clone()),
                capacity,
            )
        });
        ({
            std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::__copy(
                (grown).clone(),
                this.with(|__s| __s.data_.clone()),
                this.with(|__s| __s.size_),
            )
        });
        field!(this, capacity_).write(capacity);
        let mut old: Ptr<u8> = this.with(|__s| __s.data_.clone());
        field!(this, data_).write((grown).clone());
        return old;
    }
}
impl Destructible for std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({
            std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::__deallocate ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . data_ .clone()) , this .with(|__s| __s . capacity_ ) , )
        });
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
    }
}
libcc2rs::shared_static!(
    pub static npos_33: Value<usize> = Rc::new(RefCell::new((-1_i32 as usize)));
);
pub fn operator_add_34(
    __return: Ptr<std_basic_string_char__ci__std_allocator_char__>,
    a: LvalueRef<Const<std_basic_string_char__ci__std_allocator_char__>>,
    b: LvalueRef<Const<std_basic_string_char__ci__std_allocator_char__>>,
) {
    let a = a.const_cast();
    let b = b.const_cast();
    ({
        std_basic_string_char__ci__std_allocator_char__::__concat(
            __return.clone(),
            ({
                std_basic_string_char__ci__std_allocator_char__::data_113(LvalueRef::bind(
                    (a).clone(),
                ))
            }),
            a.with(|__s| __s.size_),
            ({
                std_basic_string_char__ci__std_allocator_char__::data_113(LvalueRef::bind(
                    (b).clone(),
                ))
            }),
            b.with(|__s| __s.size_),
        )
    });
    return;
}
pub fn operator_eq_35(
    a: LvalueRef<Const<std_basic_string_char__ci__std_allocator_char__>>,
    b: LvalueRef<Const<std_basic_string_char__ci__std_allocator_char__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.size_) } == { b.with(|__s| __s.size_) })
        && (({
            std_basic_string_char__ci__std_allocator_char__::compare_147(
                LvalueRef::bind((a).clone()),
                LvalueRef::bind((b).clone()),
            )
        }) == 0);
}
pub fn operator_cmp_36(
    a: LvalueRef<Const<std_basic_string_char__ci__std_allocator_char__>>,
    b: LvalueRef<Const<std_basic_string_char__ci__std_allocator_char__>>,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({
        operator_cmp_12(
            ({
                std_basic_string_char__ci__std_allocator_char__::to_std_basic_string_view_char__ci_(
                    LvalueRef::bind((a).clone()),
                )
            }),
            ({
                std_basic_string_char__ci__std_allocator_char__::to_std_basic_string_view_char__ci_(
                    LvalueRef::bind((b).clone()),
                )
            }),
        )
    });
}
pub type anon_37 = usize;
pub const anon_37___local: anon_37 = 15;
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(32)]
pub struct std_basic_string_char__ci__std_allocator_char__ {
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
impl std_basic_string_char__ci__std_allocator_char__ {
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
        other: RvalueRef<std_basic_string_char__ci__std_allocator_char__>,
    ) {
        let other = other.as_pointer();
        field!(this, data_).write(other.with(|__s| __s.data_.clone()));
        field!(this, size_).write(other.with(|__s| __s.size_));
        field!(this, capacity_).write(other.with(|__s| __s.capacity_));
        field!(this, empty_).write(0_i8);
        field!(this, allocator_).write(Default::default());
        ({
            std_basic_string_char__ci__std_allocator_char__::__release(LvalueRef::bind(
                (other).clone(),
            ))
        });
    }
    pub fn constructor_10(
        this: Ptr<Self>,
        mut chars: Ptr<i8>,
        allocator: LvalueRef<Const<CxxAllocator<i8>>>,
    ) {
        let allocator = allocator.const_cast();
        std_basic_string_char__ci__std_allocator_char__::constructor_2(
            this.clone(),
            LvalueRef::bind((allocator).clone()),
        );
        ({
            std_basic_string_char__ci__std_allocator_char__::append_56(
                LvalueRef::bind(this.clone()),
                (chars).clone(),
                ({ std_basic_string_char__ci__std_allocator_char__::__length((chars).clone()) }),
            )
        });
    }
    pub fn to_std_basic_string_view_char__ci_(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_char__ci_ {
        let this = this.const_cast();
        return {
            let __v: Value<std_basic_string_view_char__ci_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_basic_string_view_char__ci_::constructor_3(
                __v.as_pointer(),
                ({
                    std_basic_string_char__ci__std_allocator_char__::data_113(LvalueRef::bind(
                        this.clone(),
                    ))
                }),
                this.with(|__s| __s.size_),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn max_size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return ((((18446744073709551615 as usize).wrapping_div(2_usize) as u64)
            .wrapping_div((::std::mem::size_of::<i8>() as u64)) as u64)
            .wrapping_sub(1_u64) as usize);
    }
    pub fn capacity(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return if (this.with(|__s| __s.capacity_) > (anon_37___local as usize)) {
            this.with(|__s| __s.capacity_)
        } else {
            (anon_37___local as usize)
        };
    }
    pub fn reserve_44(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        if (n > this.with(|__s| __s.capacity_)) {
            ({
                std_basic_string_char__ci__std_allocator_char__::__reallocate(
                    LvalueRef::bind(this.clone()),
                    n,
                )
            });
        }
    }
    pub fn append_56(
        this: LvalueRef<Self>,
        mut chars: Ptr<i8>,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_char__ci__std_allocator_char__> {
        let this = this.as_pointer();
        if (n > (this.with(|__s| __s.capacity_)).wrapping_sub(this.with(|__s| __s.size_))) {
            let mut old_capacity: usize = this.with(|__s| __s.capacity_);
            let mut old: Ptr<i8> = ({
                std_basic_string_char__ci__std_allocator_char__::__grow(
                    LvalueRef::bind(this.clone()),
                    (this.with(|__s| __s.size_)).wrapping_add(n),
                )
            });
            ({
                std_basic_string_char__ci__std_allocator_char__::__copy(
                    this.with(|__s| __s.data_.clone())
                        .offset((this.with(|__s| __s.size_)) as isize),
                    (chars).clone(),
                    n,
                )
            });
            ({
                std_basic_string_char__ci__std_allocator_char__::__deallocate(
                    LvalueRef::bind(this.clone()),
                    (old).clone(),
                    old_capacity,
                )
            });
        } else {
            ({
                std_basic_string_char__ci__std_allocator_char__::__copy(
                    this.with(|__s| __s.data_.clone())
                        .offset((this.with(|__s| __s.size_)) as isize),
                    (chars).clone(),
                    n,
                )
            });
        }
        if (n != 0_usize) {
            ({
                std_basic_string_char__ci__std_allocator_char__::__set_size(
                    LvalueRef::bind(this.clone()),
                    (this.with(|__s| __s.size_)).wrapping_add(n),
                )
            });
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn c_str(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return ({
            std_basic_string_char__ci__std_allocator_char__::data_113(LvalueRef::bind(this.clone()))
        });
    }
    pub fn data_113(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return if !(this.with(|__s| __s.data_.clone())).is_null() {
            this.with(|__s| __s.data_.clone())
        } else {
            (field_ptr!(this, empty_))
        };
    }
    pub fn find_116(
        this: LvalueRef<Const<Self>>,
        mut chars: Ptr<i8>,
        mut pos: usize,
        mut n: usize,
    ) -> usize {
        let this = this.const_cast();
        'loop_: while (pos <= this.with(|__s| __s.size_))
            && (n <= (this.with(|__s| __s.size_)).wrapping_sub(pos))
        {
            'for_body: {
                if ({
                    std_basic_string_char__ci__std_allocator_char__::__has_at(
                        LvalueRef::bind(this.clone()),
                        pos,
                        (chars).clone(),
                        n,
                    )
                }) {
                    return pos;
                }
            }
            pos.prefix_inc();
        }
        return (18446744073709551615 as usize);
    }
    pub fn find_123(this: LvalueRef<Const<Self>>, mut chars: Ptr<i8>, mut pos: usize) -> usize {
        let this = this.const_cast();
        return ({
            std_basic_string_char__ci__std_allocator_char__::find_116(
                LvalueRef::bind(this.clone()),
                (chars).clone(),
                pos,
                ({ std_basic_string_char__ci__std_allocator_char__::__length((chars).clone()) }),
            )
        });
    }
    pub fn compare_147(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_basic_string_char__ci__std_allocator_char__>>,
    ) -> i32 {
        let this = this.const_cast();
        let other = other.const_cast();
        return ({
            std_basic_string_char__ci__std_allocator_char__::__compare(
                ({
                    std_basic_string_char__ci__std_allocator_char__::data_113(LvalueRef::bind(
                        this.clone(),
                    ))
                }),
                this.with(|__s| __s.size_),
                ({
                    std_basic_string_char__ci__std_allocator_char__::data_113(LvalueRef::bind(
                        (other).clone(),
                    ))
                }),
                other.with(|__s| __s.size_),
            )
        });
    }
    fn __length(mut chars: Ptr<i8>) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while !({ ci::eq((elem!(chars, n).read()), 0_i8) }) {
            n.prefix_inc();
        }
        return n;
    }
    fn __copy(mut to: Ptr<i8>, mut from: Ptr<i8>, mut n: usize) {
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < n) {
                'for_body: {
                    elem!(to, i).write((elem!(from, i).read()));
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
                    if ({ ci::lt((elem!(a, i).read()), (elem!(b, i).read())) }) {
                        return -1_i32;
                    }
                    if ({ ci::lt((elem!(b, i).read()), (elem!(a, i).read())) }) {
                        return 1;
                    }
                }
                i.prefix_inc();
            }
        }
        return if (a_n < b_n) {
            -1_i32
        } else {
            if (a_n > b_n) { 1 } else { 0 }
        };
    }
    fn __concat(
        __return: Ptr<std_basic_string_char__ci__std_allocator_char__>,
        mut a: Ptr<i8>,
        mut a_n: usize,
        mut b: Ptr<i8>,
        mut b_n: usize,
    ) {
        object!(
            string,
            std_basic_string_char__ci__std_allocator_char__::constructor_1()
        );
        ({
            std_basic_string_char__ci__std_allocator_char__::reserve_44(
                LvalueRef::bind(string.as_pointer()),
                (a_n).wrapping_add(b_n),
            )
        });
        ({
            std_basic_string_char__ci__std_allocator_char__::append_56(
                LvalueRef::bind(string.as_pointer()),
                (a).clone(),
                a_n,
            )
        });
        ({
            std_basic_string_char__ci__std_allocator_char__::append_56(
                LvalueRef::bind(string.as_pointer()),
                (b).clone(),
                b_n,
            )
        });
        std_basic_string_char__ci__std_allocator_char__::constructor_4(
            __return.clone(),
            RvalueRef::bind(string.as_pointer()),
        );
        return;
    }
    fn __set_size(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        field!(this, size_).write(n);
        if !(this.with(|__s| __s.data_.clone())).is_null() {
            elem!(this.with(|__s| __s.data_.clone()), n).write(0_i8);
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
        if (n
            > ({
                std_basic_string_char__ci__std_allocator_char__::max_size(LvalueRef::bind(
                    this.clone(),
                ))
            }))
        {
            std::process::abort();
        }
        return if (n
            < (2_usize).wrapping_mul(
                ({
                    std_basic_string_char__ci__std_allocator_char__::capacity(LvalueRef::bind(
                        this.clone(),
                    ))
                }),
            ))
            && (n > (anon_37___local as usize))
        {
            (2_usize).wrapping_mul(
                ({
                    std_basic_string_char__ci__std_allocator_char__::capacity(LvalueRef::bind(
                        this.clone(),
                    ))
                }),
            )
        } else {
            n
        };
    }
    fn __grow(this: LvalueRef<Self>, mut n: usize) -> Ptr<i8> {
        let this = this.as_pointer();
        let mut capacity: usize = ({
            std_basic_string_char__ci__std_allocator_char__::__next_capacity(
                LvalueRef::bind(this.clone()),
                n,
            )
        });
        let mut grown: Ptr<i8> = ({
            std_basic_string_char__ci__std_allocator_char__::__allocate(
                LvalueRef::bind(this.clone()),
                capacity,
            )
        });
        ({
            std_basic_string_char__ci__std_allocator_char__::__copy(
                (grown).clone(),
                this.with(|__s| __s.data_.clone()),
                this.with(|__s| __s.size_),
            )
        });
        field!(this, capacity_).write(capacity);
        let mut old: Ptr<i8> = this.with(|__s| __s.data_.clone());
        field!(this, data_).write((grown).clone());
        return old;
    }
    fn __reallocate(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        let mut moved: Ptr<i8> = ({
            std_basic_string_char__ci__std_allocator_char__::__allocate(
                LvalueRef::bind(this.clone()),
                n,
            )
        });
        ({
            std_basic_string_char__ci__std_allocator_char__::__copy(
                (moved).clone(),
                this.with(|__s| __s.data_.clone()),
                this.with(|__s| __s.size_),
            )
        });
        ({
            std_basic_string_char__ci__std_allocator_char__::__deallocate(
                LvalueRef::bind(this.clone()),
                this.with(|__s| __s.data_.clone()),
                this.with(|__s| __s.capacity_),
            )
        });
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
            'loop_: while (i < n) {
                'for_body: {
                    if !({
                        ci::eq(
                            (elem!(this.with(|__s| __s.data_.clone()), (pos).wrapping_add(i))
                                .read()),
                            (elem!(chars, i).read()),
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
}
impl Destructible for std_basic_string_char__ci__std_allocator_char__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({
            std_basic_string_char__ci__std_allocator_char__::__deallocate(
                LvalueRef::bind(this.clone()),
                this.with(|__s| __s.data_.clone()),
                this.with(|__s| __s.capacity_),
            )
        });
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct ci {}
impl ci {
    pub fn eq(mut a: i8, mut b: i8) -> bool {
        return (libcc2rs::ctype::tolower((a as i32)) == libcc2rs::ctype::tolower((b as i32)));
    }
    pub fn lt(mut a: i8, mut b: i8) -> bool {
        return (libcc2rs::ctype::tolower((a as i32)) < libcc2rs::ctype::tolower((b as i32)));
    }
    pub fn compare(mut a: Ptr<i8>, mut b: Ptr<i8>, mut n: usize) -> i32 {
        'loop_: while (n.postfix_dec() != 0) {
            'for_body: {
                if ({ ci::lt((a.read()), (b.read())) }) {
                    return -1_i32;
                }
                if ({ ci::lt((b.read()), (a.read())) }) {
                    return 1;
                }
            }
            {
                a.prefix_inc();
                b.prefix_inc()
            };
        }
        return 0;
    }
    pub fn find(mut s: Ptr<i8>, mut n: usize, c: LvalueRef<Const<i8>>) -> Ptr<i8> {
        let c = c.const_cast();
        'loop_: while (n.postfix_dec() != 0) {
            'for_body: {
                if ({ ci::eq((s.read()), (c.read())) }) {
                    return s;
                }
            }
            s.prefix_inc();
        }
        return Ptr::<i8>::null();
    }
}
pub fn cx_38() -> usize {
    object!(
        s,
        (std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__),
        |s| {
            temporary!(__tmp_13: Value<CxxAllocator<u32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::constructor_10(s.clone(), Ptr::<u32 >::from_string_literal(&[97 as u32 , 98 as u32 , 99 as u32 , 0 as u32 , ] ) , LvalueRef::bind(temporary!(__tmp_13 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) ))
        }
    );
    std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__ :: operator_add_assign_66 ( LvalueRef::bind(s .as_pointer() ) , Ptr::<u32 >::from_string_literal(&[100 as u32 , 101 as u32 , 102 as u32 , 0 as u32 , ] ) , ) ;
    return ({
        std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::find_124(
            LvalueRef::bind(s.as_pointer()),
            (101 as u32),
            0_usize,
        )
    })
    .wrapping_add(
        ({
            std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::size(
                LvalueRef::bind(s.as_pointer()),
            )
        }),
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    const _: () = assert!(true, "cx() == 10");;
    object!(a, (std_basic_string_char__ci__std_allocator_char__), |a| {
        temporary!(__tmp_14: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_basic_string_char__ci__std_allocator_char__::constructor_10(
            a.clone(),
            Ptr::<i8>::from_string_literal(b"Hello"),
            LvalueRef::bind(temporary!(
                __tmp_14 = Rc::new(RefCell::new(CxxAllocator::zero_init()))
            )),
        )
    });
    object!(b, (std_basic_string_char__ci__std_allocator_char__), |b| {
        temporary!(__tmp_15: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_basic_string_char__ci__std_allocator_char__::constructor_10(
            b.clone(),
            Ptr::<i8>::from_string_literal(b"hELLO"),
            LvalueRef::bind(temporary!(
                __tmp_15 = Rc::new(RefCell::new(CxxAllocator::zero_init()))
            )),
        )
    });
    {
        temporary!(__tmp_16: Value<std_basic_string_char__ci__std_allocator_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d %d %zu %s\n",
            (({
                operator_eq_35(
                    LvalueRef::bind(a.as_pointer()),
                    LvalueRef::bind(b.as_pointer()),
                )
            }) as i32),
            (libcc2rs::is_lt(
                ({
                    operator_cmp_36(
                        LvalueRef::bind(a.as_pointer()),
                        LvalueRef::bind(b.as_pointer()),
                    )
                })
            ) as i32),
            ({
                std_basic_string_char__ci__std_allocator_char__::find_123(
                    LvalueRef::bind(a.as_pointer()),
                    Ptr::<i8>::from_string_literal(b"LL"),
                    0_usize,
                )
            }),
            ({
                std_basic_string_char__ci__std_allocator_char__::c_str(LvalueRef::bind(temporary!(
                    __tmp_16,
                    operator_add_34(
                        __tmp_16.as_pointer(),
                        LvalueRef::bind(a.as_pointer()),
                        LvalueRef::bind(b.as_pointer()),
                    )
                )))
            })
        )
    };
    object!(
        u,
        (std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__),
        |u| {
            temporary!(__tmp_17: Value<CxxAllocator<u8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::constructor_10(u.clone(), Ptr::<u8 >::from_string_literal(&[104 as u8 , 195 as u8 , 169 as u8 , 0 as u8 , ] ) , LvalueRef::bind(temporary!(__tmp_17 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) ))
        }
    );
    printf!(
        b"%zu %s\n",
        ({
            std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::size(
                LvalueRef::bind(u.as_pointer()),
            )
        }),
        ({
            std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::c_str(
                LvalueRef::bind(u.as_pointer()),
            )
        })
        .reinterpret_cast::<i8>()
    );
    object!(
        v,
        std_basic_string_view_wchar_t__std_char_traits_wchar_t__::constructor_4(
            Ptr::<i32>::from_string_literal(&[
                118 as i32, 105 as i32, 101 as i32, 119 as i32, 0 as i32,
            ])
        )
    );
    object!(
        w,
        (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__),
        |w| {
            temporary!(__tmp_18: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_14_2(w.clone(), LvalueRef::bind(v .as_pointer() ), LvalueRef::bind(temporary!(__tmp_18 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) ))
        }
    );
    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ :: operator_add_assign_69_class_std_basic_string_view_wchar_t_ ( LvalueRef::bind(w .as_pointer() ) , LvalueRef ::bind ( v .as_pointer() ) , ) ;
    {
        temporary!(__tmp_19: Value<std_basic_string_view_wchar_t__std_char_traits_wchar_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_19 = Rc::new(RefCell::new(
                    ({
                        std_basic_string_view_wchar_t__std_char_traits_wchar_t__::substr(
                            LvalueRef::bind(v.as_pointer()),
                            1_usize,
                            (18446744073709551615 as usize),
                        )
                    })
                ))
            );
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ :: operator_assign_22_class_std_basic_string_view_wchar_t_ ( LvalueRef::bind(w .as_pointer() ) , LvalueRef ::bind ( __tmp_19.as_pointer() ) , )
        })
    };
    printf!(
        b"%zu %d %d %d\n",
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::size(
                LvalueRef::bind(w.as_pointer()),
            )
        }),
        (({
            operator_eq_11(
                ({
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::to_std_basic_string_view_wchar_t__std_char_traits_wchar_t__ ( LvalueRef::bind(w .as_pointer() ) , )
                }),
                ({
                    operator_literal_sv_17(
                        Ptr::<i32>::from_string_literal(&[
                            105 as i32, 101 as i32, 119 as i32, 0 as i32,
                        ]),
                        3_usize,
                    )
                }),
            )
        }) as i32),
        (({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::starts_with_158 ( LvalueRef::bind(w .as_pointer() ) , Ptr::<i32 >::from_string_literal(&[105 as i32 , 101 as i32 , 0 as i32 , ] ) , )
        }) as i32),
        (({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::ends_with_160 ( LvalueRef::bind(w .as_pointer() ) , ( 120 as i32 ) , )
        }) as i32)
    );
    object!(
        x,
        (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__),
        |x| {
            temporary!(__tmp_20: Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_20,
                    ({
                        literal_s_39(
                            __tmp_20.as_pointer(),
                            Ptr::<i32>::from_string_literal(&[113 as i32, 0 as i32]),
                            1_usize,
                        )
                    })
                );
                operator_add_19(
                    x.clone(),
                    RvalueRef::bind(__tmp_20.as_pointer()),
                    Ptr::<i32>::from_string_literal(&[114 as i32, 0 as i32]),
                )
            })
        }
    );
    let back: Value<std_basic_string_view_wchar_t__std_char_traits_wchar_t__> = Rc::new(
        RefCell::new(
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::to_std_basic_string_view_wchar_t__std_char_traits_wchar_t__ ( LvalueRef::bind(x .as_pointer() ) , )
            }),
        ),
    );
    printf!(
        b"%zu %zu\n",
        ({
            std_basic_string_view_wchar_t__std_char_traits_wchar_t__::size(LvalueRef::bind(
                back.as_pointer(),
            ))
        }),
        libcc2rs::wide(
            &({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::c_str(
                    LvalueRef::bind(x.as_pointer()),
                )
            })
        )
        .len()
    );
    {
        temporary!(__tmp_22: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_21: Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_23: Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d %d\n",
            ({
                temporary!(__tmp_21, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_10(__tmp_21.as_pointer(), Ptr::<i32 >::from_string_literal(&[52 as i32 , 50 as i32 , 0 as i32 , ] ) , LvalueRef::bind(temporary!(__tmp_22 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) )) );
                stoi_40(
                    LvalueRef::bind(__tmp_21.as_pointer()),
                    Ptr::<usize>::null(),
                    10,
                )
            }),
            (({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::size(
                    LvalueRef::bind(temporary!(
                        __tmp_23,
                        ({ to_wstring_41(__tmp_23.as_pointer(), -17_i32,) })
                    )),
                )
            }) as i32)
        )
    };
    {
        temporary!(__tmp_25: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_24: Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%g\n",
            ({
                temporary!(__tmp_24, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_10(__tmp_24.as_pointer(), Ptr::<i32 >::from_string_literal(&[50 as i32 , 46 as i32 , 53 as i32 , 120 as i32 , 0 as i32 , ] ) , LvalueRef::bind(temporary!(__tmp_25 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) )) );
                stod_42(LvalueRef::bind(__tmp_24.as_pointer()), Ptr::<usize>::null())
            })
        )
    };
    {
        temporary!(__tmp_26: Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!( b"%d\n" , ((( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ :: operator_index_48 ( LvalueRef::bind(temporary!(__tmp_26, ( { to_wstring_43 ( __tmp_26.as_pointer() , 3.5_f64 , ) } ) )) , 2_usize , ) } ) ).as_pointer().read()) )
    };
    let r: Value<libcc2rs::StrongOrdering> = Rc::new(RefCell::new({
        temporary!(__tmp_27: Value<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_28: Value<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_27,
                ({
                    literal_s_44(
                        __tmp_27.as_pointer(),
                        Ptr::<u16>::from_string_literal(&[97 as u16, 98 as u16, 0 as u16]),
                        2_usize,
                    )
                })
            );
            temporary!(
                __tmp_28,
                ({
                    literal_s_44(
                        __tmp_28.as_pointer(),
                        Ptr::<u16>::from_string_literal(&[97 as u16, 99 as u16, 0 as u16]),
                        2_usize,
                    )
                })
            );
            operator_cmp_23(
                LvalueRef::bind(__tmp_27.as_pointer()),
                LvalueRef::bind(__tmp_28.as_pointer()),
            )
        })
    }));
    {
        temporary!(__tmp_29: Value<std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_31: Value<CxxAllocator<u16> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_30: Value<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_32: Value<std_hash_std_basic_string_view_char16_t__std_char_traits_char16_t___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_33: Value<std_basic_string_view_char16_t__std_char_traits_char16_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d %d\n",
            ((libcc2rs::is_lt(({ (*r.borrow()) }))) as i32),
            ((({
                temporary!(__tmp_30, std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_10(__tmp_30.as_pointer(), Ptr::<u16 >::from_string_literal(&[97 as u16 , 98 as u16 , 0 as u16 , ] ) , LvalueRef::bind(temporary!(__tmp_31 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) )) );
                std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___ :: operator_call_1_class_std_basic_string_char_ ( LvalueRef::bind(temporary!(__tmp_29 = Rc::new(RefCell::new(<std_hash_std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t___ >::default() )))) , LvalueRef ::bind ( __tmp_30.as_pointer() ) , )
            }) == ({
                temporary!(
                    __tmp_33,
                    std_basic_string_view_char16_t__std_char_traits_char16_t__::constructor_4(
                        __tmp_33.as_pointer(),
                        Ptr::<u16>::from_string_literal(&[97 as u16, 98 as u16, 0 as u16,])
                    )
                );
                std_hash_std_basic_string_view_char16_t__std_char_traits_char16_t___ :: operator_call ( LvalueRef::bind(temporary!(__tmp_32 = Rc::new(RefCell::new(<std_hash_std_basic_string_view_char16_t__std_char_traits_char16_t___ >::default() )))) , LvalueRef ::bind ( __tmp_33.as_pointer() ) , )
            })) as i32)
        )
    };
    {
        temporary!(__tmp_34: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_34 = Rc::new(RefCell::new((113 as i32))));
            basic_string_std_erase_45(
                LvalueRef::bind(x.as_pointer()),
                LvalueRef::bind(__tmp_34.as_pointer()),
            )
        })
    };
    printf!(
        b"%zu\n",
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::size(
                LvalueRef::bind(x.as_pointer()),
            )
        })
    );
    0
}
pub fn basic_string_std_erase_45(
    self_: LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    value: LvalueRef<Const<i32>>,
) -> usize {
    let self_ = self_.as_pointer();
    let value = value.const_cast();
    let mut kept: usize = 0_usize;
    {
        let mut i: usize = 0_usize;
        'loop_: while ({ i } < {
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::size(
                    LvalueRef::bind((self_).clone()),
                )
            })
        }) {
            'for_body: {
                if !({
                    ((( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ :: operator_index_48 ( LvalueRef::bind((self_ ).clone()) , i , ) } ) ).as_pointer().read())
                } == { (value.read()) })
                {
                    let __rhs = ((( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ :: operator_index_48 ( LvalueRef::bind((self_ ).clone()) , i , ) } ) ).as_pointer().read()) ;
                    (( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ :: operator_index_48 ( LvalueRef::bind((self_ ).clone()) , kept , ) } ) ).as_pointer() .write( __rhs ) ;
                    kept.prefix_inc();
                }
            }
            i.prefix_inc();
        }
    }
    let mut erased: usize = ((({
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::size(
            LvalueRef::bind((self_).clone()),
        )
    }) as u64)
        .wrapping_sub((kept as u64)) as usize);
    ({
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::resize_42(
            LvalueRef::bind((self_).clone()),
            kept,
        )
    });
    return erased;
}
pub fn stod_46(string: LvalueRef<Const<Vec<i8>>>, mut end: Ptr<usize>) -> f64 {
    let string = string.const_cast();
    let mut begin: Ptr<i8> = (string.decay());
    let after: Value<Ptr<i8>> = Rc::new(RefCell::new(Ptr::<i8>::null()));
    let mut saved: i32 = (libcc2rs::cpp2rust_errno().read());
    libcc2rs::cpp2rust_errno().write(0);
    let mut value: f64 = libcc2rs::c_strtod(((begin).clone()), (after.as_pointer()));
    if ({ (*after.borrow()).clone() } == { (begin).clone() }) {
        std::process::abort();
    }
    if ((libcc2rs::cpp2rust_errno().read()) == libc::ERANGE) {
        std::process::abort();
    }
    libcc2rs::cpp2rust_errno().write(saved);
    if !((end).is_null()) {
        end.write({ ((((*after.borrow()).clone() - (begin).clone()) as i64) as usize) });
    }
    return value;
}
pub fn stoi_47(string: LvalueRef<Const<Vec<i8>>>, mut end: Ptr<usize>, mut base: i32) -> i32 {
    let string = string.const_cast();
    let mut begin: Ptr<i8> = (string.decay());
    let after: Value<Ptr<i8>> = Rc::new(RefCell::new(Ptr::<i8>::null()));
    let mut saved: i32 = (libcc2rs::cpp2rust_errno().read());
    libcc2rs::cpp2rust_errno().write(0);
    let mut value: i64 = libcc2rs::c_strtol(((begin).clone()), (after.as_pointer()), (base));
    if ({ (*after.borrow()).clone() } == { (begin).clone() }) {
        std::process::abort();
    }
    if ((libcc2rs::cpp2rust_errno().read()) == libc::ERANGE) || (value != ((value as i32) as i64)) {
        std::process::abort();
    }
    libcc2rs::cpp2rust_errno().write(saved);
    if !((end).is_null()) {
        end.write({ ((((*after.borrow()).clone() - (begin).clone()) as i64) as usize) });
    }
    return (value as i32);
}
pub fn narrow_number_48(
    __return: Ptr<Vec<i8>>,
    string: LvalueRef<
        Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
) {
    let string = string.const_cast();
    let chars: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_chars = DestroyGuard::new(&chars);
    {
        let __begin2: Value<Ptr<i32>> = Rc::new(RefCell::new(
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_25 ( LvalueRef::bind((string ).clone()) , )
            }),
        ));
        let __end2: Value<Ptr<i32>> = Rc::new(RefCell::new(
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::end_27(
                    LvalueRef::bind((string).clone()),
                )
            }),
        ));
        'loop_: for _ in Iterator::new(
            (__begin2.as_pointer()).bind_lvalue(),
            (__end2.as_pointer()).bind_lvalue_const(),
        ) {
            let mut c: i32 = ((*__begin2.borrow()).read());
            {
                let mut __tmp_35 = {
                    if (c > 0) && (c < 128) {
                        (c as i8)
                    } else {
                        ('?' as i8)
                    }
                };
                chars.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push((__tmp_35));
                    (*__b0).push(0)
                })
            };
        }
    }
    __return.write((*chars.borrow_mut()).take_chars());
    return;
}
pub fn widen_number_49(
    __return: Ptr<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    string: LvalueRef<Const<Vec<i8>>>,
) {
    let string = string.const_cast();
    object!(
        chars,
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1(
        )
    );
    {
        let __begin2: Value<RandomAccessIterator<i8>> =
            Rc::new(RefCell::new(RandomAccessIterator::Vec((string.decay()))));
        let __end2: Value<RandomAccessIterator<i8>> = Rc::new(RefCell::new(
            RandomAccessIterator::Vec((string.decay()).to_last()),
        ));
        'loop_: for _ in Iterator::new(
            (__begin2.as_pointer()).bind_lvalue(),
            (__end2.as_pointer()).bind_lvalue_const(),
        ) {
            let mut c: i8 =
                ((Indirection::indirection((__begin2.as_pointer()).bind_lvalue_const()))
                    .const_cast()
                    .read());
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back ( LvalueRef::bind(chars .as_pointer() ) , ( c as i32 ) , )
            });
        }
    }
    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_4(
        __return.clone(),
        RvalueRef::bind(chars.as_pointer()),
    );
    return;
}
pub fn stod_42(
    string: LvalueRef<
        Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
    mut end: Ptr<usize>,
) -> f64 {
    let string = string.const_cast();
    return {
        temporary!(__tmp_36: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_36,
                ({ narrow_number_48(__tmp_36.as_pointer(), LvalueRef::bind((string).clone()),) })
            );
            stod_46(LvalueRef::bind(__tmp_36.as_pointer()), end)
        })
    };
}
pub fn stoi_40(
    string: LvalueRef<
        Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
    mut end: Ptr<usize>,
    mut base: i32,
) -> i32 {
    let string = string.const_cast();
    return {
        temporary!(__tmp_37: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_37,
                ({ narrow_number_48(__tmp_37.as_pointer(), LvalueRef::bind((string).clone()),) })
            );
            stoi_47(LvalueRef::bind(__tmp_37.as_pointer()), end, base)
        })
    };
}
pub fn to_wstring_41(
    __return: Ptr<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    mut value: i32,
) {
    {
        temporary!(__tmp_38: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_38 = Rc::new(RefCell::new(
                    (value)
                        .format_into(&mut std::fmt::NumBuffer::new())
                        .bytes()
                        .map(|__b| __b as i8)
                        .chain([0])
                        .collect::<Vec<_>>()
                ))
            );
            widen_number_49(__return.clone(), LvalueRef::bind(__tmp_38.as_pointer()))
        })
    };
    return;
}
pub fn to_wstring_43(
    __return: Ptr<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    mut value: f64,
) {
    {
        temporary!(__tmp_39: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_39 = Rc::new(RefCell::new(
                    libcc2rs::format_c(b"%f", &[VaArg::Double((value) as f64)])
                        .into_iter()
                        .map(|__b| __b as i8)
                        .chain([0])
                        .collect::<Vec<_>>()
                ))
            );
            widen_number_49(__return.clone(), LvalueRef::bind(__tmp_39.as_pointer()))
        })
    };
    return;
}
pub fn literal_s_39(
    __return: Ptr<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    mut chars: Ptr<i32>,
    mut n: usize,
) {
    {
        temporary!(__tmp_40: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_9(
            __return.clone(),
            (chars).clone(),
            n,
            LvalueRef::bind(temporary!(
                __tmp_40 = Rc::new(RefCell::new(CxxAllocator::zero_init()))
            )),
        )
    };
    return;
}
pub fn literal_s_44(
    __return: Ptr<std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__>,
    mut chars: Ptr<u16>,
    mut n: usize,
) {
    {
        temporary!(__tmp_41: Value<CxxAllocator<u16> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::constructor_9(__return.clone(), (chars ).clone() , n , LvalueRef::bind(temporary!(__tmp_41 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) ))
    };
    return;
}
pub fn char_traits_eq_2(a: LvalueRef<Const<i32>>, b: LvalueRef<Const<i32>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ (a.read()) } == { (b.read()) });
}
pub fn char_traits_eq_5(a: LvalueRef<Const<u16>>, b: LvalueRef<Const<u16>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ ((a.read()) as i32) } == { ((b.read()) as i32) });
}
pub fn char_traits_eq_28(a: LvalueRef<Const<u32>>, b: LvalueRef<Const<u32>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ (a.read()) } == { (b.read()) });
}
pub fn char_traits_eq_32(a: LvalueRef<Const<u8>>, b: LvalueRef<Const<u8>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ ((a.read()) as i32) } == { ((b.read()) as i32) });
}
pub fn char_traits_lt_1(a: LvalueRef<Const<i32>>, b: LvalueRef<Const<i32>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return ({ (a.read()) } < { (b.read()) });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn char_traits_lt_4(a: LvalueRef<Const<u16>>, b: LvalueRef<Const<u16>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return ({ ((a.read()) as i32) } < { ((b.read()) as i32) });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn char_traits_lt_7(a: LvalueRef<Const<u32>>, b: LvalueRef<Const<u32>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return ({ (a.read()) } < { (b.read()) });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn char_traits_lt_9(a: LvalueRef<Const<u8>>, b: LvalueRef<Const<u8>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return ({ ((a.read()) as i32) } < { ((b.read()) as i32) });
    }
    panic!("ub: non-void function does not return a value")
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
impl CopyAssignable
    for std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__
{
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::copy_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__
{
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_char16_t__std_char_traits_char16_t___std_allocator_char16_t__::move_assign is never defined"
        )
    }
}
impl CopyAssignable
    for std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__
{
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::copy_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__
{
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_char32_t__std_char_traits_char32_t___std_allocator_char32_t__::move_assign is never defined"
        )
    }
}
impl CopyAssignable
    for std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__
{
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::copy_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__
{
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_char8_t__std_char_traits_char8_t___std_allocator_char8_t__::move_assign is never defined"
        )
    }
}
impl CopyAssignable for std_basic_string_char__ci__std_allocator_char__ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_char__ci__std_allocator_char__::copy_assign is never defined"
        )
    }
}
impl MoveAssignable for std_basic_string_char__ci__std_allocator_char__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_char__ci__std_allocator_char__::move_assign is never defined"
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
    let _ = npos_0.with(|_| ());
    let _ = npos_18.with(|_| ());
    let _ = npos_22.with(|_| ());
    let _ = npos_25.with(|_| ());
    let _ = npos_29.with(|_| ());
    let _ = npos_33.with(|_| ());
}
