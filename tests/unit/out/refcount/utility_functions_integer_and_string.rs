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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___ptr_traits_ptr_to_int_ptr__int__false_ {}
impl std___ptr_traits_ptr_to_int_ptr__int__false_ {
    pub fn pointer_to(r_: LvalueRef<i32>) -> Ptr<i32> {
        let r_ = r_.as_pointer();
        return (r_).clone();
    }
}
thread_local!(
    pub static in_place_index_0: Value<std_in_place_index_t_0_> =
        Rc::new(RefCell::new(<std_in_place_index_t_0_>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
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
#[is_three_way_comparable]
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
pub fn cmp_equal_1(mut t_: i32, mut u_: u32) -> bool {
    const _: () = assert!(true, "__is_standard_integer<_Tp>::value");;
    const _: () = assert!(true, "__is_standard_integer<_Up>::value");;
    {
        {
            return (t_ >= 0) && ((t_ as u32) == u_);
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub fn cmp_not_equal_2(mut t_: i32, mut u_: u32) -> bool {
    return !({ cmp_equal_1(t_, u_) });
}
pub fn cmp_less_3(mut t_: i32, mut u_: u32) -> bool {
    const _: () = assert!(true, "__is_standard_integer<_Tp>::value");;
    const _: () = assert!(true, "__is_standard_integer<_Up>::value");;
    {
        {
            return (t_ < 0) || ((t_ as u32) < u_);
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub fn cmp_less_4(mut t_: u32, mut u_: i32) -> bool {
    const _: () = assert!(true, "__is_standard_integer<_Tp>::value");;
    const _: () = assert!(true, "__is_standard_integer<_Up>::value");;
    {
        {
            return (u_ >= 0) && (t_ < (u_ as u32));
        }
    }
    panic!("ub: non-void function does not return a value")
}
pub fn cmp_greater_5(mut t_: i32, mut u_: u32) -> bool {
    return { cmp_less_4(u_, t_) };
}
pub fn cmp_less_equal_6(mut t_: i32, mut u_: u32) -> bool {
    return !({ cmp_less_4(u_, t_) });
}
pub fn cmp_greater_equal_7(mut t_: i32, mut u_: u32) -> bool {
    return !({ cmp_less_3(t_, u_) });
}
pub fn in_range_8(mut t_: i32) -> bool {
    const _: () = assert!(true, "__is_standard_integer<_Res>::value");;
    const _: () = assert!(true, "__is_standard_integer<_Tp>::value");;
    {
        return (((-128 as i8) as i32) <= t_) && (t_ <= ((127 as i8) as i32));
    }
    panic!("ub: non-void function does not return a value")
}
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
    pub fn compare_29(
        this: LvalueRef<Const<Self>>,
        mut other: std_basic_string_view_wchar_t__std_char_traits_wchar_t__,
    ) -> i32 {
        let this = this.const_cast();
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < field!(this, size_).read()) && (i < other.size_) {
                'for_body: {
                    if {
                        char_traits_lt_10(
                            LvalueRef::bind(field!(this, data_).cloned().offset((i) as isize)),
                            LvalueRef::bind(other.data_.offset((i) as isize)),
                        )
                    } {
                        return -1_i32;
                    }
                    if {
                        char_traits_lt_10(
                            LvalueRef::bind(other.data_.offset((i) as isize)),
                            LvalueRef::bind(field!(this, data_).cloned().offset((i) as isize)),
                        )
                    } {
                        return 1;
                    }
                }
                i.prefix_inc();
            }
        }
        return if field!(this, size_).read() < other.size_ {
            -1_i32
        } else {
            if field!(this, size_).read() > other.size_ {
                1
            } else {
                0
            }
        };
    }
}
pub fn operator_cmp_11(
    a: std_basic_string_view_wchar_t__std_char_traits_wchar_t__,
    mut b: std_basic_string_view_wchar_t__std_char_traits_wchar_t__,
) -> libcc2rs::StrongOrdering {
    let a: Value<std_basic_string_view_wchar_t__std_char_traits_wchar_t__> =
        Rc::new(RefCell::new(a));
    let mut order: i32 = {
        std_basic_string_view_wchar_t__std_char_traits_wchar_t__::compare_29(
            LvalueRef::bind(a.as_pointer()),
            (b).clone(),
        )
    };
    return if order < 0 {
        *libcc2rs::strong_ordering_less().upgrade().deref()
    } else {
        if order > 0 {
            *libcc2rs::strong_ordering_greater().upgrade().deref()
        } else {
            *libcc2rs::strong_ordering_equivalent().upgrade().deref()
        }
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
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_61_const_char_ptr_void ( LvalueRef::bind(this.clone()) , (first ).clone() , (last ).clone() , )
        };
    }
}
thread_local!(
    pub static npos_12: Value<usize> = Rc::new(RefCell::new(-1_i32 as usize));
);
pub fn operator_cmp_13(
    a: LvalueRef<
        Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
    b: LvalueRef<
        Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
) -> libcc2rs::StrongOrdering {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        operator_cmp_11(
            {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::to_std_basic_string_view_wchar_t__std_char_traits_wchar_t__ ( LvalueRef::bind((a ).clone()) , )
            },
            {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::to_std_basic_string_view_wchar_t__std_char_traits_wchar_t__ ( LvalueRef::bind((b ).clone()) , )
            },
        )
    };
}
pub type anon_14 = usize;
pub const anon_14___local: anon_14 = 3;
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
        field!(this, data_).write(field!(other, data_).cloned());
        field!(this, size_).write(field!(other, size_).read());
        field!(this, capacity_).write(field!(other, capacity_).read());
        field!(this, empty_).write(0_i32);
        field!(this, allocator_).write(Default::default());
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__release(
                LvalueRef::bind((other).clone()),
            )
        };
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
    pub fn to_std_basic_string_view_wchar_t__std_char_traits_wchar_t__(
        this: LvalueRef<Const<Self>>,
    ) -> std_basic_string_view_wchar_t__std_char_traits_wchar_t__ {
        let this = this.const_cast();
        return {
            let __v: Value<std_basic_string_view_wchar_t__std_char_traits_wchar_t__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_basic_string_view_wchar_t__std_char_traits_wchar_t__::constructor_3(
                __v.as_pointer(),
                {
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind(this.clone()) , )
                },
                field!(this, size_).read(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn begin_25(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113(
                LvalueRef::bind(this.clone()),
            )
        };
    }
    pub fn end_27(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113(
                LvalueRef::bind(this.clone()),
            )
        })
        .offset((field!(this, size_).read()) as isize);
    }
    pub fn max_size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return (((18446744073709551615 as usize).wrapping_div(2_usize) as u64)
            .wrapping_div(::std::mem::size_of::<i32>() as u64) as u64)
            .wrapping_sub(1_u64) as usize;
    }
    pub fn capacity(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return if field!(this, capacity_).read() > (anon_14___local as usize) {
            field!(this, capacity_).read()
        } else {
            anon_14___local as usize
        };
    }
    pub fn resize_41(this: LvalueRef<Self>, mut n: usize, mut c: i32) {
        let this = this.as_pointer();
        if n > field!(this, size_).read() {
            {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_60 ( LvalueRef::bind(this.clone()) , ( n ) . wrapping_sub ( field!(this , size_).read() ) , c , )
            };
        } else {
            {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size ( LvalueRef::bind(this.clone()) , n , )
            };
        }
    }
    pub fn resize_42(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::resize_41(
                LvalueRef::bind(this.clone()),
                n,
                0_i32,
            )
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
    fn __length(mut chars: Ptr<i32>) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_0: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !({
                temporary!(__tmp_0 = Rc::new(RefCell::new(0_i32)));
                char_traits_eq_15(
                    LvalueRef::bind(chars.offset((n) as isize)),
                    LvalueRef::bind(__tmp_0.as_pointer()),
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
    fn __data(this: LvalueRef<Self>) -> Ptr<i32> {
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
            elem!(field!(this, data_).cloned(), n).write(0_i32);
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
        })) && (n > (anon_14___local as usize))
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
    pub fn __resize_and_overwrite_43_class__lambda_at__usr_lib_gcc_x86_64neglinuxneggnu_14_____________include_c___14_bits_basic_string_h_4535_9_(
        this: LvalueRef<Self>,
        mut n: usize,
        f: FnPtr<fn(Ptr<i32>, i32) -> i32>,
    ) {
        let this = this.as_pointer();
        let f: Value<FnPtr<fn(Ptr<i32>, i32) -> i32>> = Rc::new(RefCell::new(f));
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::resize_42(
                LvalueRef::bind(this.clone()),
                n,
            )
        };
        {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size(
                LvalueRef::bind(this.clone()),
                {
                    ({
                        (*f.borrow()) .call (   { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__data ( LvalueRef::bind(this.clone()) , ) }   ,   n as i32   , )
                    }) as usize
                },
            )
        };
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
pub fn integers_16() {
    printf!(
        b"%d%d%d%d%d%d%d\n",
        ({ cmp_less_3(-1_i32, 1_u32,) }) as i32,
        ({ cmp_greater_5(-1_i32, 1_u32,) }) as i32,
        ({ cmp_equal_1(1, 1_u32,) }) as i32,
        ({ cmp_not_equal_2(-1_i32, 2_u32,) }) as i32,
        ({ cmp_less_equal_6(1, 1_u32,) }) as i32,
        ({ cmp_greater_equal_7(1, 1_u32,) }) as i32,
        ({ in_range_8(300,) }) as i32
    );
}
pub fn pointers_17() {
    let mut p: Ptr<i64> = Ptr::<i64>::null();
    let x: Value<i32> = Rc::new(RefCell::new(3));
    printf!(
        b"%d %d\n",
        ({
            std___ptr_traits_ptr_to_int_ptr__int__false_::pointer_to(LvalueRef::bind(
                x.as_pointer(),
            ))
        })
        .read(),
        ((p).is_null()) as i32
    );
    printf!(
        b"%d\n",
        (({ to_address_18(x.as_pointer(),) }) == (x.as_pointer())) as i32
    );
}
pub fn strings_19() {
    {
        temporary!(__tmp_1: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let mut __bytes = (temporary!(
                __tmp_1 = Rc::new(RefCell::new(
                    libcc2rs::format_c(b"%f", &[VaArg::Double((3.5_f64) as f64)])
                        .into_iter()
                        .map(|__b| __b as i8)
                        .chain([0])
                        .collect::<Vec<_>>()
                ))
            )
            .decay())
            .to_c_u8_bytes();
            __bytes.push(b'\n');
            match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                true => __bytes.len() as i32,
                false => -1,
            }
        }
    };
    {
        temporary!(__tmp_2: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let mut __bytes = (temporary!(
                __tmp_2 = Rc::new(RefCell::new(
                    libcc2rs::format_c(b"%f", &[VaArg::Double((2.5_f32) as f64)])
                        .into_iter()
                        .map(|__b| __b as i8)
                        .chain([0])
                        .collect::<Vec<_>>()
                ))
            )
            .decay())
            .to_c_u8_bytes();
            __bytes.push(b'\n');
            match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                true => __bytes.len() as i32,
                false => -1,
            }
        }
    };
    {
        temporary!(__tmp_3: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let mut __bytes =
                (temporary!(__tmp_3, { to_string_20(__tmp_3.as_pointer(), 1.25_f64,) }).decay())
                    .to_c_u8_bytes();
            __bytes.push(b'\n');
            match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                true => __bytes.len() as i32,
                false => -1,
            }
        }
    };
    {
        temporary!(__tmp_4: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let mut __bytes = (temporary!(
                __tmp_4 = Rc::new(RefCell::new(
                    u64::format_into(!0_u64, &mut std::fmt::NumBuffer::new())
                        .bytes()
                        .map(|__b| __b as i8)
                        .chain([0])
                        .collect::<Vec<_>>()
                ))
            )
            .decay())
            .to_c_u8_bytes();
            __bytes.push(b'\n');
            match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                true => __bytes.len() as i32,
                false => -1,
            }
        }
    };
    object!(
        w,
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__,
        |w| ({ to_wstring_21(w.clone(), -4.5_f64,) })
    );
    printf!(b"%ls\n", {
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::c_str(
            LvalueRef::bind(w.as_pointer()),
        )
    });
    {
        temporary!(__tmp_5: Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(b"%ls\n", {
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::c_str(
                LvalueRef::bind(temporary!(__tmp_5, {
                    to_wstring_22(__tmp_5.as_pointer(), 7_u32)
                })),
            )
        })
    };
    {
        temporary!(__tmp_7: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_6: Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_9: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_8: Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_11: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_10: Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_13: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_12: Value<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d %g %g %lu\n",
            {
                temporary!(__tmp_6, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_10(__tmp_6.as_pointer(), Ptr::<i32 >::from_string_literal(&[49 as i32 , 50 as i32 , 120 as i32 , 0 as i32 , ] ) , LvalueRef::bind(temporary!(__tmp_7 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) )) );
                stoi_23(
                    LvalueRef::bind(__tmp_6.as_pointer()),
                    Ptr::<usize>::null(),
                    10,
                )
            },
            {
                temporary!(__tmp_8, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_10(__tmp_8.as_pointer(), Ptr::<i32 >::from_string_literal(&[50 as i32 , 46 as i32 , 53 as i32 , 0 as i32 , ] ) , LvalueRef::bind(temporary!(__tmp_9 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) )) );
                stod_24(LvalueRef::bind(__tmp_8.as_pointer()), Ptr::<usize>::null())
            },
            {
                temporary!(__tmp_10, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_10(__tmp_10.as_pointer(), Ptr::<i32 >::from_string_literal(&[51 as i32 , 46 as i32 , 53 as i32 , 0 as i32 , ] ) , LvalueRef::bind(temporary!(__tmp_11 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) )) );
                stold_25(LvalueRef::bind(__tmp_10.as_pointer()), Ptr::<usize>::null())
            },
            {
                temporary!(__tmp_12, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_10(__tmp_12.as_pointer(), Ptr::<i32 >::from_string_literal(&[102 as i32 , 102 as i32 , 0 as i32 , ] ) , LvalueRef::bind(temporary!(__tmp_13 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) )) );
                stoul_26(
                    LvalueRef::bind(__tmp_12.as_pointer()),
                    Ptr::<usize>::null(),
                    16,
                )
            }
        )
    };
    let p: Value<usize> = Rc::new(RefCell::new(0_usize));
    {
        temporary!(__tmp_14: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%ld %zu\n",
            {
                temporary!(
                    __tmp_14 = Rc::new(RefCell::new({
                        let mut __bytes = (Ptr::<i8>::from_string_literal(b"77 a")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                );
                stol_27(LvalueRef::bind(__tmp_14.as_pointer()), p.as_pointer(), 10)
            },
            *p.borrow()
        )
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        integers_16()
    };
    {
        pointers_17()
    };
    {
        strings_19()
    };
    0
}
pub fn to_address_18(mut p: Ptr<i32>) -> Ptr<i32> {
    return p;
}
pub fn stod_28(string: LvalueRef<Const<Vec<i8>>>, mut end: Ptr<usize>) -> f64 {
    let string = string.const_cast();
    let mut begin: Ptr<i8> = string.decay();
    let after: Value<Ptr<i8>> = Rc::new(RefCell::new(Ptr::<i8>::null()));
    let mut saved: i32 = libcc2rs::cpp2rust_errno().read();
    libcc2rs::cpp2rust_errno().write(0);
    let mut value: f64 = libcc2rs::c_strtod((begin).clone(), after.as_pointer());
    if { (*after.borrow()).clone() } == { (begin).clone() } {
        std::process::abort();
    }
    if (libcc2rs::cpp2rust_errno().read()) == libc::ERANGE {
        std::process::abort();
    }
    libcc2rs::cpp2rust_errno().write(saved);
    if !((end).is_null()) {
        end.write({ (((*after.borrow()).clone() - (begin).clone()) as i64) as usize });
    }
    return value;
}
pub fn stold_29(string: LvalueRef<Const<Vec<i8>>>, mut end: Ptr<usize>) -> f64 {
    let string = string.const_cast();
    let mut begin: Ptr<i8> = string.decay();
    let after: Value<Ptr<i8>> = Rc::new(RefCell::new(Ptr::<i8>::null()));
    let mut saved: i32 = libcc2rs::cpp2rust_errno().read();
    libcc2rs::cpp2rust_errno().write(0);
    let mut value: f64 = libcc2rs::c_strtod((begin).clone(), after.as_pointer());
    if { (*after.borrow()).clone() } == { (begin).clone() } {
        std::process::abort();
    }
    if (libcc2rs::cpp2rust_errno().read()) == libc::ERANGE {
        std::process::abort();
    }
    libcc2rs::cpp2rust_errno().write(saved);
    if !((end).is_null()) {
        end.write({ (((*after.borrow()).clone() - (begin).clone()) as i64) as usize });
    }
    return value;
}
pub fn stol_27(string: LvalueRef<Const<Vec<i8>>>, mut end: Ptr<usize>, mut base: i32) -> i64 {
    let string = string.const_cast();
    let mut begin: Ptr<i8> = string.decay();
    let after: Value<Ptr<i8>> = Rc::new(RefCell::new(Ptr::<i8>::null()));
    let mut saved: i32 = libcc2rs::cpp2rust_errno().read();
    libcc2rs::cpp2rust_errno().write(0);
    let mut value: i64 = libcc2rs::c_strtol((begin).clone(), after.as_pointer(), base);
    if { (*after.borrow()).clone() } == { (begin).clone() } {
        std::process::abort();
    }
    if (libcc2rs::cpp2rust_errno().read()) == libc::ERANGE {
        std::process::abort();
    }
    libcc2rs::cpp2rust_errno().write(saved);
    if !((end).is_null()) {
        end.write({ (((*after.borrow()).clone() - (begin).clone()) as i64) as usize });
    }
    return value;
}
pub fn stoul_30(string: LvalueRef<Const<Vec<i8>>>, mut end: Ptr<usize>, mut base: i32) -> u64 {
    let string = string.const_cast();
    let mut begin: Ptr<i8> = string.decay();
    let after: Value<Ptr<i8>> = Rc::new(RefCell::new(Ptr::<i8>::null()));
    let mut saved: i32 = libcc2rs::cpp2rust_errno().read();
    libcc2rs::cpp2rust_errno().write(0);
    let mut value: u64 = libcc2rs::c_strtoul((begin).clone(), after.as_pointer(), base);
    if { (*after.borrow()).clone() } == { (begin).clone() } {
        std::process::abort();
    }
    if (libcc2rs::cpp2rust_errno().read()) == libc::ERANGE {
        std::process::abort();
    }
    libcc2rs::cpp2rust_errno().write(saved);
    if !((end).is_null()) {
        end.write({ (((*after.borrow()).clone() - (begin).clone()) as i64) as usize });
    }
    return value;
}
pub fn stoi_31(string: LvalueRef<Const<Vec<i8>>>, mut end: Ptr<usize>, mut base: i32) -> i32 {
    let string = string.const_cast();
    let mut begin: Ptr<i8> = string.decay();
    let after: Value<Ptr<i8>> = Rc::new(RefCell::new(Ptr::<i8>::null()));
    let mut saved: i32 = libcc2rs::cpp2rust_errno().read();
    libcc2rs::cpp2rust_errno().write(0);
    let mut value: i64 = libcc2rs::c_strtol((begin).clone(), after.as_pointer(), base);
    if { (*after.borrow()).clone() } == { (begin).clone() } {
        std::process::abort();
    }
    if ((libcc2rs::cpp2rust_errno().read()) == libc::ERANGE) || (value != ((value as i32) as i64)) {
        std::process::abort();
    }
    libcc2rs::cpp2rust_errno().write(saved);
    if !((end).is_null()) {
        end.write({ (((*after.borrow()).clone() - (begin).clone()) as i64) as usize });
    }
    return value as i32;
}
pub fn narrow_number_32(
    __return: Ptr<Vec<i8>>,
    string: LvalueRef<
        Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
) {
    let string = string.const_cast();
    let chars: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_chars = DestroyGuard::new(&chars);
    {
        let __begin2: Value<Ptr<i32>> = Rc::new(RefCell::new({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::begin_25(
                LvalueRef::bind((string).clone()),
            )
        }));
        let __end2: Value<Ptr<i32>> = Rc::new(RefCell::new({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::end_27(
                LvalueRef::bind((string).clone()),
            )
        }));
        'loop_: for _ in Iterator::new(
            (__begin2.as_pointer()).bind_lvalue(),
            (__end2.as_pointer()).bind_lvalue_const(),
        ) {
            let mut c: i32 = (*__begin2.borrow()).read();
            {
                let mut __tmp_15 = {
                    if (c > 0) && (c < 128) {
                        c as i8
                    } else {
                        '?' as i8
                    }
                };
                chars.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push(__tmp_15);
                    (*__b0).push(0)
                })
            };
        }
    }
    __return.write((*chars.borrow_mut()).take_chars());
    return;
}
pub fn widen_number_33(
    __return: Ptr<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    string: LvalueRef<Const<Vec<i8>>>,
) {
    let string = string.const_cast();
    let chars: Ptr<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__> =
        __return.clone();
    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1(
        __return.clone(),
    );
    let _returned_chars = ::libcc2rs::ReturnGuard::new({
        let __object = __return.clone();
        move || {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__object.offset(0)));
        }
    });
    {
        let __begin2: Value<RandomAccessIterator<i8>> =
            Rc::new(RefCell::new(RandomAccessIterator::Vec(string.decay())));
        let __end2: Value<RandomAccessIterator<i8>> = Rc::new(RefCell::new(
            RandomAccessIterator::Vec((string.decay()).to_last()),
        ));
        'loop_: for _ in Iterator::new(
            (__begin2.as_pointer()).bind_lvalue(),
            (__end2.as_pointer()).bind_lvalue_const(),
        ) {
            let mut c: i8 = (Indirection::indirection((__begin2.as_pointer()).bind_lvalue_const()))
                .const_cast()
                .read();
            {
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back ( LvalueRef::bind((chars ).clone()) ,   c as i32   , )
            };
        }
    }
    _returned_chars.release();
    return;
}
pub fn stod_24(
    string: LvalueRef<
        Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
    mut end: Ptr<usize>,
) -> f64 {
    let string = string.const_cast();
    return {
        temporary!(__tmp_16: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_16, {
                narrow_number_32(__tmp_16.as_pointer(), LvalueRef::bind((string).clone()))
            });
            stod_28(LvalueRef::bind(__tmp_16.as_pointer()), end)
        }
    };
}
pub fn stold_25(
    string: LvalueRef<
        Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
    mut end: Ptr<usize>,
) -> f64 {
    let string = string.const_cast();
    return {
        temporary!(__tmp_17: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_17, {
                narrow_number_32(__tmp_17.as_pointer(), LvalueRef::bind((string).clone()))
            });
            stold_29(LvalueRef::bind(__tmp_17.as_pointer()), end)
        }
    };
}
pub fn stoi_23(
    string: LvalueRef<
        Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
    mut end: Ptr<usize>,
    mut base: i32,
) -> i32 {
    let string = string.const_cast();
    return {
        temporary!(__tmp_18: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_18, {
                narrow_number_32(__tmp_18.as_pointer(), LvalueRef::bind((string).clone()))
            });
            stoi_31(LvalueRef::bind(__tmp_18.as_pointer()), end, base)
        }
    };
}
pub fn stoul_26(
    string: LvalueRef<
        Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    >,
    mut end: Ptr<usize>,
    mut base: i32,
) -> u64 {
    let string = string.const_cast();
    return {
        temporary!(__tmp_19: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_19, {
                narrow_number_32(__tmp_19.as_pointer(), LvalueRef::bind((string).clone()))
            });
            stoul_30(LvalueRef::bind(__tmp_19.as_pointer()), end, base)
        }
    };
}
pub fn to_string_20(__return: Ptr<Vec<i8>>, mut value: f64) {
    __return.write(
        libcc2rs::format_c(b"%f", &[VaArg::Double((value) as f64)])
            .into_iter()
            .map(|__b| __b as i8)
            .chain([0])
            .collect::<Vec<_>>(),
    );
    return;
}
pub fn to_wstring_22(
    __return: Ptr<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    mut value: u32,
) {
    {
        temporary!(__tmp_20: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_20 = Rc::new(RefCell::new(
                    u32::format_into(value, &mut std::fmt::NumBuffer::new())
                        .bytes()
                        .map(|__b| __b as i8)
                        .chain([0])
                        .collect::<Vec<_>>()
                ))
            );
            widen_number_33(__return.clone(), LvalueRef::bind(__tmp_20.as_pointer()))
        }
    };
    return;
}
pub fn to_wstring_21(
    __return: Ptr<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
    mut value: f64,
) {
    {
        temporary!(__tmp_21: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_21 = Rc::new(RefCell::new(
                    libcc2rs::format_c(b"%f", &[VaArg::Double((value) as f64)])
                        .into_iter()
                        .map(|__b| __b as i8)
                        .chain([0])
                        .collect::<Vec<_>>()
                ))
            );
            widen_number_33(__return.clone(), LvalueRef::bind(__tmp_21.as_pointer()))
        }
    };
    return;
}
pub fn char_traits_eq_15(a: LvalueRef<Const<i32>>, b: LvalueRef<Const<i32>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { a.read() } == { b.read() };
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
    let _ = npos_12.with(|_| ());
}
