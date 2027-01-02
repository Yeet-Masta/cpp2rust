extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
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
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_const_int_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    base_: Ptr<i32>,
}
impl std_reverse_iterator_const_int_ptr_ {}
impl IteratorTraits for std_reverse_iterator_const_int_ptr_ {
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
pub struct std_reverse_iterator_int_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    base_: Ptr<i32>,
}
impl std_reverse_iterator_int_ptr_ {
    pub fn constructor_2(this: Ptr<Self>, mut base: Ptr<i32>) {
        field!(this, base_).write((base).clone());
    }
    pub fn base(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return field!(this, base_).cloned();
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.const_cast();
        let mut position: Ptr<i32> = field!(this, base_).cloned();
        position.prefix_dec();
        return LvalueRef::bind(position);
    }
    pub fn operator_inc_8(this: LvalueRef<Self>) -> LvalueRef<std_reverse_iterator_int_ptr_> {
        let this = this.as_pointer();
        field!(this, base_).with_mut(|__v| {
            __v.prefix_dec();
        });
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits for std_reverse_iterator_int_ptr_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_const_std_byte_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    base_: Ptr<u8>,
}
impl std_reverse_iterator_const_std_byte_ptr_ {}
impl IteratorTraits for std_reverse_iterator_const_std_byte_ptr_ {
    type DifferenceType = isize;
    type ValueType = u8;
    type Pointer = Ptr<u8>;
    type Reference = LvalueRef<Const<u8>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
pub fn operator_eq_1(
    a: LvalueRef<Const<std_reverse_iterator_int_ptr_>>,
    b: LvalueRef<Const<std_reverse_iterator_int_ptr_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { { std_reverse_iterator_int_ptr_::base(LvalueRef::bind((a).clone())) } } == {
        { std_reverse_iterator_int_ptr_::base(LvalueRef::bind((b).clone())) }
    };
}
thread_local!(
    pub static disable_sized_range_2: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static disable_sized_range_3: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static disable_sized_range_4: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static disable_sized_range_5: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static disable_sized_range_6: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static disable_sized_range_7: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static disable_sized_range_8: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static disable_sized_range_9: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static disable_sized_range_10: Value<bool> = Rc::new(RefCell::new(false));
);
thread_local!(
    pub static enable_borrowed_range_11: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static enable_borrowed_range_12: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static enable_borrowed_range_13: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static enable_borrowed_range_14: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static enable_borrowed_range_15: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static enable_borrowed_range_16: Value<bool> = Rc::new(RefCell::new(true));
);
thread_local!(
    pub static dynamic_extent_17: Value<usize> = Rc::new(RefCell::new(-1_i32 as usize));
);
impl std_span_const_int__18446744073709551615_ {
    pub fn constructor_4_1(this: Ptr<Self>, array: Ptr<i32>) {
        field!(this, data_).write((array).clone());
        field!(this, size_).write(4_u64 as usize);
    }
}
impl std_span_const_int__18446744073709551615_ {
    pub fn constructor_5_2(this: Ptr<Self>, array: LvalueRef<Box<[i32]>>) {
        let array = array.as_pointer();
        field!(this, data_).write(array.decay());
        field!(this, size_).write(3_u64 as usize);
    }
}
impl std_span_const_int__18446744073709551615_ {
    pub fn constructor_7_3(this: Ptr<Self>, range: LvalueRef<CxxVector<i32>>) {
        let range = range.as_pointer();
        field!(this, data_).write({ (*range.upgrade().deref()).data() });
        field!(this, size_).write((*range.upgrade().deref()).size());
        {
            std_span_const_int__18446744073709551615_::__check(field!(this, size_).read())
        };
    }
}
impl std_span_const_int__18446744073709551615_ {
    pub fn constructor_7_4(this: Ptr<Self>, range: LvalueRef<Const<CxxVector<i32>>>) {
        let range = range.const_cast();
        field!(this, data_).write({ (*range.upgrade().deref()).data() });
        field!(this, size_).write((*range.upgrade().deref()).size());
        {
            std_span_const_int__18446744073709551615_::__check(field!(this, size_).read())
        };
    }
}
impl std_span_const_int__18446744073709551615_ {
    pub fn constructor_9_5(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_span_int__18446744073709551615_>>,
    ) {
        let other = other.const_cast();
        field!(this, data_)
            .write({ std_span_int__18446744073709551615_::data(LvalueRef::bind((other).clone())) });
        field!(this, size_)
            .write({ std_span_int__18446744073709551615_::size(LvalueRef::bind((other).clone())) });
        {
            std_span_const_int__18446744073709551615_::__check(field!(this, size_).read())
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_span_const_int__18446744073709551615_ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<i32>,
    #[offset(8)]
    size_: usize,
}
impl std_span_const_int__18446744073709551615_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return field!(this, size_).read();
    }
    pub fn data(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return field!(this, data_).cloned();
    }
    pub fn begin(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return field!(this, data_).cloned();
    }
    pub fn end(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return field!(this, data_)
            .cloned()
            .offset((field!(this, size_).read()) as isize);
    }
    fn __check(mut count: usize) {
        {}
    }
}
impl Default for std_span_const_int__18446744073709551615_ {
    fn default() -> Self {
        {
            std_span_const_int__18446744073709551615_ {
                data_: Ptr::<i32>::null(),
                size_: 0_usize,
            }
        }
    }
}
impl std_span_int__18446744073709551615_ {
    pub fn constructor_2_1(this: Ptr<Self>, mut first: Ptr<i32>, mut count: usize) {
        field!(this, data_).write(if count == 0_usize {
            Ptr::<i32>::null()
        } else {
            { to_address_19((first).clone()) }
        });
        field!(this, size_).write(count);
        {
            std_span_int__18446744073709551615_::__check(count)
        };
    }
}
impl std_span_int__18446744073709551615_ {
    pub fn constructor_3_2(
        this: Ptr<Self>,
        first: ParameterObject<RandomAccessIterator<i32>>,
        last: ParameterObject<RandomAccessIterator<i32>>,
    ) {
        let first = first.as_pointer();
        let last = last.as_pointer();
        field!(this, data_).write(
            if Cpp17EqualityComparable::is_equal(
                ((first).clone()).bind_lvalue_const(),
                ((last).clone()).bind_lvalue_const(),
            ) {
                Ptr::<i32>::null()
            } else {
                { to_address_20(LvalueRef::bind((first).clone())) }
            },
        );
        field!(this, size_).write(
            ({
                let __r: Value<isize> = Rc::new(RefCell::new(0));
                Subtraction::subtraction(
                    __r.as_pointer(),
                    ((last).clone()).bind_lvalue_const(),
                    ((first).clone()).bind_lvalue_const(),
                );
                __r.as_pointer().read()
            }) as usize,
        );
        {
            std_span_int__18446744073709551615_::__check(field!(this, size_).read())
        };
    }
}
impl std_span_int__18446744073709551615_ {
    pub fn constructor_5_3(this: Ptr<Self>, array: LvalueRef<Box<[i32]>>) {
        let array = array.as_pointer();
        field!(this, data_).write(array.decay());
        field!(this, size_).write(3_u64 as usize);
    }
}
impl std_span_int__18446744073709551615_ {
    pub fn constructor_7_4(this: Ptr<Self>, range: LvalueRef<CxxVector<i32>>) {
        let range = range.as_pointer();
        field!(this, data_).write({ (*range.upgrade().deref()).data() });
        field!(this, size_).write((*range.upgrade().deref()).size());
        {
            std_span_int__18446744073709551615_::__check(field!(this, size_).read())
        };
    }
}
impl std_span_int__18446744073709551615_ {
    pub fn constructor_9_5(this: Ptr<Self>, other: LvalueRef<Const<std_span_int__4_>>) {
        let other = other.const_cast();
        field!(this, data_).write({ std_span_int__4_::data(LvalueRef::bind((other).clone())) });
        field!(this, size_).write({ std_span_int__4_::size(LvalueRef::bind((other).clone())) });
        {
            std_span_int__18446744073709551615_::__check(field!(this, size_).read())
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_span_int__18446744073709551615_ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<i32>,
    #[offset(8)]
    size_: usize,
}
impl std_span_int__18446744073709551615_ {
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return field!(this, size_).read();
    }
    pub fn size_bytes(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return (field!(this, size_).read() as u64).wrapping_mul(::std::mem::size_of::<i32>() as u64)
            as usize;
    }
    pub fn empty(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return field!(this, size_).read() == 0_usize;
    }
    pub fn front(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.const_cast();
        return LvalueRef::bind(
            ({
                std_span_int__18446744073709551615_::operator_index(
                    LvalueRef::bind((this).clone()),
                    0_usize,
                )
            })
            .as_pointer(),
        );
    }
    pub fn back(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.const_cast();
        return LvalueRef::bind(
            ({
                std_span_int__18446744073709551615_::operator_index(
                    LvalueRef::bind((this).clone()),
                    (field!(this, size_).read()).wrapping_sub(1_usize),
                )
            })
            .as_pointer(),
        );
    }
    pub fn operator_index(this: LvalueRef<Const<Self>>, mut i: usize) -> LvalueRef<i32> {
        let this = this.const_cast();
        if i >= field!(this, size_).read() {
            std::process::abort();
        }
        return LvalueRef::bind(field!(this, data_).cloned().offset((i) as isize));
    }
    pub fn data(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return field!(this, data_).cloned();
    }
    pub fn begin(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return field!(this, data_).cloned();
    }
    pub fn end(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return field!(this, data_)
            .cloned()
            .offset((field!(this, size_).read()) as isize);
    }
    pub fn rbegin(this: LvalueRef<Const<Self>>) -> std_reverse_iterator_int_ptr_ {
        let this = this.const_cast();
        return {
            let __v: Value<std_reverse_iterator_int_ptr_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_reverse_iterator_int_ptr_::constructor_2(__v.as_pointer(), {
                std_span_int__18446744073709551615_::end(LvalueRef::bind(this.clone()))
            });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn rend(this: LvalueRef<Const<Self>>) -> std_reverse_iterator_int_ptr_ {
        let this = this.const_cast();
        return {
            let __v: Value<std_reverse_iterator_int_ptr_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_reverse_iterator_int_ptr_::constructor_2(__v.as_pointer(), {
                std_span_int__18446744073709551615_::begin(LvalueRef::bind(this.clone()))
            });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn last(
        this: LvalueRef<Const<Self>>,
        mut count: usize,
    ) -> std_span_int__18446744073709551615_ {
        let this = this.const_cast();
        return {
            let __v: Value<std_span_int__18446744073709551615_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_span_int__18446744073709551615_::constructor_2_1(
                __v.as_pointer(),
                field!(this, data_).cloned().offset(
                    ((field!(this, size_).read()).wrapping_sub({
                        std_span_int__18446744073709551615_::__at_most(
                            LvalueRef::bind(this.clone()),
                            count,
                        )
                    })) as isize,
                ),
                count,
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn __check(mut count: usize) {
        {}
    }
    fn __at_most(this: LvalueRef<Const<Self>>, mut count: usize) -> usize {
        let this = this.const_cast();
        if count > field!(this, size_).read() {
            std::process::abort();
        }
        return count;
    }
}
impl std_span_int__4_ {
    pub fn constructor_4_1(this: Ptr<Self>, array: Ptr<i32>) {
        field!(this, data_).write((array).clone());
        field!(this, size_).write(4_u64 as usize);
    }
}
thread_local!(
    pub static extent_22: Value<usize> = Rc::new(RefCell::new(4_u64 as usize));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_span_int__4_ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<i32>,
    #[offset(8)]
    size_: usize,
}
impl std_span_int__4_ {
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return field!(this, size_).read();
    }
    pub fn operator_index(this: LvalueRef<Const<Self>>, mut i: usize) -> LvalueRef<i32> {
        let this = this.const_cast();
        if i >= field!(this, size_).read() {
            std::process::abort();
        }
        return LvalueRef::bind(field!(this, data_).cloned().offset((i) as isize));
    }
    pub fn data(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return field!(this, data_).cloned();
    }
    pub fn begin(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return field!(this, data_).cloned();
    }
    pub fn end(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return field!(this, data_)
            .cloned()
            .offset((field!(this, size_).read()) as isize);
    }
    pub fn subspan(
        this: LvalueRef<Const<Self>>,
        mut offset: usize,
        mut count: usize,
    ) -> std_span_int__18446744073709551615_ {
        let this = this.const_cast();
        let mut rest: usize = (field!(this, size_).read())
            .wrapping_sub({ std_span_int__4_::__at_most(LvalueRef::bind(this.clone()), offset) });
        if (count != (18446744073709551615 as usize)) && (count > rest) {
            std::process::abort();
        }
        return {
            let __v: Value<std_span_int__18446744073709551615_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_span_int__18446744073709551615_::constructor_2_1(
                __v.as_pointer(),
                field!(this, data_).cloned().offset((offset) as isize),
                if count == (18446744073709551615 as usize) {
                    rest
                } else {
                    count
                },
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn __at_most(this: LvalueRef<Const<Self>>, mut count: usize) -> usize {
        let this = this.const_cast();
        if count > field!(this, size_).read() {
            std::process::abort();
        }
        return count;
    }
    pub fn first_22_2(this: LvalueRef<Const<Self>>) -> std_span_int__2_ {
        let this = this.const_cast();
        return {
            let __v: Value<std_span_int__2_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_span_int__2_::constructor_2_1(__v.as_pointer(), field!(this, data_).cloned(), {
                std_span_int__4_::__at_most(LvalueRef::bind(this.clone()), 2_u64 as usize)
            });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
}
impl std_span_int__2_ {
    pub fn constructor_2_1(this: Ptr<Self>, mut first: Ptr<i32>, mut count: usize) {
        field!(this, data_).write(if count == 0_usize {
            Ptr::<i32>::null()
        } else {
            { to_address_19((first).clone()) }
        });
        field!(this, size_).write(count);
        {
            std_span_int__2_::__check(count)
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_span_int__2_ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<i32>,
    #[offset(8)]
    size_: usize,
}
impl std_span_int__2_ {
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return field!(this, size_).read();
    }
    pub fn operator_index(this: LvalueRef<Const<Self>>, mut i: usize) -> LvalueRef<i32> {
        let this = this.const_cast();
        if i >= field!(this, size_).read() {
            std::process::abort();
        }
        return LvalueRef::bind(field!(this, data_).cloned().offset((i) as isize));
    }
    pub fn data(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return field!(this, data_).cloned();
    }
    pub fn begin(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return field!(this, data_).cloned();
    }
    pub fn end(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return field!(this, data_)
            .cloned()
            .offset((field!(this, size_).read()) as isize);
    }
    fn __check(mut count: usize) {
        if ((2_u64 as usize) != (18446744073709551615 as usize)) && (count != (2_u64 as usize)) {
            std::process::abort();
        }
    }
}
impl std_span_const_std_byte__18446744073709551615_ {
    pub fn constructor_2_1(this: Ptr<Self>, mut first: Ptr<u8>, mut count: usize) {
        field!(this, data_).write(if count == 0_usize {
            Ptr::<u8>::null()
        } else {
            { to_address_24((first).clone()) }
        });
        field!(this, size_).write(count);
        {
            std_span_const_std_byte__18446744073709551615_::__check(count)
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_span_const_std_byte__18446744073709551615_ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<u8>,
    #[offset(8)]
    size_: usize,
}
impl std_span_const_std_byte__18446744073709551615_ {
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return field!(this, size_).read();
    }
    pub fn data(this: LvalueRef<Const<Self>>) -> Ptr<u8> {
        let this = this.const_cast();
        return field!(this, data_).cloned();
    }
    pub fn begin(this: LvalueRef<Const<Self>>) -> Ptr<u8> {
        let this = this.const_cast();
        return field!(this, data_).cloned();
    }
    pub fn end(this: LvalueRef<Const<Self>>) -> Ptr<u8> {
        let this = this.const_cast();
        return field!(this, data_)
            .cloned()
            .offset((field!(this, size_).read()) as isize);
    }
    fn __check(mut count: usize) {
        {}
    }
}
impl std_span_const_char__18446744073709551615_ {
    pub fn constructor_7_1(this: Ptr<Self>, range: LvalueRef<Vec<i8>>) {
        let range = range.as_pointer();
        field!(this, data_).write(range.decay());
        field!(this, size_).write((*range.upgrade().deref()).len() - 1);
        {
            std_span_const_char__18446744073709551615_::__check(field!(this, size_).read())
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_span_const_char__18446744073709551615_ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<i8>,
    #[offset(8)]
    size_: usize,
}
impl std_span_const_char__18446744073709551615_ {
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return field!(this, size_).read();
    }
    pub fn operator_index(this: LvalueRef<Const<Self>>, mut i: usize) -> LvalueRef<Const<i8>> {
        let this = this.const_cast();
        if i >= field!(this, size_).read() {
            std::process::abort();
        }
        return LvalueRef::bind(field!(this, data_).cloned().offset((i) as isize));
    }
    pub fn data(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field!(this, data_).cloned();
    }
    pub fn begin(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field!(this, data_).cloned();
    }
    pub fn end(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return field!(this, data_)
            .cloned()
            .offset((field!(this, size_).read()) as isize);
    }
    fn __check(mut count: usize) {
        {}
    }
}
impl std_span_const_int__18446744073709551615_ {}
impl std_span_const_int__18446744073709551615_ {}
impl std_span_const_int__18446744073709551615_ {}
impl std_span_const_int__18446744073709551615_ {}
impl std_span_const_int__18446744073709551615_ {}
impl std_span_int__18446744073709551615_ {}
impl std_span_int__18446744073709551615_ {}
impl std_span_int__18446744073709551615_ {}
impl std_span_int__18446744073709551615_ {}
impl std_span_int__18446744073709551615_ {}
impl std_span_int__4_ {}
impl std_span_int__2_ {}
impl std_span_const_std_byte__18446744073709551615_ {}
impl std_span_const_char__18446744073709551615_ {}
pub fn as_bytes_27(
    s: std_span_int__18446744073709551615_,
) -> std_span_const_std_byte__18446744073709551615_ {
    let s: Value<std_span_int__18446744073709551615_> = Rc::new(RefCell::new(s));
    return {
        let __v: Value<std_span_const_std_byte__18446744073709551615_> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_span_const_std_byte__18446744073709551615_::constructor_2_1(
            __v.as_pointer(),
            ({ std_span_int__18446744073709551615_::data(LvalueRef::bind(s.as_pointer())) })
                .reinterpret_cast::<u8>(),
            { std_span_int__18446744073709551615_::size_bytes(LvalueRef::bind(s.as_pointer())) },
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
pub fn total_28(s: std_span_const_int__18446744073709551615_) -> i32 {
    let s: Value<std_span_const_int__18446744073709551615_> = Rc::new(RefCell::new(s));
    let mut t: i32 = 0;
    {
        let __begin1: Value<Ptr<i32>> = Rc::new(RefCell::new({
            std_span_const_int__18446744073709551615_::begin(LvalueRef::bind(s.as_pointer()))
        }));
        let __end1: Value<Ptr<i32>> = Rc::new(RefCell::new({
            std_span_const_int__18446744073709551615_::end(LvalueRef::bind(s.as_pointer()))
        }));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut x: i32 = (*__begin1.borrow()).read();
            t += x;
        }
    }
    return t;
}
pub fn fill_29(s: std_span_int__18446744073709551615_, mut v: i32) {
    let s: Value<std_span_int__18446744073709551615_> = Rc::new(RefCell::new(s));
    {
        let __begin1: Value<Ptr<i32>> = Rc::new(RefCell::new({
            std_span_int__18446744073709551615_::begin(LvalueRef::bind(s.as_pointer()))
        }));
        let __end1: Value<Ptr<i32>> = Rc::new(RefCell::new({
            std_span_int__18446744073709551615_::end(LvalueRef::bind(s.as_pointer()))
        }));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let x: Ptr<i32> = (*__begin1.borrow()).clone();
            x.write(v.postfix_inc());
        }
    }
}
pub fn fixed_30(s: std_span_int__4_) -> i32 {
    let s: Value<std_span_int__4_> = Rc::new(RefCell::new(s));
    return (((4_u64 as u64).wrapping_mul(100_u64) as u64).wrapping_add(
        (({
            std_span_int__4_::operator_index(
                LvalueRef::bind(s.as_pointer()),
                (4_u64 as u64).wrapping_sub(1_u64) as usize,
            )
        })
        .as_pointer()
        .read()) as u64,
    )) as i32;
}
pub fn fixed_31(s: std_span_int__2_) -> i32 {
    let s: Value<std_span_int__2_> = Rc::new(RefCell::new(s));
    return (((2_u64 as u64).wrapping_mul(100_u64) as u64).wrapping_add(
        (({
            std_span_int__2_::operator_index(
                LvalueRef::bind(s.as_pointer()),
                (2_u64 as u64).wrapping_sub(1_u64) as usize,
            )
        })
        .as_pointer()
        .read()) as u64,
    )) as i32;
}
pub fn tab_32(o: LvalueRef<Stream>) -> LvalueRef<Stream> {
    let o = o.as_pointer();
    return LvalueRef::bind({
        o.with_mut(|__v: &mut Stream| __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"\t"))));
        (o).clone()
    });
}
pub fn skip_33(i: LvalueRef<Stream>) -> LvalueRef<Stream> {
    let i = i.as_pointer();
    let mut c: i8 = 0_i8;
    {
        i.with_mut(|__v: &mut Stream| __v.get_char(&mut c));
    };
    return LvalueRef::bind((i).clone());
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let a: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3, 4])));
    object!(v, CxxVector<i32>, |v| CxxVector::construct(
        v.clone(),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([5, 6, 7,])))).decay(),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    object!(cv, CxxVector<i32>, |cv| CxxVector::construct(
        cv.clone(),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([1, 1,])))).decay(),
            2
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    let r: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[i32]>::from([7, 8, 9])));
    printf!(
        b"%d %d %d %d %d\n",
        {
            total_28({
                let __v: Value<std_span_const_int__18446744073709551615_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_span_const_int__18446744073709551615_::constructor_4_1(
                    __v.as_pointer(),
                    a.decay(),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            })
        },
        {
            total_28({
                let __v: Value<std_span_const_int__18446744073709551615_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_span_const_int__18446744073709551615_::constructor_7_3(
                    __v.as_pointer(),
                    LvalueRef::bind(v.as_pointer()),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            })
        },
        {
            total_28({
                let __v: Value<std_span_const_int__18446744073709551615_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_span_const_int__18446744073709551615_::constructor_7_4(
                    __v.as_pointer(),
                    LvalueRef::bind(cv.as_pointer()),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            })
        },
        {
            total_28({
                let __v: Value<std_span_const_int__18446744073709551615_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_span_const_int__18446744073709551615_::constructor_5_2(
                    __v.as_pointer(),
                    LvalueRef::bind(r.as_pointer()),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            })
        },
        { total_28(<std_span_const_int__18446744073709551615_>::default(),) }
    );
    {
        fill_29(
            {
                let __v: Value<std_span_int__18446744073709551615_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_span_int__18446744073709551615_::constructor_7_4(
                    __v.as_pointer(),
                    LvalueRef::bind(v.as_pointer()),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            10,
        )
    };
    {
        temporary!(__tmp_0: Value<std_span_int__4_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            fill_29(
                {
                    std_span_int__4_::subspan(
                        LvalueRef::bind(temporary!(
                            __tmp_0,
                            std_span_int__4_::constructor_4_1(__tmp_0.as_pointer(), a.decay())
                        )),
                        1_usize,
                        2_usize,
                    )
                },
                50,
            )
        }
    };
    {
        temporary!(__tmp_1: Value<std_span_int__18446744073709551615_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            fill_29(
                {
                    std_span_int__18446744073709551615_::last(
                        LvalueRef::bind(temporary!(
                            __tmp_1,
                            std_span_int__18446744073709551615_::constructor_5_3(
                                __tmp_1.as_pointer(),
                                LvalueRef::bind(r.as_pointer())
                            )
                        )),
                        1_usize,
                    )
                },
                77,
            )
        }
    };
    printf!(
        b"%d %d %d %d %d %d\n",
        ({ (*v.borrow()).element(2_usize) }).read(),
        (*a.borrow())[(0) as usize],
        (*a.borrow())[(1) as usize],
        (*a.borrow())[(2) as usize],
        (*a.borrow())[(3) as usize],
        { (*r.borrow())[2_usize] }
    );
    object!(s, std_span_int__4_::constructor_4_1(a.decay()));
    const _: () = assert!(true, "decltype(s)::extent == 4");;
    printf!(b"%d %d\n", { fixed_30({ (*s.borrow()).clone() },) }, {
        fixed_31({ std_span_int__4_::first_22_2(LvalueRef::bind(s.as_pointer())) })
    });
    object!(
        d,
        std_span_int__18446744073709551615_::constructor_9_5(LvalueRef::bind(s.as_pointer()))
    );
    printf!(
        b"%zu %zu %d %d %d\n",
        { std_span_int__18446744073709551615_::size(LvalueRef::bind(d.as_pointer()),) },
        { std_span_int__18446744073709551615_::size_bytes(LvalueRef::bind(d.as_pointer()),) },
        ({ std_span_int__18446744073709551615_::empty(LvalueRef::bind(d.as_pointer()),) }) as i32,
        ({ std_span_int__18446744073709551615_::front(LvalueRef::bind(d.as_pointer()),) })
            .as_pointer()
            .read(),
        ({ std_span_int__18446744073709551615_::back(LvalueRef::bind(d.as_pointer()),) })
            .as_pointer()
            .read()
    );
    {
        sort_34(
            { std_span_int__18446744073709551615_::begin(LvalueRef::bind(d.as_pointer())) },
            { std_span_int__18446744073709551615_::end(LvalueRef::bind(d.as_pointer())) },
            FnPtr::<fn(i32, i32) -> bool>::new(|mut x: i32, mut y: i32| -> bool {
                {
                    return x > y;
                }
            }),
        )
    };
    {
        let it: Value<std_reverse_iterator_int_ptr_> = Rc::new(RefCell::new({
            std_span_int__18446744073709551615_::rbegin(LvalueRef::bind(d.as_pointer()))
        }));
        'loop_: while {
            temporary!(__tmp_2: Value<std_reverse_iterator_int_ptr_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !({
                temporary!(
                    __tmp_2 = Rc::new(RefCell::new({
                        std_span_int__18446744073709551615_::rend(LvalueRef::bind(d.as_pointer()))
                    }))
                );
                operator_eq_1(
                    LvalueRef::bind(it.as_pointer()),
                    LvalueRef::bind(__tmp_2.as_pointer()),
                )
            })
        } {
            'for_body: {
                printf!(
                    b"%d ",
                    ({
                        std_reverse_iterator_int_ptr_::operator_deref(LvalueRef::bind(
                            it.as_pointer(),
                        ))
                    })
                    .as_pointer()
                    .read()
                );
            }
            std_reverse_iterator_int_ptr_::operator_inc_8(LvalueRef::bind(it.as_pointer()));
        }
    }
    {
        temporary!(__tmp_3: Value<std_span_const_std_byte__18446744073709551615_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(b"%zu\n", {
            std_span_const_std_byte__18446744073709551615_::size(LvalueRef::bind(temporary!(
                __tmp_3 = Rc::new(RefCell::new({ as_bytes_27({ (*d.borrow()).clone() },) }))
            )))
        })
    };
    let str: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"abc")).to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_str = DestroyGuard::new(&str);
    object!(
        cs,
        std_span_const_char__18446744073709551615_::constructor_7_1(LvalueRef::bind(
            str.as_pointer()
        ))
    );
    printf!(
        b"%c%zu\n",
        (({
            std_span_const_char__18446744073709551615_::operator_index(
                LvalueRef::bind(cs.as_pointer()),
                1_usize,
            )
        })
        .const_cast()
        .read()) as i32,
        { std_span_const_char__18446744073709551615_::size(LvalueRef::bind(cs.as_pointer()),) }
    );
    object!(e, std_span_int__18446744073709551615_, |e| {
        temporary!(__tmp_4: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_6: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_5: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_span_int__18446744073709551615_::constructor_3_2(
            e.clone(),
            ParameterObject::bind(temporary!(
                __tmp_4 = Rc::new(RefCell::new((*v.borrow()).begin()))
            )),
            ParameterObject::bind(temporary!(__tmp_5, {
                let __n: Value<isize> = Rc::new(RefCell::new(1_isize));
                Subtraction::subtraction(
                    __tmp_5.as_pointer(),
                    (temporary!(__tmp_6 = Rc::new(RefCell::new((*v.borrow()).end()))))
                        .bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
            })),
        )
    });
    (*d.borrow_mut()) = (*e.borrow()).clone();
    printf!(b"%d\n", {
        total_28({
            let __v: Value<std_span_const_int__18446744073709551615_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_span_const_int__18446744073709551615_::constructor_9_5(
                __v.as_pointer(),
                LvalueRef::bind(d.as_pointer()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        })
    });
    match (
        match (({
            basic_ostream_operator_LessLess_35(
                LvalueRef::bind({
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(1));
                    libcc2rs::cout()
                }),
                FnPtr::<fn(LvalueRef<Stream>) -> LvalueRef<Stream>>::new(tab_32),
            )
        })
        .as_pointer(),)
        {
            (__tmp_8,) => {
                __tmp_8.with_mut(|__v: &mut Stream| __v.put(2));
                (__tmp_8).clone()
            }
        },
    ) {
        (__tmp_7,) => {
            __tmp_7.with_mut(|__v: &mut Stream| __v.endl());
        }
    };
    0
}
pub fn sort_34(mut first: Ptr<i32>, mut last: Ptr<i32>, comp: FnPtr<fn(i32, i32) -> bool>) {
    let comp: Value<FnPtr<fn(i32, i32) -> bool>> = Rc::new(RefCell::new(comp));
    stable_sort(
        ((Rc::new(RefCell::new((first).clone()))).as_pointer()).bind_parameter_object(),
        ((Rc::new(RefCell::new((last).clone()))).as_pointer()).bind_parameter_object(),
        ((Rc::new(RefCell::new((*comp.borrow()).copy_from()))).as_pointer())
            .bind_parameter_object(),
    );
}
pub fn to_address_19(mut p: Ptr<i32>) -> Ptr<i32> {
    return p;
}
pub fn to_address_24(mut p: Ptr<u8>) -> Ptr<u8> {
    return p;
}
pub fn to_address_20(p: LvalueRef<Const<RandomAccessIterator<i32>>>) -> Ptr<i32> {
    let p = p.const_cast();
    {
        return {
            to_address_19(Indirection::indirection(((p).clone()).bind_lvalue_const()).as_pointer())
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn basic_ostream_operator_LessLess_35(
    self_: LvalueRef<Stream>,
    mut f: FnPtr<fn(LvalueRef<Stream>) -> LvalueRef<Stream>>,
) -> LvalueRef<Stream> {
    let self_ = self_.as_pointer();
    return LvalueRef::bind(({ f.call(LvalueRef::bind((self_).clone())) }).as_pointer());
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
pub fn __cpp2rust_init_globals() {
    let _ = in_place_index_0.with(|_| ());
    let _ = disable_sized_range_2.with(|_| ());
    let _ = disable_sized_range_3.with(|_| ());
    let _ = disable_sized_range_4.with(|_| ());
    let _ = disable_sized_range_5.with(|_| ());
    let _ = disable_sized_range_6.with(|_| ());
    let _ = disable_sized_range_7.with(|_| ());
    let _ = disable_sized_range_8.with(|_| ());
    let _ = disable_sized_range_9.with(|_| ());
    let _ = disable_sized_range_10.with(|_| ());
    let _ = enable_borrowed_range_11.with(|_| ());
    let _ = enable_borrowed_range_12.with(|_| ());
    let _ = enable_borrowed_range_13.with(|_| ());
    let _ = enable_borrowed_range_14.with(|_| ());
    let _ = enable_borrowed_range_15.with(|_| ());
    let _ = enable_borrowed_range_16.with(|_| ());
    let _ = dynamic_extent_17.with(|_| ());
    let _ = extent_22.with(|_| ());
}
