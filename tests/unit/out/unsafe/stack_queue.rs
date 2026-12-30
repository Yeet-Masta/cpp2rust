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
pub struct std_greater_int_ {
    __empty: u8,
}
impl std_greater_int_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<Const<i32>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_greater_int_);
        let a = (a.as_ptr() as *const i32);
        let b = (b.as_ptr() as *const i32);
        return ((*a) > (*b));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_int_ {
    __empty: u8,
}
impl std_less_int_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<Const<i32>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_less_int_);
        let a = (a.as_ptr() as *const i32);
        let b = (b.as_ptr() as *const i32);
        return ((*a) < (*b));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_N_ {
    __empty: u8,
}
impl std_less_N_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<N>>,
        b: LvalueRef<Const<N>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_less_N_);
        let a = (a.as_ptr() as *const N);
        let b = (b.as_ptr() as *const N);
        return N::operator_lt(LvalueRef::bind(&raw const (*a)), LvalueRef::bind(b));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__ {
    base_: std___cpp2rust_deque_iterator_int__false_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__ {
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
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_int__true__ {
    base_: std___cpp2rust_deque_iterator_int__true_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_int__true__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_int__true__ {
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
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char___false__ {
    base_: std___cpp2rust_deque_iterator_std_basic_string_char___false_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char___false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char___false__
{
    type DifferenceType = isize;
    type ValueType = Vec<libc::c_char>;
    type Pointer = *mut Vec<libc::c_char>;
    type Reference = LvalueRef<Vec<libc::c_char>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char___true__ {
    base_: std___cpp2rust_deque_iterator_std_basic_string_char___true_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char___true__
{
    type DifferenceType = isize;
    type ValueType = Vec<libc::c_char>;
    type Pointer = *const Vec<libc::c_char>;
    type Reference = LvalueRef<Const<Vec<libc::c_char>>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_int__false__ {
    base_: std___cpp2rust_list_iterator_int__false_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_int__false__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_list_iterator_int__false__ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *mut i32;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_int__true__ {
    base_: std___cpp2rust_list_iterator_int__true_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_int__true__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_list_iterator_int__true__ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *const i32;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_list_link {
    pub next: *mut std___cpp2rust_list_link,
    pub previous: *mut std___cpp2rust_list_link,
}
impl std___cpp2rust_list_link {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_list_link {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_list_link {
                next: std::ptr::null_mut(),
                previous: std::ptr::null_mut(),
            }
        }
    }
}
impl std___cpp2rust_list_node_int_ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: RvalueRef<i32>) {
        let args = (args.as_ptr() as *mut i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_list_link>::default());
        (&raw mut (*this).value).write((*args));
    }
}
impl std___cpp2rust_list_node_int_ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: LvalueRef<Const<i32>>) {
        let args = (args.as_ptr() as *const i32);
        (&raw mut (*this).__base).write(<std___cpp2rust_list_link>::default());
        (&raw mut (*this).value).write((*args));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_list_node_int_ {
    pub __base: std___cpp2rust_list_link,
    pub value: i32,
}
impl Upcast<std___cpp2rust_list_link> for std___cpp2rust_list_node_int_ {
    unsafe fn upcast(__p: *mut std___cpp2rust_list_node_int_) -> *mut std___cpp2rust_list_link {
        (base_ptr!(__p, __base) as *mut std___cpp2rust_list_link)
    }
}
impl Downcast<std___cpp2rust_list_node_int_> for std___cpp2rust_list_link {
    unsafe fn downcast(__p: *mut std___cpp2rust_list_link) -> *mut std___cpp2rust_list_node_int_ {
        (derived_ptr!(__p, std___cpp2rust_list_node_int_, __base)
            as *mut std___cpp2rust_list_node_int_)
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_list_iterator_int__false_ {
    pub __link_: *mut std___cpp2rust_list_link,
}
impl std___cpp2rust_list_iterator_int__false_ {
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_list_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = (this.as_ptr() as *const std___cpp2rust_list_iterator_int__false_);
        return LvalueRef::bind(
            &mut (*(derived_ptr!((*this).__link_, std___cpp2rust_list_node_int_, __base)
                as *mut std___cpp2rust_list_node_int_))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_list_iterator_int__false_> {
        let this = (this.as_ptr() as *mut std___cpp2rust_list_iterator_int__false_);
        (*this).__link_ = (*(*this).__link_).next;
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std___cpp2rust_list_iterator_int__false_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *mut i32;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl std___cpp2rust_list_iterator_int__true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<Const<std___cpp2rust_list_iterator_int__false_>>,
    ) {
        let other = (other.as_ptr() as *const std___cpp2rust_list_iterator_int__false_);
        (&raw mut (*this).__link_).write((*other).__link_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_list_iterator_int__true_ {
    pub __link_: *mut std___cpp2rust_list_link,
}
impl std___cpp2rust_list_iterator_int__true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_list_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = (this.as_ptr() as *const std___cpp2rust_list_iterator_int__true_);
        return LvalueRef::bind(
            &(*(derived_ptr!((*this).__link_, std___cpp2rust_list_node_int_, __base)
                as *mut std___cpp2rust_list_node_int_))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_list_iterator_int__true_> {
        let this = (this.as_ptr() as *mut std___cpp2rust_list_iterator_int__true_);
        (*this).__link_ = (*(*this).__link_).next;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_list_iterator_int__true_ {
        let this = (this.as_ptr() as *mut std___cpp2rust_list_iterator_int__true_);
        let mut old: std___cpp2rust_list_iterator_int__true_ = (*this);
        (*this).__link_ = (*(*this).__link_).next;
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_list_iterator_int__true_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *const i32;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub unsafe fn operator_eq_0(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_int__true_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_int__true_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_list_iterator_int__true_);
    let b = (b.as_ptr() as *const std___cpp2rust_list_iterator_int__true_);
    return (((*a).__link_) == ((*b).__link_));
}
pub unsafe fn operator_ne_1(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_int__true_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_int__true_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_list_iterator_int__true_);
    let b = (b.as_ptr() as *const std___cpp2rust_list_iterator_int__true_);
    return (((*a).__link_) != ((*b).__link_));
}
pub unsafe fn operator_ne_2(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_int__false_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_int__false_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_list_iterator_int__false_);
    let b = (b.as_ptr() as *const std___cpp2rust_list_iterator_int__false_);
    return (((*a).__link_) != ((*b).__link_));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_list_int__std_allocator_int__ {
    end_: *mut std___cpp2rust_list_link,
    size_: usize,
}
impl std_list_int__std_allocator_int__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).end_).write(
            (Box::leak(Box::<std___cpp2rust_list_link>::new(
                <std___cpp2rust_list_link>::default(),
            )) as *mut std___cpp2rust_list_link),
        );
        (&raw mut (*this).size_).write(0_usize);
        std_list_int__std_allocator_int__::__reset(LvalueRef::bind(this));
    }
    pub unsafe fn constructor_6(
        this: *mut Self,
        other: LvalueRef<Const<std_list_int__std_allocator_int__>>,
    ) {
        let other = (other.as_ptr() as *const std_list_int__std_allocator_int__);
        (&raw mut (*this).end_).write(
            (Box::leak(Box::<std___cpp2rust_list_link>::new(
                <std___cpp2rust_list_link>::default(),
            )) as *mut std___cpp2rust_list_link),
        );
        (&raw mut (*this).size_).write(0_usize);
        std_list_int__std_allocator_int__::__reset(LvalueRef::bind(this));
        {
            temporary!(__tmp_0: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
            ({
                let _position: std___cpp2rust_list_iterator_int__true_ = {
                    let mut __v: std___cpp2rust_list_iterator_int__true_ =
                        ZeroInitialization::zero_init();
                    std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                        &raw mut __v,
                        LvalueRef::bind(temporary!(
                            __tmp_0 =
                                std_list_int__std_allocator_int__::end_19(LvalueRef::bind(this),)
                        )),
                    );
                    __v
                };
                let _first: std___cpp2rust_list_iterator_int__true_ =
                    std_list_int__std_allocator_int__::begin_17(LvalueRef::bind(
                        &raw const (*other),
                    ));
                let _last: std___cpp2rust_list_iterator_int__true_ =
                    std_list_int__std_allocator_int__::end_20(LvalueRef::bind(&raw const (*other)));
                std_list_int__std_allocator_int__ :: insert_49_class_std___cpp2rust_list_iterator_int__true__0 ( LvalueRef::bind(this ) , _position , _first , _last , )
            })
        };
    }
    pub unsafe fn constructor_7(
        this: *mut Self,
        other: RvalueRef<std_list_int__std_allocator_int__>,
    ) {
        let other = (other.as_ptr() as *mut std_list_int__std_allocator_int__);
        (&raw mut (*this).end_).write((*other).end_);
        (&raw mut (*this).size_).write((*other).size_);
        (*other).end_ = (Box::leak(Box::<std___cpp2rust_list_link>::new(
            <std___cpp2rust_list_link>::default(),
        )) as *mut std___cpp2rust_list_link);
        std_list_int__std_allocator_int__::__reset(LvalueRef::bind(&raw mut (*other)));
    }
    pub unsafe fn begin_16(this: LvalueRef<Self>) -> std___cpp2rust_list_iterator_int__false_ {
        let this = (this.as_ptr() as *mut std_list_int__std_allocator_int__);
        return {
            let mut __v: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_int__false_::constructor_2(
                &raw mut __v,
                (*(*this).end_).next,
            );
            __v
        };
    }
    pub unsafe fn begin_17(
        this: LvalueRef<Const<Self>>,
    ) -> std___cpp2rust_list_iterator_int__true_ {
        let this = (this.as_ptr() as *const std_list_int__std_allocator_int__);
        return {
            let mut __v: std___cpp2rust_list_iterator_int__true_ = ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_int__true_::constructor_2(
                &raw mut __v,
                (*(*this).end_).next,
            );
            __v
        };
    }
    pub unsafe fn end_19(this: LvalueRef<Self>) -> std___cpp2rust_list_iterator_int__false_ {
        let this = (this.as_ptr() as *mut std_list_int__std_allocator_int__);
        return {
            let mut __v: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_int__false_::constructor_2(&raw mut __v, (*this).end_);
            __v
        };
    }
    pub unsafe fn end_20(this: LvalueRef<Const<Self>>) -> std___cpp2rust_list_iterator_int__true_ {
        let this = (this.as_ptr() as *const std_list_int__std_allocator_int__);
        return {
            let mut __v: std___cpp2rust_list_iterator_int__true_ = ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_int__true_::constructor_2(&raw mut __v, (*this).end_);
            __v
        };
    }
    pub unsafe fn back_35(this: LvalueRef<Self>) -> LvalueRef<i32> {
        let this = (this.as_ptr() as *mut std_list_int__std_allocator_int__);
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*(*this).end_).previous,
                std___cpp2rust_list_node_int_,
                __base
            ) as *mut std___cpp2rust_list_node_int_))
                .value,
        );
    }
    pub unsafe fn push_back_42(this: LvalueRef<Self>, value: RvalueRef<i32>) {
        let this = (this.as_ptr() as *mut std_list_int__std_allocator_int__);
        let value = (value.as_ptr() as *mut i32);
        ({
            let _next: *mut std___cpp2rust_list_link = (*this).end_;
            std_list_int__std_allocator_int__::__link(
                LvalueRef::bind(this),
                _next,
                (base_ptr!(
                    {
                        let __p: *mut std___cpp2rust_list_node_int_ =
                            Box::leak(Box::new(<std___cpp2rust_list_node_int_>::zero_init()));
                        std___cpp2rust_list_node_int_::constructor_1_1(__p, RvalueRef::bind(value));
                        __p
                    },
                    __base
                ) as *mut std___cpp2rust_list_link),
            )
        });
    }
    pub unsafe fn erase_51(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_int__true_,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = (this.as_ptr() as *mut std_list_int__std_allocator_int__);
        let mut next: *mut std___cpp2rust_list_link = (*position.__link_).next;
        {
            let __p = std_list_int__std_allocator_int__::__unlink(
                LvalueRef::bind(this),
                position.__link_,
            );
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        return {
            let mut __v: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_int__false_::constructor_2(&raw mut __v, next);
            __v
        };
    }
    pub unsafe fn erase_52(
        this: LvalueRef<Self>,
        mut first: std___cpp2rust_list_iterator_int__true_,
        mut last: std___cpp2rust_list_iterator_int__true_,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = (this.as_ptr() as *mut std_list_int__std_allocator_int__);
        'loop_: while ({
            let _a: *const std___cpp2rust_list_iterator_int__true_ = &first;
            operator_ne_1(LvalueRef::bind(_a), LvalueRef::bind(&last))
        }) {
            {
                temporary!(__tmp_2: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
                temporary!(__tmp_1: std___cpp2rust_list_iterator_int__true_ = ZeroInitialization::zero_init());
                MoveAssignable::move_assign(
                    (&mut first).bind_lvalue(),
                    (temporary!(
                        __tmp_1,
                        std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                            &raw mut __tmp_1,
                            LvalueRef::bind(temporary!(
                                __tmp_2 = std_list_int__std_allocator_int__::erase_51(
                                    LvalueRef::bind(this),
                                    first,
                                )
                            ))
                        )
                    ))
                    .bind_rvalue(),
                )
                .as_ptr()
            };
        }
        return {
            let mut __v: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_int__false_::constructor_2(&raw mut __v, last.__link_);
            __v
        };
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_list_int__std_allocator_int__);
        let mut link: *mut std___cpp2rust_list_link = (*(*this).end_).next;
        'loop_: while ((link) != ((*this).end_)) {
            let mut next: *mut std___cpp2rust_list_link = (*link).next;
            {
                let __p = (derived_ptr!(link, std___cpp2rust_list_node_int_, __base)
                    as *mut std___cpp2rust_list_node_int_);
                if !__p.is_null() {
                    ::std::mem::drop(Box::from_raw(__p))
                }
            };
            link = next;
        }
        std_list_int__std_allocator_int__::__reset(LvalueRef::bind(this));
    }
    pub unsafe fn swap(this: LvalueRef<Self>, other: LvalueRef<std_list_int__std_allocator_int__>) {
        let this = (this.as_ptr() as *mut std_list_int__std_allocator_int__);
        let other = (other.as_ptr() as *mut std_list_int__std_allocator_int__);
        swap(
            (&mut (*this).end_).bind_lvalue(),
            (&mut (*other).end_).bind_lvalue(),
        );
        swap(
            ((&mut (*this).size_ as *mut usize).cast::<u64>()).bind_lvalue(),
            ((&mut (*other).size_ as *mut usize).cast::<u64>()).bind_lvalue(),
        );
    }
    unsafe fn __reset(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_list_int__std_allocator_int__);
        (*(*this).end_).next = (*this).end_;
        (*(*this).end_).previous = (*this).end_;
        (*this).size_ = 0_usize;
    }
    unsafe fn __link(
        this: LvalueRef<Self>,
        mut next: *mut std___cpp2rust_list_link,
        mut link: *mut std___cpp2rust_list_link,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = (this.as_ptr() as *mut std_list_int__std_allocator_int__);
        (*link).next = next;
        (*link).previous = (*next).previous;
        (*(*next).previous).next = link;
        (*next).previous = link;
        (*this).size_.prefix_inc();
        return {
            let mut __v: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_int__false_::constructor_2(&raw mut __v, link);
            __v
        };
    }
    unsafe fn __unlink(
        this: LvalueRef<Self>,
        mut link: *mut std___cpp2rust_list_link,
    ) -> *mut std___cpp2rust_list_node_int_ {
        let this = (this.as_ptr() as *mut std_list_int__std_allocator_int__);
        (*(*link).previous).next = (*link).next;
        (*(*link).next).previous = (*link).previous;
        (*this).size_.prefix_dec();
        return (derived_ptr!(link, std___cpp2rust_list_node_int_, __base)
            as *mut std___cpp2rust_list_node_int_);
    }
    pub unsafe fn assign_12_class_std___cpp2rust_list_iterator_int__true__0(
        this: LvalueRef<Self>,
        mut first: std___cpp2rust_list_iterator_int__true_,
        mut last: std___cpp2rust_list_iterator_int__true_,
    ) {
        let this = (this.as_ptr() as *mut std_list_int__std_allocator_int__);
        let mut position: std___cpp2rust_list_iterator_int__false_ =
            std_list_int__std_allocator_int__::begin_16(LvalueRef::bind(this));
        'loop_: while {
            temporary!(__tmp_3: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
            ({
                let _a: *const std___cpp2rust_list_iterator_int__false_ = &position;
                temporary!(
                    __tmp_3 = std_list_int__std_allocator_int__::end_19(LvalueRef::bind(this),)
                );
                operator_ne_2(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_3))
            }) && ({
                let _a: *const std___cpp2rust_list_iterator_int__true_ = &first;
                operator_ne_1(LvalueRef::bind(_a), LvalueRef::bind(&last))
            })
        } {
            (*((std___cpp2rust_list_iterator_int__false_::operator_deref(LvalueRef::bind(
                &raw const position,
            )))
            .as_ptr() as *mut i32)) = (*((std___cpp2rust_list_iterator_int__true_::operator_deref(
                LvalueRef::bind(&raw const first),
            ))
            .as_ptr() as *const i32));
            std___cpp2rust_list_iterator_int__false_::operator_inc_6(LvalueRef::bind(
                &raw mut position,
            ));
            std___cpp2rust_list_iterator_int__true_::operator_inc_6(LvalueRef::bind(
                &raw mut first,
            ));
        }
        if ({
            let _a: *const std___cpp2rust_list_iterator_int__true_ = &first;
            operator_eq_0(LvalueRef::bind(_a), LvalueRef::bind(&last))
        }) {
            {
                temporary!(__tmp_4: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
                ({
                    let _last: std___cpp2rust_list_iterator_int__true_ = {
                        let mut __v: std___cpp2rust_list_iterator_int__true_ =
                            ZeroInitialization::zero_init();
                        std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                            &raw mut __v,
                            LvalueRef::bind(temporary!(
                                __tmp_4 = std_list_int__std_allocator_int__::end_19(
                                    LvalueRef::bind(this),
                                )
                            )),
                        );
                        __v
                    };
                    std_list_int__std_allocator_int__::erase_52(
                        LvalueRef::bind(this),
                        {
                            let mut __v: std___cpp2rust_list_iterator_int__true_ =
                                ZeroInitialization::zero_init();
                            std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                                &raw mut __v,
                                LvalueRef::bind(&position),
                            );
                            __v
                        },
                        _last,
                    )
                })
            };
        } else {
            {
                temporary!(__tmp_5: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
                ({
                    let _position: std___cpp2rust_list_iterator_int__true_ = {
                        let mut __v: std___cpp2rust_list_iterator_int__true_ =
                            ZeroInitialization::zero_init();
                        std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                            &raw mut __v,
                            LvalueRef::bind(temporary!(
                                __tmp_5 = std_list_int__std_allocator_int__::end_19(
                                    LvalueRef::bind(this),
                                )
                            )),
                        );
                        __v
                    };
                    std_list_int__std_allocator_int__ :: insert_49_class_std___cpp2rust_list_iterator_int__true__0 ( LvalueRef::bind(this ) , _position , first , last , )
                })
            };
        }
    }
    pub unsafe fn insert_49_class_std___cpp2rust_list_iterator_int__true__0(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_int__true_,
        mut first: std___cpp2rust_list_iterator_int__true_,
        mut last: std___cpp2rust_list_iterator_int__true_,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = (this.as_ptr() as *mut std_list_int__std_allocator_int__);
        let mut before: *mut std___cpp2rust_list_link = (*position.__link_).previous;
        'loop_: while ({
            let _a: *const std___cpp2rust_list_iterator_int__true_ = &first;
            operator_ne_1(LvalueRef::bind(_a), LvalueRef::bind(&last))
        }) {
            std_list_int__std_allocator_int__::__link(
                LvalueRef::bind(this),
                position.__link_,
                (base_ptr!(
                    {
                        let __p: *mut std___cpp2rust_list_node_int_ =
                            Box::leak(Box::new(<std___cpp2rust_list_node_int_>::zero_init()));
                        std___cpp2rust_list_node_int_::constructor_1_2(
                            __p,
                            LvalueRef::bind(
                                &(*((std___cpp2rust_list_iterator_int__true_::operator_deref(
                                    LvalueRef::bind(&raw const first),
                                ))
                                .as_ptr() as *const i32)),
                            ),
                        );
                        __p
                    },
                    __base
                ) as *mut std___cpp2rust_list_link),
            );
            std___cpp2rust_list_iterator_int__true_::operator_inc_6(LvalueRef::bind(
                &raw mut first,
            ));
        }
        return {
            let mut __v: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_int__false_::constructor_2(&raw mut __v, (*before).next);
            __v
        };
    }
}
impl Destructible for std_list_int__std_allocator_int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_list_int__std_allocator_int__);
        std_list_int__std_allocator_int__::clear(LvalueRef::bind(this));
        {
            let __p = (*this).end_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
impl CopyAssignable for std_list_int__std_allocator_int__ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_list_int__std_allocator_int__>>,
    ) -> LvalueRef<std_list_int__std_allocator_int__> {
        let this = (this.as_ptr() as *mut std_list_int__std_allocator_int__);
        let other = (other.as_ptr() as *const std_list_int__std_allocator_int__);
        if (((this).cast_const()) != (other)) {
            ({
                let _first: std___cpp2rust_list_iterator_int__true_ =
                    std_list_int__std_allocator_int__::begin_17(LvalueRef::bind(
                        &raw const (*other),
                    ));
                let _last: std___cpp2rust_list_iterator_int__true_ =
                    std_list_int__std_allocator_int__::end_20(LvalueRef::bind(&raw const (*other)));
                std_list_int__std_allocator_int__ :: assign_12_class_std___cpp2rust_list_iterator_int__true__0 ( LvalueRef::bind(this ) , _first , _last , )
            });
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for std_list_int__std_allocator_int__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_list_int__std_allocator_int__>,
    ) -> LvalueRef<std_list_int__std_allocator_int__> {
        let this = (this.as_ptr() as *mut std_list_int__std_allocator_int__);
        let other = (other.as_ptr() as *mut std_list_int__std_allocator_int__);
        if ((this) != (other)) {
            std_list_int__std_allocator_int__::clear(LvalueRef::bind(this));
            std_list_int__std_allocator_int__::swap(LvalueRef::bind(this), LvalueRef::bind(other));
        }
        return LvalueRef::bind(&mut (*this));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_deque_iterator_int__false_ {
    pub __slots_: *mut *mut i32,
    pub __mask_: usize,
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_int__false_ {}
impl IteratorTraits for std___cpp2rust_deque_iterator_int__false_ {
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
pub struct std___cpp2rust_deque_iterator_int__true_ {
    pub __slots_: *mut *mut i32,
    pub __mask_: usize,
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_int__true_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut slots: *mut *mut i32,
        mut mask: usize,
        mut position: usize,
    ) {
        (&raw mut (*this).__slots_).write(slots);
        (&raw mut (*this).__mask_).write(mask);
        (&raw mut (*this).__position_).write(position);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = (this.as_ptr() as *const std___cpp2rust_deque_iterator_int__true_);
        return LvalueRef::bind(
            &(*(*(*this)
                .__slots_
                .offset((((*this).__position_) & ((*this).__mask_)) as isize))),
        );
    }
    pub unsafe fn operator_inc_7(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_deque_iterator_int__true_> {
        let this = (this.as_ptr() as *mut std___cpp2rust_deque_iterator_int__true_);
        (*this).__position_.prefix_inc();
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std___cpp2rust_deque_iterator_int__true_ {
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
pub struct std___cpp2rust_deque_iterator_std_basic_string_char___false_ {
    pub __slots_: *mut *mut Vec<libc::c_char>,
    pub __mask_: usize,
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_std_basic_string_char___false_ {}
impl IteratorTraits for std___cpp2rust_deque_iterator_std_basic_string_char___false_ {
    type DifferenceType = isize;
    type ValueType = Vec<libc::c_char>;
    type Pointer = *mut Vec<libc::c_char>;
    type Reference = LvalueRef<Vec<libc::c_char>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_deque_iterator_std_basic_string_char___true_ {
    pub __slots_: *mut *mut Vec<libc::c_char>,
    pub __mask_: usize,
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_std_basic_string_char___true_ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut slots: *mut *mut Vec<libc::c_char>,
        mut mask: usize,
        mut position: usize,
    ) {
        (&raw mut (*this).__slots_).write(slots);
        (&raw mut (*this).__mask_).write(mask);
        (&raw mut (*this).__position_).write(position);
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<Vec<libc::c_char>>> {
        let this =
            (this.as_ptr() as *const std___cpp2rust_deque_iterator_std_basic_string_char___true_);
        return LvalueRef::bind(
            &(*(*(*this)
                .__slots_
                .offset((((*this).__position_) & ((*this).__mask_)) as isize))),
        );
    }
    pub unsafe fn operator_inc_7(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_deque_iterator_std_basic_string_char___true_> {
        let this =
            (this.as_ptr() as *mut std___cpp2rust_deque_iterator_std_basic_string_char___true_);
        (*this).__position_.prefix_inc();
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std___cpp2rust_deque_iterator_std_basic_string_char___true_ {
    type DifferenceType = isize;
    type ValueType = Vec<libc::c_char>;
    type Pointer = *const Vec<libc::c_char>;
    type Reference = LvalueRef<Const<Vec<libc::c_char>>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
pub unsafe fn operator_ne_3(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_int__true_>>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_int__true_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_deque_iterator_int__true_);
    let b = (b.as_ptr() as *const std___cpp2rust_deque_iterator_int__true_);
    return (((*a).__position_) != ((*b).__position_));
}
pub unsafe fn operator_ne_4(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_std_basic_string_char___true_>>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_std_basic_string_char___true_>>,
) -> bool {
    let a = (a.as_ptr() as *const std___cpp2rust_deque_iterator_std_basic_string_char___true_);
    let b = (b.as_ptr() as *const std___cpp2rust_deque_iterator_std_basic_string_char___true_);
    return (((*a).__position_) != ((*b).__position_));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_deque_int__std_allocator_int__ {
    slots_: *mut *mut i32,
    capacity_: usize,
    first_: usize,
    size_: usize,
}
impl std_deque_int__std_allocator_int__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_6(
        this: *mut Self,
        other: LvalueRef<Const<std_deque_int__std_allocator_int__>>,
    ) {
        let other = (other.as_ptr() as *const std_deque_int__std_allocator_int__);
        (&raw mut (*this).slots_).write(std::ptr::null_mut());
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).first_).write(0_usize);
        (&raw mut (*this).size_).write(0_usize);
        ({
            let _first: std___cpp2rust_deque_iterator_int__true_ =
                std_deque_int__std_allocator_int__::begin_17(LvalueRef::bind(&raw const (*other)));
            let _last: std___cpp2rust_deque_iterator_int__true_ =
                std_deque_int__std_allocator_int__::end_20(LvalueRef::bind(&raw const (*other)));
            std_deque_int__std_allocator_int__ :: __append_63_class_std___cpp2rust_deque_iterator_int__true_ ( LvalueRef::bind(this ) , _first , _last , )
        });
    }
    pub unsafe fn constructor_7(
        this: *mut Self,
        other: RvalueRef<std_deque_int__std_allocator_int__>,
    ) {
        let other = (other.as_ptr() as *mut std_deque_int__std_allocator_int__);
        (&raw mut (*this).slots_).write((*other).slots_);
        (&raw mut (*this).capacity_).write((*other).capacity_);
        (&raw mut (*this).first_).write((*other).first_);
        (&raw mut (*this).size_).write((*other).size_);
        (*other).slots_ = std::ptr::null_mut();
        (*other).capacity_ = 0_usize;
        (*other).first_ = 0_usize;
        (*other).size_ = 0_usize;
    }
    pub unsafe fn begin_17(
        this: LvalueRef<Const<Self>>,
    ) -> std___cpp2rust_deque_iterator_int__true_ {
        let this = (this.as_ptr() as *const std_deque_int__std_allocator_int__);
        return std_deque_int__std_allocator_int__::__const_iterator(
            LvalueRef::bind(this),
            0_usize,
        );
    }
    pub unsafe fn end_20(this: LvalueRef<Const<Self>>) -> std___cpp2rust_deque_iterator_int__true_ {
        let this = (this.as_ptr() as *const std_deque_int__std_allocator_int__);
        return ({
            let _index: usize = (*this).size_;
            std_deque_int__std_allocator_int__::__const_iterator(LvalueRef::bind(this), _index)
        });
    }
    pub unsafe fn empty(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_deque_int__std_allocator_int__);
        return (((*this).size_) == (0_usize));
    }
    pub unsafe fn operator_index_34(this: LvalueRef<Self>, mut i: usize) -> LvalueRef<i32> {
        let this = (this.as_ptr() as *mut std_deque_int__std_allocator_int__);
        return LvalueRef::bind(
            &mut (*(*(*this).slots_.offset(
                ((((*this).first_).wrapping_add(i)) & (((*this).capacity_).wrapping_sub(1_usize)))
                    as isize,
            ))),
        );
    }
    pub unsafe fn front_38(this: LvalueRef<Self>) -> LvalueRef<i32> {
        let this = (this.as_ptr() as *mut std_deque_int__std_allocator_int__);
        return LvalueRef::bind(
            &mut (*((std_deque_int__std_allocator_int__::operator_index_34(
                LvalueRef::bind(&raw mut (*this)),
                0_usize,
            ))
            .as_ptr() as *mut i32)),
        );
    }
    pub unsafe fn back_40(this: LvalueRef<Self>) -> LvalueRef<i32> {
        let this = (this.as_ptr() as *mut std_deque_int__std_allocator_int__);
        return LvalueRef::bind(
            &mut (*(({
                let _i: usize = ((*this).size_).wrapping_sub(1_usize);
                std_deque_int__std_allocator_int__::operator_index_34(
                    LvalueRef::bind(&raw mut (*this)),
                    _i,
                )
            })
            .as_ptr() as *mut i32)),
        );
    }
    pub unsafe fn push_back_42(this: LvalueRef<Self>, value: LvalueRef<Const<i32>>) {
        let this = (this.as_ptr() as *mut std_deque_int__std_allocator_int__);
        let value = (value.as_ptr() as *const i32);
        std_deque_int__std_allocator_int__::__link_back(
            LvalueRef::bind(this),
            (Box::leak(Box::new((*value))) as *mut i32),
        );
    }
    pub unsafe fn push_back_43(this: LvalueRef<Self>, value: RvalueRef<i32>) {
        let this = (this.as_ptr() as *mut std_deque_int__std_allocator_int__);
        let value = (value.as_ptr() as *mut i32);
        std_deque_int__std_allocator_int__::__link_back(
            LvalueRef::bind(this),
            (Box::leak(Box::new((*value))) as *mut i32),
        );
    }
    pub unsafe fn pop_back(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_deque_int__std_allocator_int__);
        (*this).size_.prefix_dec();
        {
            let __p = (*(*this).slots_.offset(
                ((((*this).first_).wrapping_add((*this).size_))
                    & (((*this).capacity_).wrapping_sub(1_usize))) as isize,
            ));
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
    pub unsafe fn pop_front(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_deque_int__std_allocator_int__);
        {
            let __p = (*(*this)
                .slots_
                .offset((((*this).first_) & (((*this).capacity_).wrapping_sub(1_usize))) as isize));
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        (*this).first_.prefix_inc();
        (*this).size_.prefix_dec();
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_deque_int__std_allocator_int__);
        'loop_: while (((*this).size_) > (0_usize)) {
            std_deque_int__std_allocator_int__::pop_front(LvalueRef::bind(this));
        }
    }
    pub unsafe fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_deque_int__std_allocator_int__>,
    ) {
        let this = (this.as_ptr() as *mut std_deque_int__std_allocator_int__);
        let other = (other.as_ptr() as *mut std_deque_int__std_allocator_int__);
        swap(
            (&mut (*this).slots_).bind_lvalue(),
            (&mut (*other).slots_).bind_lvalue(),
        );
        swap(
            ((&mut (*this).capacity_ as *mut usize).cast::<u64>()).bind_lvalue(),
            ((&mut (*other).capacity_ as *mut usize).cast::<u64>()).bind_lvalue(),
        );
        swap(
            ((&mut (*this).first_ as *mut usize).cast::<u64>()).bind_lvalue(),
            ((&mut (*other).first_ as *mut usize).cast::<u64>()).bind_lvalue(),
        );
        swap(
            ((&mut (*this).size_ as *mut usize).cast::<u64>()).bind_lvalue(),
            ((&mut (*other).size_ as *mut usize).cast::<u64>()).bind_lvalue(),
        );
    }
    unsafe fn __const_iterator(
        this: LvalueRef<Const<Self>>,
        mut index: usize,
    ) -> std___cpp2rust_deque_iterator_int__true_ {
        let this = (this.as_ptr() as *const std_deque_int__std_allocator_int__);
        return {
            let mut __v: std___cpp2rust_deque_iterator_int__true_ = ZeroInitialization::zero_init();
            std___cpp2rust_deque_iterator_int__true_::constructor_2(
                &raw mut __v,
                (*this).slots_,
                ((*this).capacity_).wrapping_sub(1_usize),
                ((*this).first_).wrapping_add(index),
            );
            __v
        };
    }
    unsafe fn __reserve_one(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_deque_int__std_allocator_int__);
        if (((*this).size_) < ((*this).capacity_)) {
            return;
        }
        let mut capacity: usize = if (((*this).capacity_) == (0_usize)) {
            8_usize
        } else {
            ((*this).capacity_).wrapping_mul(2_usize)
        };
        let mut slots: *mut *mut i32 = Box::leak(
            (0..capacity)
                .map(|_| std::ptr::null_mut())
                .collect::<Box<[*mut i32]>>(),
        )
        .as_mut_ptr();
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < ((*this).size_)) {
                'for_body: {
                    (*slots.offset((i) as isize)) = (*(*this).slots_.offset(
                        ((((*this).first_).wrapping_add(i))
                            & (((*this).capacity_).wrapping_sub(1_usize)))
                            as isize,
                    ));
                }
                i.prefix_inc();
            }
        }
        {
            let __p = (*this).slots_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<*mut i32>(),
                )))
            }
        };
        (*this).slots_ = slots;
        (*this).capacity_ = capacity;
        (*this).first_ = 0_usize;
    }
    unsafe fn __link_back(this: LvalueRef<Self>, mut value: *mut i32) {
        let this = (this.as_ptr() as *mut std_deque_int__std_allocator_int__);
        std_deque_int__std_allocator_int__::__reserve_one(LvalueRef::bind(this));
        (*(*this).slots_.offset(
            ((((*this).first_).wrapping_add((*this).size_))
                & (((*this).capacity_).wrapping_sub(1_usize))) as isize,
        )) = value;
        (*this).size_.prefix_inc();
    }
    pub unsafe fn assign_12_class_std___cpp2rust_deque_iterator_int__true__0(
        this: LvalueRef<Self>,
        mut first: std___cpp2rust_deque_iterator_int__true_,
        mut last: std___cpp2rust_deque_iterator_int__true_,
    ) {
        let this = (this.as_ptr() as *mut std_deque_int__std_allocator_int__);
        let mut assigned: usize = 0_usize;
        'loop_: while ((assigned) < ((*this).size_))
            && ({
                let _a: *const std___cpp2rust_deque_iterator_int__true_ = &first;
                operator_ne_3(LvalueRef::bind(_a), LvalueRef::bind(&last))
            })
        {
            (*((std_deque_int__std_allocator_int__::operator_index_34(
                LvalueRef::bind(&raw mut (*this)),
                assigned,
            ))
            .as_ptr() as *mut i32)) = (*((std___cpp2rust_deque_iterator_int__true_::operator_deref(
                LvalueRef::bind(&raw const first),
            ))
            .as_ptr() as *const i32));
            assigned.prefix_inc();
            std___cpp2rust_deque_iterator_int__true_::operator_inc_7(LvalueRef::bind(
                &raw mut first,
            ));
        }
        'loop_: while (((*this).size_) > (assigned)) {
            std_deque_int__std_allocator_int__::pop_back(LvalueRef::bind(this));
        }
        std_deque_int__std_allocator_int__ :: __append_63_class_std___cpp2rust_deque_iterator_int__true_ ( LvalueRef::bind(this ) , first , last , ) ;
    }
    pub unsafe fn emplace_back_44_int(
        this: LvalueRef<Self>,
        args: RvalueRef<i32>,
    ) -> LvalueRef<i32> {
        let this = (this.as_ptr() as *mut std_deque_int__std_allocator_int__);
        let args = (args.as_ptr() as *mut i32);
        std_deque_int__std_allocator_int__::__link_back(
            LvalueRef::bind(this),
            (Box::leak(Box::new((*args))) as *mut i32),
        );
        return LvalueRef::bind(
            ((std_deque_int__std_allocator_int__::back_40(LvalueRef::bind(this))).as_ptr()
                as *mut i32),
        );
    }
    unsafe fn __append_63_class_std___cpp2rust_deque_iterator_int__true_(
        this: LvalueRef<Self>,
        mut first: std___cpp2rust_deque_iterator_int__true_,
        mut last: std___cpp2rust_deque_iterator_int__true_,
    ) {
        let this = (this.as_ptr() as *mut std_deque_int__std_allocator_int__);
        'loop_: while ({
            let _a: *const std___cpp2rust_deque_iterator_int__true_ = &first;
            operator_ne_3(LvalueRef::bind(_a), LvalueRef::bind(&last))
        }) {
            std_deque_int__std_allocator_int__::push_back_42(
                LvalueRef::bind(this),
                LvalueRef::bind(
                    &(*((std___cpp2rust_deque_iterator_int__true_::operator_deref(LvalueRef::bind(
                        &raw const first,
                    )))
                    .as_ptr() as *const i32)),
                ),
            );
            std___cpp2rust_deque_iterator_int__true_::operator_inc_7(LvalueRef::bind(
                &raw mut first,
            ));
        }
    }
}
impl Destructible for std_deque_int__std_allocator_int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_deque_int__std_allocator_int__);
        std_deque_int__std_allocator_int__::clear(LvalueRef::bind(this));
        {
            let __p = (*this).slots_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<*mut i32>(),
                )))
            }
        };
    }
}
impl CopyAssignable for std_deque_int__std_allocator_int__ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_deque_int__std_allocator_int__>>,
    ) -> LvalueRef<std_deque_int__std_allocator_int__> {
        let this = (this.as_ptr() as *mut std_deque_int__std_allocator_int__);
        let other = (other.as_ptr() as *const std_deque_int__std_allocator_int__);
        if (((this).cast_const()) != (other)) {
            ({
                let _first: std___cpp2rust_deque_iterator_int__true_ =
                    std_deque_int__std_allocator_int__::begin_17(LvalueRef::bind(
                        &raw const (*other),
                    ));
                let _last: std___cpp2rust_deque_iterator_int__true_ =
                    std_deque_int__std_allocator_int__::end_20(LvalueRef::bind(
                        &raw const (*other),
                    ));
                std_deque_int__std_allocator_int__ :: assign_12_class_std___cpp2rust_deque_iterator_int__true__0 ( LvalueRef::bind(this ) , _first , _last , )
            });
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for std_deque_int__std_allocator_int__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_deque_int__std_allocator_int__>,
    ) -> LvalueRef<std_deque_int__std_allocator_int__> {
        let this = (this.as_ptr() as *mut std_deque_int__std_allocator_int__);
        let other = (other.as_ptr() as *mut std_deque_int__std_allocator_int__);
        if ((this) != (other)) {
            std_deque_int__std_allocator_int__::clear(LvalueRef::bind(this));
            std_deque_int__std_allocator_int__::swap(LvalueRef::bind(this), LvalueRef::bind(other));
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl Default for std_deque_int__std_allocator_int__ {
    fn default() -> Self {
        unsafe {
            std_deque_int__std_allocator_int__ {
                slots_: std::ptr::null_mut(),
                capacity_: 0_usize,
                first_: 0_usize,
                size_: 0_usize,
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_deque_std_basic_string_char___std_allocator_std_basic_string_char___ {
    slots_: *mut *mut Vec<libc::c_char>,
    capacity_: usize,
    first_: usize,
    size_: usize,
}
impl std_deque_std_basic_string_char___std_allocator_std_basic_string_char___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_6(
        this: *mut Self,
        other: LvalueRef<
            Const<std_deque_std_basic_string_char___std_allocator_std_basic_string_char___>,
        >,
    ) {
        let other = (other.as_ptr()
            as *const std_deque_std_basic_string_char___std_allocator_std_basic_string_char___);
        (&raw mut (*this).slots_).write(std::ptr::null_mut());
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).first_).write(0_usize);
        (&raw mut (*this).size_).write(0_usize);
        ({
            let _first: std___cpp2rust_deque_iterator_std_basic_string_char___true_ =
                std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::begin_17(
                    LvalueRef::bind(&raw const (*other)),
                );
            let _last: std___cpp2rust_deque_iterator_std_basic_string_char___true_ =
                std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::end_20(
                    LvalueRef::bind(&raw const (*other)),
                );
            std_deque_std_basic_string_char___std_allocator_std_basic_string_char___ :: __append_63_class_std___cpp2rust_deque_iterator_class_std_basic_string_char___true_ ( LvalueRef::bind(this ) , _first , _last , )
        });
    }
    pub unsafe fn constructor_7(
        this: *mut Self,
        other: RvalueRef<std_deque_std_basic_string_char___std_allocator_std_basic_string_char___>,
    ) {
        let other = (other.as_ptr()
            as *mut std_deque_std_basic_string_char___std_allocator_std_basic_string_char___);
        (&raw mut (*this).slots_).write((*other).slots_);
        (&raw mut (*this).capacity_).write((*other).capacity_);
        (&raw mut (*this).first_).write((*other).first_);
        (&raw mut (*this).size_).write((*other).size_);
        (*other).slots_ = std::ptr::null_mut();
        (*other).capacity_ = 0_usize;
        (*other).first_ = 0_usize;
        (*other).size_ = 0_usize;
    }
    pub unsafe fn begin_17(
        this: LvalueRef<Const<Self>>,
    ) -> std___cpp2rust_deque_iterator_std_basic_string_char___true_ {
        let this = (this.as_ptr()
            as *const std_deque_std_basic_string_char___std_allocator_std_basic_string_char___);
        return std_deque_std_basic_string_char___std_allocator_std_basic_string_char___ :: __const_iterator ( LvalueRef::bind(this ) , 0_usize , ) ;
    }
    pub unsafe fn end_20(
        this: LvalueRef<Const<Self>>,
    ) -> std___cpp2rust_deque_iterator_std_basic_string_char___true_ {
        let this = (this.as_ptr()
            as *const std_deque_std_basic_string_char___std_allocator_std_basic_string_char___);
        return ({
            let _index: usize = (*this).size_;
            std_deque_std_basic_string_char___std_allocator_std_basic_string_char___ :: __const_iterator ( LvalueRef::bind(this ) , _index , )
        });
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = (this.as_ptr()
            as *const std_deque_std_basic_string_char___std_allocator_std_basic_string_char___);
        return (*this).size_;
    }
    pub unsafe fn operator_index_34(
        this: LvalueRef<Self>,
        mut i: usize,
    ) -> LvalueRef<Vec<libc::c_char>> {
        let this = (this.as_ptr()
            as *mut std_deque_std_basic_string_char___std_allocator_std_basic_string_char___);
        return LvalueRef::bind(
            &mut (*(*(*this).slots_.offset(
                ((((*this).first_).wrapping_add(i)) & (((*this).capacity_).wrapping_sub(1_usize)))
                    as isize,
            ))),
        );
    }
    pub unsafe fn back_40(this: LvalueRef<Self>) -> LvalueRef<Vec<libc::c_char>> {
        let this = (this.as_ptr()
            as *mut std_deque_std_basic_string_char___std_allocator_std_basic_string_char___);
        return LvalueRef ::bind ( & mut ( * ((( { let _i: usize  = ( ( * this ) . size_ ) . wrapping_sub ( 1_usize ) ; std_deque_std_basic_string_char___std_allocator_std_basic_string_char___ :: operator_index_34 ( LvalueRef::bind(&raw mut ( ( * this ) ) ) , _i , ) } ) ).as_ptr() as *mut Vec<libc::c_char> ) ) ) ;
    }
    pub unsafe fn push_back_42(this: LvalueRef<Self>, value: LvalueRef<Const<Vec<libc::c_char>>>) {
        let this = (this.as_ptr()
            as *mut std_deque_std_basic_string_char___std_allocator_std_basic_string_char___);
        let value = (value.as_ptr() as *const Vec<libc::c_char>);
        std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::__link_back(
            LvalueRef::bind(this),
            (Box::leak(Box::new((*value).clone())) as *mut Vec<libc::c_char>),
        );
    }
    pub unsafe fn push_back_43(this: LvalueRef<Self>, value: RvalueRef<Vec<libc::c_char>>) {
        let this = (this.as_ptr()
            as *mut std_deque_std_basic_string_char___std_allocator_std_basic_string_char___);
        let value = (value.as_ptr() as *mut Vec<libc::c_char>);
        std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::__link_back(
            LvalueRef::bind(this),
            (Box::leak(Box::new(std::mem::replace((&mut (*value)), vec![0])))
                as *mut Vec<libc::c_char>),
        );
    }
    pub unsafe fn pop_back(this: LvalueRef<Self>) {
        let this = (this.as_ptr()
            as *mut std_deque_std_basic_string_char___std_allocator_std_basic_string_char___);
        (*this).size_.prefix_dec();
        {
            let __p = (*(*this).slots_.offset(
                ((((*this).first_).wrapping_add((*this).size_))
                    & (((*this).capacity_).wrapping_sub(1_usize))) as isize,
            ));
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
    pub unsafe fn pop_front(this: LvalueRef<Self>) {
        let this = (this.as_ptr()
            as *mut std_deque_std_basic_string_char___std_allocator_std_basic_string_char___);
        {
            let __p = (*(*this)
                .slots_
                .offset((((*this).first_) & (((*this).capacity_).wrapping_sub(1_usize))) as isize));
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        (*this).first_.prefix_inc();
        (*this).size_.prefix_dec();
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = (this.as_ptr()
            as *mut std_deque_std_basic_string_char___std_allocator_std_basic_string_char___);
        'loop_: while (((*this).size_) > (0_usize)) {
            std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::pop_front(
                LvalueRef::bind(this),
            );
        }
    }
    pub unsafe fn swap(
        this: LvalueRef<Self>,
        other: LvalueRef<std_deque_std_basic_string_char___std_allocator_std_basic_string_char___>,
    ) {
        let this = (this.as_ptr()
            as *mut std_deque_std_basic_string_char___std_allocator_std_basic_string_char___);
        let other = (other.as_ptr()
            as *mut std_deque_std_basic_string_char___std_allocator_std_basic_string_char___);
        swap(
            (&mut (*this).slots_).bind_lvalue(),
            (&mut (*other).slots_).bind_lvalue(),
        );
        swap(
            ((&mut (*this).capacity_ as *mut usize).cast::<u64>()).bind_lvalue(),
            ((&mut (*other).capacity_ as *mut usize).cast::<u64>()).bind_lvalue(),
        );
        swap(
            ((&mut (*this).first_ as *mut usize).cast::<u64>()).bind_lvalue(),
            ((&mut (*other).first_ as *mut usize).cast::<u64>()).bind_lvalue(),
        );
        swap(
            ((&mut (*this).size_ as *mut usize).cast::<u64>()).bind_lvalue(),
            ((&mut (*other).size_ as *mut usize).cast::<u64>()).bind_lvalue(),
        );
    }
    unsafe fn __const_iterator(
        this: LvalueRef<Const<Self>>,
        mut index: usize,
    ) -> std___cpp2rust_deque_iterator_std_basic_string_char___true_ {
        let this = (this.as_ptr()
            as *const std_deque_std_basic_string_char___std_allocator_std_basic_string_char___);
        return {
            let mut __v: std___cpp2rust_deque_iterator_std_basic_string_char___true_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_deque_iterator_std_basic_string_char___true_::constructor_2(
                &raw mut __v,
                (*this).slots_,
                ((*this).capacity_).wrapping_sub(1_usize),
                ((*this).first_).wrapping_add(index),
            );
            __v
        };
    }
    unsafe fn __reserve_one(this: LvalueRef<Self>) {
        let this = (this.as_ptr()
            as *mut std_deque_std_basic_string_char___std_allocator_std_basic_string_char___);
        if (((*this).size_) < ((*this).capacity_)) {
            return;
        }
        let mut capacity: usize = if (((*this).capacity_) == (0_usize)) {
            8_usize
        } else {
            ((*this).capacity_).wrapping_mul(2_usize)
        };
        let mut slots: *mut *mut Vec<libc::c_char> = Box::leak(
            (0..capacity)
                .map(|_| std::ptr::null_mut())
                .collect::<Box<[*mut Vec<libc::c_char>]>>(),
        )
        .as_mut_ptr();
        {
            let mut i: usize = 0_usize;
            'loop_: while ((i) < ((*this).size_)) {
                'for_body: {
                    (*slots.offset((i) as isize)) = (*(*this).slots_.offset(
                        ((((*this).first_).wrapping_add(i))
                            & (((*this).capacity_).wrapping_sub(1_usize)))
                            as isize,
                    ));
                }
                i.prefix_inc();
            }
        }
        {
            let __p = (*this).slots_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<*mut Vec<libc::c_char>>(),
                )))
            }
        };
        (*this).slots_ = slots;
        (*this).capacity_ = capacity;
        (*this).first_ = 0_usize;
    }
    unsafe fn __link_back(this: LvalueRef<Self>, mut value: *mut Vec<libc::c_char>) {
        let this = (this.as_ptr()
            as *mut std_deque_std_basic_string_char___std_allocator_std_basic_string_char___);
        std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::__reserve_one(
            LvalueRef::bind(this),
        );
        (*(*this).slots_.offset(
            ((((*this).first_).wrapping_add((*this).size_))
                & (((*this).capacity_).wrapping_sub(1_usize))) as isize,
        )) = value;
        (*this).size_.prefix_inc();
    }
    pub unsafe fn assign_12_class_std___cpp2rust_deque_iterator_class_std_basic_string_char___true__0(
        this: LvalueRef<Self>,
        mut first: std___cpp2rust_deque_iterator_std_basic_string_char___true_,
        mut last: std___cpp2rust_deque_iterator_std_basic_string_char___true_,
    ) {
        let this = (this.as_ptr()
            as *mut std_deque_std_basic_string_char___std_allocator_std_basic_string_char___);
        let mut assigned: usize = 0_usize;
        'loop_: while ((assigned) < ((*this).size_))
            && ({
                let _a: *const std___cpp2rust_deque_iterator_std_basic_string_char___true_ = &first;
                operator_ne_4(LvalueRef::bind(_a), LvalueRef::bind(&last))
            })
        {
            match ((((std_deque_std_basic_string_char___std_allocator_std_basic_string_char___ :: operator_index_34 ( LvalueRef::bind(&raw mut ( ( * this ) ) ) , assigned , ) ).as_ptr() as *mut Vec<libc::c_char> )  as *mut Vec<libc::c_char> ), (((std___cpp2rust_deque_iterator_std_basic_string_char___true_ :: operator_deref ( LvalueRef::bind(&raw const first ) , ) ).as_ptr() as *const Vec<libc::c_char> )  as *const Vec<libc::c_char> ),) { (__tmp_6, __tmp_7,) => { {( * __tmp_6 ) = ((( * __tmp_7 ) ).clone()) ;
} } } ;
            assigned.prefix_inc();
            std___cpp2rust_deque_iterator_std_basic_string_char___true_::operator_inc_7(
                LvalueRef::bind(&raw mut first),
            );
        }
        'loop_: while (((*this).size_) > (assigned)) {
            std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::pop_back(
                LvalueRef::bind(this),
            );
        }
        std_deque_std_basic_string_char___std_allocator_std_basic_string_char___ :: __append_63_class_std___cpp2rust_deque_iterator_class_std_basic_string_char___true_ ( LvalueRef::bind(this ) , first , last , ) ;
    }
    pub unsafe fn emplace_back_44_const_char__ref_arr2arr(
        this: LvalueRef<Self>,
        args: *const [libc::c_char; 2],
    ) -> LvalueRef<Vec<libc::c_char>> {
        let this = (this.as_ptr()
            as *mut std_deque_std_basic_string_char___std_allocator_std_basic_string_char___);
        std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::__link_back(
            LvalueRef::bind(this),
            (Box::leak(Box::new({
                let mut __tmp_8 = { (*args).as_ptr() };
                std::slice::from_raw_parts(
                    (__tmp_8),
                    (0..).take_while(|&i| *(__tmp_8).add(i) != 0).count() + 1,
                )
                .to_vec()
            })) as *mut Vec<libc::c_char>),
        );
        return LvalueRef::bind(
            ((std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::back_40(
                LvalueRef::bind(this),
            ))
            .as_ptr() as *mut Vec<libc::c_char>),
        );
    }
    unsafe fn __append_63_class_std___cpp2rust_deque_iterator_class_std_basic_string_char___true_(
        this: LvalueRef<Self>,
        mut first: std___cpp2rust_deque_iterator_std_basic_string_char___true_,
        mut last: std___cpp2rust_deque_iterator_std_basic_string_char___true_,
    ) {
        let this = (this.as_ptr()
            as *mut std_deque_std_basic_string_char___std_allocator_std_basic_string_char___);
        'loop_: while ({
            let _a: *const std___cpp2rust_deque_iterator_std_basic_string_char___true_ = &first;
            operator_ne_4(LvalueRef::bind(_a), LvalueRef::bind(&last))
        }) {
            std_deque_std_basic_string_char___std_allocator_std_basic_string_char___ :: push_back_42 ( LvalueRef::bind(this ) , LvalueRef ::bind ( & ( * ((std___cpp2rust_deque_iterator_std_basic_string_char___true_ :: operator_deref ( LvalueRef::bind(&raw const first ) , ) ).as_ptr() as *const Vec<libc::c_char> ) ) ) , ) ;
            std___cpp2rust_deque_iterator_std_basic_string_char___true_::operator_inc_7(
                LvalueRef::bind(&raw mut first),
            );
        }
    }
}
impl Destructible for std_deque_std_basic_string_char___std_allocator_std_basic_string_char___ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr()
            as *mut std_deque_std_basic_string_char___std_allocator_std_basic_string_char___);
        std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::clear(
            LvalueRef::bind(this),
        );
        {
            let __p = (*this).slots_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<*mut Vec<libc::c_char>>(),
                )))
            }
        };
    }
}
impl CopyAssignable for std_deque_std_basic_string_char___std_allocator_std_basic_string_char___ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<std_deque_std_basic_string_char___std_allocator_std_basic_string_char___>,
        >,
    ) -> LvalueRef<std_deque_std_basic_string_char___std_allocator_std_basic_string_char___> {
        let this = (this.as_ptr()
            as *mut std_deque_std_basic_string_char___std_allocator_std_basic_string_char___);
        let other = (other.as_ptr()
            as *const std_deque_std_basic_string_char___std_allocator_std_basic_string_char___);
        if (((this).cast_const()) != (other)) {
            ({
                let _first: std___cpp2rust_deque_iterator_std_basic_string_char___true_  = std_deque_std_basic_string_char___std_allocator_std_basic_string_char___ :: begin_17 ( LvalueRef::bind(&raw const ( * other ) ) , ) ;
                let _last: std___cpp2rust_deque_iterator_std_basic_string_char___true_  = std_deque_std_basic_string_char___std_allocator_std_basic_string_char___ :: end_20 ( LvalueRef::bind(&raw const ( * other ) ) , ) ;
                std_deque_std_basic_string_char___std_allocator_std_basic_string_char___ :: assign_12_class_std___cpp2rust_deque_iterator_class_std_basic_string_char___true__0 ( LvalueRef::bind(this ) , _first , _last , )
            });
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for std_deque_std_basic_string_char___std_allocator_std_basic_string_char___ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_deque_std_basic_string_char___std_allocator_std_basic_string_char___>,
    ) -> LvalueRef<std_deque_std_basic_string_char___std_allocator_std_basic_string_char___> {
        let this = (this.as_ptr()
            as *mut std_deque_std_basic_string_char___std_allocator_std_basic_string_char___);
        let other = (other.as_ptr()
            as *mut std_deque_std_basic_string_char___std_allocator_std_basic_string_char___);
        if ((this) != (other)) {
            std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::clear(
                LvalueRef::bind(this),
            );
            std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::swap(
                LvalueRef::bind(this),
                LvalueRef::bind(other),
            );
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl Default for std_deque_std_basic_string_char___std_allocator_std_basic_string_char___ {
    fn default() -> Self {
        unsafe {
            std_deque_std_basic_string_char___std_allocator_std_basic_string_char___ {
                slots_: std::ptr::null_mut(),
                capacity_: 0_usize,
                first_: 0_usize,
                size_: 0_usize,
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_queue_int__std_deque_int__std_allocator_int___ {
    c: std_deque_int__std_allocator_int__,
}
impl std_queue_int__std_deque_int__std_allocator_int___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn empty(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_queue_int__std_deque_int__std_allocator_int___);
        return std_deque_int__std_allocator_int__::empty(LvalueRef::bind(&raw const (*this).c));
    }
    pub unsafe fn front_6(this: LvalueRef<Self>) -> LvalueRef<i32> {
        let this = (this.as_ptr() as *mut std_queue_int__std_deque_int__std_allocator_int___);
        return LvalueRef::bind(
            ((std_deque_int__std_allocator_int__::front_38(LvalueRef::bind(&raw mut (*this).c)))
                .as_ptr() as *mut i32),
        );
    }
    pub unsafe fn push_11(this: LvalueRef<Self>, value: RvalueRef<i32>) {
        let this = (this.as_ptr() as *mut std_queue_int__std_deque_int__std_allocator_int___);
        let value = (value.as_ptr() as *mut i32);
        std_deque_int__std_allocator_int__::push_back_43(
            LvalueRef::bind(&raw mut (*this).c),
            RvalueRef::bind(value),
        );
    }
    pub unsafe fn pop(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut std_queue_int__std_deque_int__std_allocator_int___);
        std_deque_int__std_allocator_int__::pop_front(LvalueRef::bind(&raw mut (*this).c));
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: LvalueRef<Const<std_queue_int__std_deque_int__std_allocator_int___>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std_queue_int__std_deque_int__std_allocator_int___);
        std_deque_int__std_allocator_int__::constructor_6(
            &raw mut (*this).c,
            LvalueRef::bind(&(*_a0).c),
        );
    }
    pub unsafe fn constructor_6(
        this: *mut Self,
        _a0: RvalueRef<std_queue_int__std_deque_int__std_allocator_int___>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std_queue_int__std_deque_int__std_allocator_int___);
        std_deque_int__std_allocator_int__::constructor_7(
            &raw mut (*this).c,
            RvalueRef::bind(&mut (*_a0).c),
        );
    }
    pub unsafe fn emplace_12_int(this: LvalueRef<Self>, args: RvalueRef<i32>) -> LvalueRef<i32> {
        let this = (this.as_ptr() as *mut std_queue_int__std_deque_int__std_allocator_int___);
        let args = (args.as_ptr() as *mut i32);
        return LvalueRef::bind(
            ((std_deque_int__std_allocator_int__::emplace_back_44_int(
                LvalueRef::bind(&raw mut (*this).c),
                RvalueRef::bind(args),
            ))
            .as_ptr() as *mut i32),
        );
    }
}
impl Default for std_queue_int__std_deque_int__std_allocator_int___ {
    fn default() -> Self {
        unsafe {
            std_queue_int__std_deque_int__std_allocator_int___ {
                c: <std_deque_int__std_allocator_int__>::default(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_priority_queue_int__std_vector_int__std_allocator_int____std_less_int__ {
    c: CxxVector<i32>,
    comp: std_less_int_,
}
impl std_priority_queue_int__std_vector_int__std_allocator_int____std_less_int__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        Constructor::construct((&raw mut (*this).c), ());
        (&raw mut (*this).comp).write(<std_less_int_>::default());
    }
    pub unsafe fn empty(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr()
            as *const std_priority_queue_int__std_vector_int__std_allocator_int____std_less_int__);
        return ((*this).c).empty();
    }
    pub unsafe fn top(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = (this.as_ptr()
            as *const std_priority_queue_int__std_vector_int__std_allocator_int____std_less_int__);
        return LvalueRef::bind(&*((*this).c).front());
    }
    pub unsafe fn push_9(this: LvalueRef<Self>, value: LvalueRef<Const<i32>>) {
        let this = (this.as_ptr()
            as *mut std_priority_queue_int__std_vector_int__std_allocator_int____std_less_int__);
        let value = (value.as_ptr() as *const i32);
        CxxVector::push_back((&mut (*this).c).bind_lvalue(), (*value));
        {
            temporary!(__tmp_9: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_10: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_9 = ((*this).c).begin());
                temporary!(__tmp_10 = ((*this).c).end());
                let _comp: std_less_int_ = (*this).comp;
                push_heap_5(
                    ParameterObject::bind(&mut __tmp_9),
                    ParameterObject::bind(&mut __tmp_10),
                    _comp,
                )
            })
        };
    }
    pub unsafe fn pop(this: LvalueRef<Self>) {
        let this = (this.as_ptr()
            as *mut std_priority_queue_int__std_vector_int__std_allocator_int____std_less_int__);
        {
            temporary!(__tmp_11: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_12: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_11 = ((*this).c).begin());
                temporary!(__tmp_12 = ((*this).c).end());
                let _comp: std_less_int_ = (*this).comp;
                pop_heap_6(
                    ParameterObject::bind(&mut __tmp_11),
                    ParameterObject::bind(&mut __tmp_12),
                    _comp,
                )
            })
        };
        CxxVector::pop_back((&mut (*this).c).bind_lvalue());
    }
    pub unsafe fn constructor_8(
        this: *mut Self,
        _a0: RvalueRef<std_priority_queue_int__std_vector_int__std_allocator_int____std_less_int__>,
    ) {
        let _a0 = (_a0.as_ptr()
            as *mut std_priority_queue_int__std_vector_int__std_allocator_int____std_less_int__);
        Constructor::construct((&raw mut (*this).c), ((&mut (*_a0).c).bind_rvalue(),));
        (&raw mut (*this).comp).write((*_a0).comp);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_priority_queue_int__std_vector_int__std_allocator_int____std_greater_int__ {
    c: CxxVector<i32>,
    comp: std_greater_int_,
}
impl std_priority_queue_int__std_vector_int__std_allocator_int____std_greater_int__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        Constructor::construct((&raw mut (*this).c), ());
        (&raw mut (*this).comp).write(<std_greater_int_>::default());
    }
    pub unsafe fn empty(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_priority_queue_int__std_vector_int__std_allocator_int____std_greater_int__ );
        return ((*this).c).empty();
    }
    pub unsafe fn top(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = (this.as_ptr() as *const std_priority_queue_int__std_vector_int__std_allocator_int____std_greater_int__ );
        return LvalueRef::bind(&*((*this).c).front());
    }
    pub unsafe fn push_9(this: LvalueRef<Self>, value: LvalueRef<Const<i32>>) {
        let this = (this.as_ptr()
            as *mut std_priority_queue_int__std_vector_int__std_allocator_int____std_greater_int__);
        let value = (value.as_ptr() as *const i32);
        CxxVector::push_back((&mut (*this).c).bind_lvalue(), (*value));
        {
            temporary!(__tmp_13: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_14: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_13 = ((*this).c).begin());
                temporary!(__tmp_14 = ((*this).c).end());
                let _comp: std_greater_int_ = (*this).comp;
                push_heap_7(
                    ParameterObject::bind(&mut __tmp_13),
                    ParameterObject::bind(&mut __tmp_14),
                    _comp,
                )
            })
        };
    }
    pub unsafe fn pop(this: LvalueRef<Self>) {
        let this = (this.as_ptr()
            as *mut std_priority_queue_int__std_vector_int__std_allocator_int____std_greater_int__);
        {
            temporary!(__tmp_15: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            temporary!(__tmp_16: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_15 = ((*this).c).begin());
                temporary!(__tmp_16 = ((*this).c).end());
                let _comp: std_greater_int_ = (*this).comp;
                pop_heap_8(
                    ParameterObject::bind(&mut __tmp_15),
                    ParameterObject::bind(&mut __tmp_16),
                    _comp,
                )
            })
        };
        CxxVector::pop_back((&mut (*this).c).bind_lvalue());
    }
    pub unsafe fn constructor_8(
        this: *mut Self,
        _a0: RvalueRef<
            std_priority_queue_int__std_vector_int__std_allocator_int____std_greater_int__,
        >,
    ) {
        let _a0 = (_a0.as_ptr()
            as *mut std_priority_queue_int__std_vector_int__std_allocator_int____std_greater_int__);
        Constructor::construct((&raw mut (*this).c), ((&mut (*_a0).c).bind_rvalue(),));
        (&raw mut (*this).comp).write((*_a0).comp);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_priority_queue_N__std_vector_N__std_allocator_N____std_less_N__ {
    c: CxxVector<N>,
    comp: std_less_N_,
}
impl std_priority_queue_N__std_vector_N__std_allocator_N____std_less_N__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        Constructor::construct((&raw mut (*this).c), ());
        (&raw mut (*this).comp).write(<std_less_N_>::default());
    }
    pub unsafe fn top(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<N>> {
        let this = (this.as_ptr()
            as *const std_priority_queue_N__std_vector_N__std_allocator_N____std_less_N__);
        return LvalueRef::bind(&*((*this).c).front());
    }
    pub unsafe fn push_10(this: LvalueRef<Self>, value: RvalueRef<N>) {
        let this = (this.as_ptr()
            as *mut std_priority_queue_N__std_vector_N__std_allocator_N____std_less_N__);
        let value = (value.as_ptr() as *mut N);
        CxxVector::push_back((&mut (*this).c).bind_lvalue(), (value).bind_rvalue());
        {
            temporary!(__tmp_17: RandomAccessIterator<N> = ZeroInitialization::zero_init());
            temporary!(__tmp_18: RandomAccessIterator<N> = ZeroInitialization::zero_init());
            ({
                temporary!(__tmp_17 = ((*this).c).begin());
                temporary!(__tmp_18 = ((*this).c).end());
                let _comp: std_less_N_ = (*this).comp;
                push_heap_9(
                    ParameterObject::bind(&mut __tmp_17),
                    ParameterObject::bind(&mut __tmp_18),
                    _comp,
                )
            })
        };
    }
    pub unsafe fn constructor_8(
        this: *mut Self,
        _a0: RvalueRef<std_priority_queue_N__std_vector_N__std_allocator_N____std_less_N__>,
    ) {
        let _a0 = (_a0.as_ptr()
            as *mut std_priority_queue_N__std_vector_N__std_allocator_N____std_less_N__);
        Constructor::construct((&raw mut (*this).c), ((&mut (*_a0).c).bind_rvalue(),));
        (&raw mut (*this).comp).write((*_a0).comp);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, CopyAssignable, MoveAssignable)]
pub struct std_priority_queue_std_pair_int__int___std_vector_std_pair_int__int___std_allocator_std_pair_int__int______lambda_at_stack_queue_cpp_49_14__
{
    c: CxxVector<(i32, i32)>,
    comp: FnPtr<fn(ParameterObject<(i32, i32)>, ParameterObject<(i32, i32)>) -> bool>,
}
impl std_priority_queue_std_pair_int__int___std_vector_std_pair_int__int___std_allocator_std_pair_int__int______lambda_at_stack_queue_cpp_49_14__ { pub unsafe fn constructor_2(this: *mut Self, compare: LvalueRef<Const<FnPtr<fn(ParameterObject<(i32, i32) >,ParameterObject<(i32, i32) >,) -> bool > >>, ) { let compare = (compare.as_ptr() as *const FnPtr<fn(ParameterObject<(i32, i32) >,ParameterObject<(i32, i32) >,) -> bool > ); Constructor::construct((&raw mut (*this).c), ()) ;
(&raw mut (*this).comp).write(( * compare ) .copy_from() ); } pub unsafe fn empty ( this: LvalueRef<Const<Self>> , ) -> bool { let this = (this.as_ptr() as *const std_priority_queue_std_pair_int__int___std_vector_std_pair_int__int___std_allocator_std_pair_int__int______lambda_at_stack_queue_cpp_49_14__ ); return (( * this ) . c ).empty() ;
} pub unsafe fn top ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<(i32, i32) >> { let this = (this.as_ptr() as *const std_priority_queue_std_pair_int__int___std_vector_std_pair_int__int___std_allocator_std_pair_int__int______lambda_at_stack_queue_cpp_49_14__ ); return LvalueRef ::bind ( & *(( * this ) . c ).front() ) ;
} pub unsafe fn push_10 ( this: LvalueRef<Self> , value: RvalueRef<(i32, i32) >, ) { let this = (this.as_ptr() as *mut std_priority_queue_std_pair_int__int___std_vector_std_pair_int__int___std_allocator_std_pair_int__int______lambda_at_stack_queue_cpp_49_14__ ); let value = (value.as_ptr() as *mut (i32, i32) ); CxxVector::push_back((& mut ( * this ) . c ).bind_lvalue(), (value ).bind_rvalue()) ;
{ temporary!(__tmp_19: RandomAccessIterator<(i32, i32)> = ZeroInitialization::zero_init());temporary!(__tmp_20: RandomAccessIterator<(i32, i32)> = ZeroInitialization::zero_init());( { temporary!(__tmp_19 = (( * this ) . c ).begin() ); temporary!(__tmp_20 = (( * this ) . c ).end() ); let _comp: FnPtr<fn(ParameterObject<(i32, i32) >,ParameterObject<(i32, i32) >,) -> bool >  = ( * this ) . comp .copy_from() ; push_heap_10 ( ParameterObject::bind(& mut __tmp_19) , ParameterObject::bind(& mut __tmp_20) , _comp , ) } ) } ;
} pub unsafe fn pop ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std_priority_queue_std_pair_int__int___std_vector_std_pair_int__int___std_allocator_std_pair_int__int______lambda_at_stack_queue_cpp_49_14__ ); { temporary!(__tmp_21: RandomAccessIterator<(i32, i32)> = ZeroInitialization::zero_init());temporary!(__tmp_22: RandomAccessIterator<(i32, i32)> = ZeroInitialization::zero_init());( { temporary!(__tmp_21 = (( * this ) . c ).begin() ); temporary!(__tmp_22 = (( * this ) . c ).end() ); let _comp: FnPtr<fn(ParameterObject<(i32, i32) >,ParameterObject<(i32, i32) >,) -> bool >  = ( * this ) . comp .copy_from() ; pop_heap_11 ( ParameterObject::bind(& mut __tmp_21) , ParameterObject::bind(& mut __tmp_22) , _comp , ) } ) } ;
CxxVector::pop_back((& mut ( * this ) . c ).bind_lvalue()) ;
} pub unsafe fn constructor_8(this: *mut Self, _a0: RvalueRef<std_priority_queue_std_pair_int__int___std_vector_std_pair_int__int___std_allocator_std_pair_int__int______lambda_at_stack_queue_cpp_49_14__ >, ) { let _a0 = (_a0.as_ptr() as *mut std_priority_queue_std_pair_int__int___std_vector_std_pair_int__int___std_allocator_std_pair_int__int______lambda_at_stack_queue_cpp_49_14__ ); Constructor::construct((&raw mut (*this).c), ((& mut ( * _a0 ) . c ).bind_rvalue(),)) ;
(&raw mut (*this).comp).write(( * _a0 ) . comp .move_from() ); } pub unsafe fn emplace_11_int_int ( this: LvalueRef<Self> , args_0: RvalueRef<i32 >, args_1: RvalueRef<i32 >, ) { let this = (this.as_ptr() as *mut std_priority_queue_std_pair_int__int___std_vector_std_pair_int__int___std_allocator_std_pair_int__int______lambda_at_stack_queue_cpp_49_14__ ); let args_0 = (args_0.as_ptr() as *mut i32 ); let args_1 = (args_1.as_ptr() as *mut i32 ); &mut *CxxVector::emplace_back((& mut ( * this ) . c ).bind_lvalue(), (<RvalueRef<i32 >>::bind(args_0 ),<RvalueRef<i32 >>::bind(args_1 ),)) ;
{ temporary!(__tmp_23: RandomAccessIterator<(i32, i32)> = ZeroInitialization::zero_init());temporary!(__tmp_24: RandomAccessIterator<(i32, i32)> = ZeroInitialization::zero_init());( { temporary!(__tmp_23 = (( * this ) . c ).begin() ); temporary!(__tmp_24 = (( * this ) . c ).end() ); let _comp: FnPtr<fn(ParameterObject<(i32, i32) >,ParameterObject<(i32, i32) >,) -> bool >  = ( * this ) . comp .copy_from() ; push_heap_10 ( ParameterObject::bind(& mut __tmp_23) , ParameterObject::bind(& mut __tmp_24) , _comp , ) } ) } ;
} }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_stack_std_basic_string_char___std_deque_std_basic_string_char___std_allocator_std_basic_string_char____
{
    c: std_deque_std_basic_string_char___std_allocator_std_basic_string_char___,
}
impl std_stack_std_basic_string_char___std_deque_std_basic_string_char___std_allocator_std_basic_string_char____ { pub unsafe fn constructor_1(this: *mut Self, ) { this.write(<Self as Default>::default()); } pub unsafe fn size ( this: LvalueRef<Const<Self>> , ) -> usize { let this = (this.as_ptr() as *const std_stack_std_basic_string_char___std_deque_std_basic_string_char___std_allocator_std_basic_string_char____ ); return std_deque_std_basic_string_char___std_allocator_std_basic_string_char___ :: size ( LvalueRef::bind(&raw const ( * this ) . c ) , ) ;
} pub unsafe fn top_6 ( this: LvalueRef<Self> , ) -> LvalueRef<Vec<libc::c_char> > { let this = (this.as_ptr() as *mut std_stack_std_basic_string_char___std_deque_std_basic_string_char___std_allocator_std_basic_string_char____ ); return LvalueRef ::bind ( ((std_deque_std_basic_string_char___std_allocator_std_basic_string_char___ :: back_40 ( LvalueRef::bind(&raw mut ( * this ) . c ) , ) ).as_ptr() as *mut Vec<libc::c_char> ) ) ;
} pub unsafe fn push_9 ( this: LvalueRef<Self> , value: RvalueRef<Vec<libc::c_char> >, ) { let this = (this.as_ptr() as *mut std_stack_std_basic_string_char___std_deque_std_basic_string_char___std_allocator_std_basic_string_char____ ); let value = (value.as_ptr() as *mut Vec<libc::c_char> ); std_deque_std_basic_string_char___std_allocator_std_basic_string_char___ :: push_back_43 ( LvalueRef::bind(&raw mut ( * this ) . c ) , RvalueRef ::bind ( value ) , ) ;
} pub unsafe fn pop ( this: LvalueRef<Self> , ) { let this = (this.as_ptr() as *mut std_stack_std_basic_string_char___std_deque_std_basic_string_char___std_allocator_std_basic_string_char____ ); std_deque_std_basic_string_char___std_allocator_std_basic_string_char___ :: pop_back ( LvalueRef::bind(&raw mut ( * this ) . c ) , ) ;
} pub unsafe fn constructor_5(this: *mut Self, _a0: LvalueRef<Const<std_stack_std_basic_string_char___std_deque_std_basic_string_char___std_allocator_std_basic_string_char____ >>, ) { let _a0 = (_a0.as_ptr() as *const std_stack_std_basic_string_char___std_deque_std_basic_string_char___std_allocator_std_basic_string_char____ ); std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::constructor_6(&raw mut (*this).c, LvalueRef::bind(& ( * _a0 ) . c )) ;
} pub unsafe fn constructor_6(this: *mut Self, _a0: RvalueRef<std_stack_std_basic_string_char___std_deque_std_basic_string_char___std_allocator_std_basic_string_char____ >, ) { let _a0 = (_a0.as_ptr() as *mut std_stack_std_basic_string_char___std_deque_std_basic_string_char___std_allocator_std_basic_string_char____ ); std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::constructor_7(&raw mut (*this).c, RvalueRef::bind(& mut ( * _a0 ) . c )) ;
} pub unsafe fn emplace_10_const_char__ref_arr2arr ( this: LvalueRef<Self> , args : *const [ libc::c_char ; 2] , ) -> LvalueRef<Vec<libc::c_char> > { let this = (this.as_ptr() as *mut std_stack_std_basic_string_char___std_deque_std_basic_string_char___std_allocator_std_basic_string_char____ ); return LvalueRef ::bind ( ((std_deque_std_basic_string_char___std_allocator_std_basic_string_char___ :: emplace_back_44_const_char__ref_arr2arr ( LvalueRef::bind(&raw mut ( * this ) . c ) , args , ) ).as_ptr() as *mut Vec<libc::c_char> ) ) ;
} }
impl Default for std_stack_std_basic_string_char___std_deque_std_basic_string_char___std_allocator_std_basic_string_char____ { fn default() -> Self { unsafe { std_stack_std_basic_string_char___std_deque_std_basic_string_char___std_allocator_std_basic_string_char____ { c : <std_deque_std_basic_string_char___std_allocator_std_basic_string_char___ >::default() , } } } }
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_stack_int__std_list_int__std_allocator_int___ {
    c: std_list_int__std_allocator_int__,
}
impl std_stack_int__std_list_int__std_allocator_int___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        std_list_int__std_allocator_int__::constructor_1(&raw mut (*this).c);
    }
    pub unsafe fn top_6(this: LvalueRef<Self>) -> LvalueRef<i32> {
        let this = (this.as_ptr() as *mut std_stack_int__std_list_int__std_allocator_int___);
        return LvalueRef::bind(
            ((std_list_int__std_allocator_int__::back_35(LvalueRef::bind(&raw mut (*this).c)))
                .as_ptr() as *mut i32),
        );
    }
    pub unsafe fn push_9(this: LvalueRef<Self>, value: RvalueRef<i32>) {
        let this = (this.as_ptr() as *mut std_stack_int__std_list_int__std_allocator_int___);
        let value = (value.as_ptr() as *mut i32);
        std_list_int__std_allocator_int__::push_back_42(
            LvalueRef::bind(&raw mut (*this).c),
            RvalueRef::bind(value),
        );
    }
    pub unsafe fn constructor_5(
        this: *mut Self,
        _a0: LvalueRef<Const<std_stack_int__std_list_int__std_allocator_int___>>,
    ) {
        let _a0 = (_a0.as_ptr() as *const std_stack_int__std_list_int__std_allocator_int___);
        std_list_int__std_allocator_int__::constructor_6(
            &raw mut (*this).c,
            LvalueRef::bind(&(*_a0).c),
        );
    }
    pub unsafe fn constructor_6(
        this: *mut Self,
        _a0: RvalueRef<std_stack_int__std_list_int__std_allocator_int___>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std_stack_int__std_list_int__std_allocator_int___);
        std_list_int__std_allocator_int__::constructor_7(
            &raw mut (*this).c,
            RvalueRef::bind(&mut (*_a0).c),
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct std_stack_int__std_vector_int__std_allocator_int___ {
    c: CxxVector<i32>,
}
impl std_stack_int__std_vector_int__std_allocator_int___ {
    pub unsafe fn constructor_1(this: *mut Self) {
        Constructor::construct((&raw mut (*this).c), ());
    }
    pub unsafe fn top_6(this: LvalueRef<Self>) -> LvalueRef<i32> {
        let this = (this.as_ptr() as *mut std_stack_int__std_vector_int__std_allocator_int___);
        return LvalueRef::bind(&mut *((*this).c).back());
    }
    pub unsafe fn push_9(this: LvalueRef<Self>, value: RvalueRef<i32>) {
        let this = (this.as_ptr() as *mut std_stack_int__std_vector_int__std_allocator_int___);
        let value = (value.as_ptr() as *mut i32);
        CxxVector::push_back((&mut (*this).c).bind_lvalue(), (*value));
    }
    pub unsafe fn constructor_6(
        this: *mut Self,
        _a0: RvalueRef<std_stack_int__std_vector_int__std_allocator_int___>,
    ) {
        let _a0 = (_a0.as_ptr() as *mut std_stack_int__std_vector_int__std_allocator_int___);
        Constructor::construct((&raw mut (*this).c), ((&mut (*_a0).c).bind_rvalue(),));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct N {
    pub d: i32,
    pub n: Vec<libc::c_char>,
}
impl N {
    pub unsafe fn operator_lt(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<N>>) -> bool {
        let this = (this.as_ptr() as *const N);
        let o = (o.as_ptr() as *const N);
        return (((*this).d) < ((*o).d));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<N>) {
        let _a0 = (_a0.as_ptr() as *mut N);
        (&raw mut (*this).d).write((*_a0).d);
        (&raw mut (*this).n).write(std::mem::replace((&mut (*_a0).n), vec![0]));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).d).write(0_i32);
        (&raw mut (*this).n).write(vec![0]);
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut q: std_queue_int__std_deque_int__std_allocator_int___ =
        <std_queue_int__std_deque_int__std_allocator_int___>::default();
    let _dtor_q = DestroyGuard::new(&raw mut q);
    {
        temporary!(__tmp_25: i32 = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_25 = 1);
            std_queue_int__std_deque_int__std_allocator_int___::push_11(
                LvalueRef::bind(&raw mut q),
                RvalueRef::bind(&mut __tmp_25),
            )
        })
    };
    {
        temporary!(__tmp_26: i32 = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_26 = 2);
            std_queue_int__std_deque_int__std_allocator_int___::push_11(
                LvalueRef::bind(&raw mut q),
                RvalueRef::bind(&mut __tmp_26),
            )
        })
    };
    {
        temporary!(__tmp_27: i32 = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_27 = 3);
            std_queue_int__std_deque_int__std_allocator_int___::emplace_12_int(
                LvalueRef::bind(&raw mut q),
                RvalueRef::bind(&mut __tmp_27),
            )
        })
    };
    'loop_: while !(std_queue_int__std_deque_int__std_allocator_int___::empty(LvalueRef::bind(
        &raw const q,
    ))) {
        libc::printf(
            c"%d ".as_ptr() as *const libc::c_char,
            (*((std_queue_int__std_deque_int__std_allocator_int___::front_6(LvalueRef::bind(
                &raw mut q,
            )))
            .as_ptr() as *mut i32)),
        );
        std_queue_int__std_deque_int__std_allocator_int___::pop(LvalueRef::bind(&raw mut q));
    }
    let mut s : std_stack_std_basic_string_char___std_deque_std_basic_string_char___std_allocator_std_basic_string_char____ = <std_stack_std_basic_string_char___std_deque_std_basic_string_char___std_allocator_std_basic_string_char____ >::default() ;
    let _dtor_s = DestroyGuard::new(&raw mut s);
    {
        temporary!(__tmp_28: Vec<libc::c_char> = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_28 = std::slice::from_raw_parts(
                    (c"a".as_ptr()),
                    (0..).take_while(|&i| *(c"a".as_ptr()).add(i) != 0).count() + 1
                )
                .to_vec()
            );
            std_stack_std_basic_string_char___std_deque_std_basic_string_char___std_allocator_std_basic_string_char____ :: push_9 ( LvalueRef::bind(&raw mut s ) , RvalueRef ::bind ( & mut __tmp_28 ) , )
        })
    };
    std_stack_std_basic_string_char___std_deque_std_basic_string_char___std_allocator_std_basic_string_char____ :: emplace_10_const_char__ref_arr2arr ( LvalueRef::bind(&raw mut s ) , & std::mem::transmute(*b"b\0") , ) ;
    match ((((std_stack_std_basic_string_char___std_deque_std_basic_string_char___std_allocator_std_basic_string_char____ :: top_6 ( LvalueRef::bind(&raw mut s ) , ) ).as_ptr() as *mut Vec<libc::c_char> )  as *mut Vec<libc::c_char> ),) { (__tmp_29,) => { {let __s = ::std::slice::from_raw_parts((c"x" .as_ptr() ), libc::strlen((c"x" .as_ptr() ))).to_vec(); (( * __tmp_29 ) ).append_chars(&__s);} } } ;
    'loop_: while ( std_stack_std_basic_string_char___std_deque_std_basic_string_char___std_allocator_std_basic_string_char____ :: size ( LvalueRef::bind(&raw const s ) , ) != 0 ) { libc:: printf ( c"%s " .as_ptr() as *const libc::c_char , ( (( * ((std_stack_std_basic_string_char___std_deque_std_basic_string_char___std_allocator_std_basic_string_char____ :: top_6 ( LvalueRef::bind(&raw mut s ) , ) ).as_ptr() as *mut Vec<libc::c_char> ) ) ).as_ptr() ) , ) ;
std_stack_std_basic_string_char___std_deque_std_basic_string_char___std_allocator_std_basic_string_char____ :: pop ( LvalueRef::bind(&raw mut s ) , ) ;
}
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    object!(
        p,
        std_priority_queue_int__std_vector_int__std_allocator_int____std_less_int__::constructor_1(
        )
    );
    {
        temporary!(__tmp_31: [ i32 ; 4] = ZeroInitialization::zero_init());
        temporary!(__tmp_30: CxxInitializerList<i32> = ZeroInitialization::zero_init());
        let __range1: *mut CxxInitializerList<i32> = temporary!(
            __tmp_30 =
                CxxInitializerList::new((temporary!(__tmp_31 = [3, 9, 1, 7,]) as *const i32), 4)
        );
        let mut __begin1: *const i32 = (*__range1).begin();
        let mut __end1: *const i32 = (*__range1).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut x: i32 = (*__begin1);
            std_priority_queue_int__std_vector_int__std_allocator_int____std_less_int__::push_9(
                LvalueRef::bind(&raw mut p),
                LvalueRef::bind(&x),
            );
        }
    }
    'loop_: while
        !(std_priority_queue_int__std_vector_int__std_allocator_int____std_less_int__::empty(
            LvalueRef::bind(&raw const p),
        ))
    {
        libc::printf(
            c"%d ".as_ptr() as *const libc::c_char,
            (*((std_priority_queue_int__std_vector_int__std_allocator_int____std_less_int__::top(
                LvalueRef::bind(&raw const p),
            ))
            .as_ptr() as *const i32)),
        );
        std_priority_queue_int__std_vector_int__std_allocator_int____std_less_int__::pop(
            LvalueRef::bind(&raw mut p),
        );
    }
    object!(g, std_priority_queue_int__std_vector_int__std_allocator_int____std_greater_int__::constructor_1());
    {
        temporary!(__tmp_33: [ i32 ; 4] = ZeroInitialization::zero_init());
        temporary!(__tmp_32: CxxInitializerList<i32> = ZeroInitialization::zero_init());
        let __range1: *mut CxxInitializerList<i32> = temporary!(
            __tmp_32 =
                CxxInitializerList::new((temporary!(__tmp_33 = [3, 9, 1, 7,]) as *const i32), 4)
        );
        let mut __begin1: *const i32 = (*__range1).begin();
        let mut __end1: *const i32 = (*__range1).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut x: i32 = (*__begin1);
            std_priority_queue_int__std_vector_int__std_allocator_int____std_greater_int__::push_9(
                LvalueRef::bind(&raw mut g),
                LvalueRef::bind(&x),
            );
        }
    }
    'loop_: while
        !(std_priority_queue_int__std_vector_int__std_allocator_int____std_greater_int__::empty(
            LvalueRef::bind(&raw const g),
        ))
    {
        libc::printf(
            c"%d ".as_ptr() as *const libc::c_char,
            (*((std_priority_queue_int__std_vector_int__std_allocator_int____std_greater_int__::top(
                LvalueRef::bind(&raw const g),
            ))
            .as_ptr() as *const i32)),
        );
        std_priority_queue_int__std_vector_int__std_allocator_int____std_greater_int__::pop(
            LvalueRef::bind(&raw mut g),
        );
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    object!(
        pn,
        std_priority_queue_N__std_vector_N__std_allocator_N____std_less_N__::constructor_1()
    );
    {
        temporary!(__tmp_34: N = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_34 = N {
                    d: 2,
                    n: std::slice::from_raw_parts(
                        (c"two".as_ptr()),
                        (0..)
                            .take_while(|&i| *(c"two".as_ptr()).add(i) != 0)
                            .count()
                            + 1
                    )
                    .to_vec(),
                }
            );
            std_priority_queue_N__std_vector_N__std_allocator_N____std_less_N__::push_10(
                LvalueRef::bind(&raw mut pn),
                RvalueRef::bind(&mut __tmp_34),
            )
        })
    };
    {
        temporary!(__tmp_35: N = ZeroInitialization::zero_init());
        ({
            temporary!(
                __tmp_35 = N {
                    d: 5,
                    n: std::slice::from_raw_parts(
                        (c"five".as_ptr()),
                        (0..)
                            .take_while(|&i| *(c"five".as_ptr()).add(i) != 0)
                            .count()
                            + 1
                    )
                    .to_vec(),
                }
            );
            std_priority_queue_N__std_vector_N__std_allocator_N____std_less_N__::push_10(
                LvalueRef::bind(&raw mut pn),
                RvalueRef::bind(&mut __tmp_35),
            )
        })
    };
    libc::printf(
        c"%s\n".as_ptr() as *const libc::c_char,
        (((*((std_priority_queue_N__std_vector_N__std_allocator_N____std_less_N__::top(
            LvalueRef::bind(&raw const pn),
        ))
        .as_ptr() as *const N))
            .n)
            .as_ptr()),
    );
    let mut cmp: FnPtr<fn(ParameterObject<(i32, i32)>, ParameterObject<(i32, i32)>) -> bool> =
        FnPtr::<fn(ParameterObject<(i32, i32)>, ParameterObject<(i32, i32)>) -> bool>::new(
            |a: ParameterObject<(i32, i32)>, b: ParameterObject<(i32, i32)>| -> bool {
                unsafe {
                    let a = (a.as_ptr() as *mut (i32, i32));
                    let b = (b.as_ptr() as *mut (i32, i32));
                    return (((*a).1) > ((*b).1));
                }
            },
        );
    object!(pc, std_priority_queue_std_pair_int__int___std_vector_std_pair_int__int___std_allocator_std_pair_int__int______lambda_at_stack_queue_cpp_49_14__::constructor_2(LvalueRef::bind(& cmp )));
    {
        temporary!(__tmp_36: (i32, i32) = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_36 = ((1), (9)));
            std_priority_queue_std_pair_int__int___std_vector_std_pair_int__int___std_allocator_std_pair_int__int______lambda_at_stack_queue_cpp_49_14__ :: push_10 ( LvalueRef::bind(&raw mut pc ) , RvalueRef ::bind ( & mut __tmp_36 ) , )
        })
    };
    {
        temporary!(__tmp_37: (i32, i32) = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_37 = ((2), (3)));
            std_priority_queue_std_pair_int__int___std_vector_std_pair_int__int___std_allocator_std_pair_int__int______lambda_at_stack_queue_cpp_49_14__ :: push_10 ( LvalueRef::bind(&raw mut pc ) , RvalueRef ::bind ( & mut __tmp_37 ) , )
        })
    };
    {
        temporary!(__tmp_38: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_39: i32 = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_38 = 3);
            temporary!(__tmp_39 = 5);
            std_priority_queue_std_pair_int__int___std_vector_std_pair_int__int___std_allocator_std_pair_int__int______lambda_at_stack_queue_cpp_49_14__ :: emplace_11_int_int ( LvalueRef::bind(&raw mut pc ) , RvalueRef ::bind ( & mut __tmp_38 ) , RvalueRef ::bind ( & mut __tmp_39 ) , )
        })
    };
    'loop_: while ! ( std_priority_queue_std_pair_int__int___std_vector_std_pair_int__int___std_allocator_std_pair_int__int______lambda_at_stack_queue_cpp_49_14__ :: empty ( LvalueRef::bind(&raw const pc ) , ) ) { object!(__decomp_12, ((i32, i32) ), |__decomp_12| Constructor::construct((__decomp_12), ((((std_priority_queue_std_pair_int__int___std_vector_std_pair_int__int___std_allocator_std_pair_int__int______lambda_at_stack_queue_cpp_49_14__ :: top ( LvalueRef::bind(&raw const pc ) , ) ).as_ptr() as *const (i32, i32) ) ).bind_lvalue_const(),)) ); ;
let a : *mut i32 = &mut *(__decomp_12 ).get_mut::<0>() ;
;
let b : *mut i32 = &mut *(__decomp_12 ).get_mut::<1>() ;
;
;
std_priority_queue_std_pair_int__int___std_vector_std_pair_int__int___std_allocator_std_pair_int__int______lambda_at_stack_queue_cpp_49_14__ :: pop ( LvalueRef::bind(&raw mut pc ) , ) ;
libc:: printf ( c"%d-%d " .as_ptr() as *const libc::c_char , ( ( * a ) ) , ( ( * b ) ) , ) ;
}
    object!(
        sl,
        std_stack_int__std_list_int__std_allocator_int___::constructor_1()
    );
    {
        temporary!(__tmp_40: i32 = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_40 = 4);
            std_stack_int__std_list_int__std_allocator_int___::push_9(
                LvalueRef::bind(&raw mut sl),
                RvalueRef::bind(&mut __tmp_40),
            )
        })
    };
    object!(
        sv,
        std_stack_int__std_vector_int__std_allocator_int___::constructor_1()
    );
    {
        temporary!(__tmp_41: i32 = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_41 = 6);
            std_stack_int__std_vector_int__std_allocator_int___::push_9(
                LvalueRef::bind(&raw mut sv),
                RvalueRef::bind(&mut __tmp_41),
            )
        })
    };
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        (*((std_stack_int__std_list_int__std_allocator_int___::top_6(LvalueRef::bind(&raw mut sl)))
            .as_ptr() as *mut i32)),
        (*((std_stack_int__std_vector_int__std_allocator_int___::top_6(LvalueRef::bind(
            &raw mut sv,
        )))
        .as_ptr() as *mut i32)),
    );
    return 0;
}
pub unsafe fn push_heap_5(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut comp: std_less_int_,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    let mut child: isize = (({
        let mut __r: isize = 0;
        Subtraction::subtraction(
            &raw mut __r,
            (last).bind_lvalue_const(),
            (first).bind_lvalue_const(),
        );
        __r
    }) - (1_isize));
    'loop_: while ((child) > (0_isize)) {
        let mut parent: isize = (((child) - (1_isize)) / (2_isize));
        if !({
            let _a: *const i32 = &(*Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(parent)).bind_lvalue_const(),
            )
            .as_ptr());
            let _b: *const i32 = &(*Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(child)).bind_lvalue_const(),
            )
            .as_ptr());
            std_less_int_::operator_call(
                LvalueRef::bind(&raw const comp),
                LvalueRef::bind(_a),
                LvalueRef::bind(_b),
            )
        }) {
            return;
        }
        swap(
            (Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(parent)).bind_lvalue_const(),
            )
            .as_ptr())
            .bind_lvalue(),
            (Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(child)).bind_lvalue_const(),
            )
            .as_ptr())
            .bind_lvalue(),
        );
        child = parent;
    }
}
pub unsafe fn push_heap_7(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut comp: std_greater_int_,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    let mut child: isize = (({
        let mut __r: isize = 0;
        Subtraction::subtraction(
            &raw mut __r,
            (last).bind_lvalue_const(),
            (first).bind_lvalue_const(),
        );
        __r
    }) - (1_isize));
    'loop_: while ((child) > (0_isize)) {
        let mut parent: isize = (((child) - (1_isize)) / (2_isize));
        if !({
            let _a: *const i32 = &(*Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(parent)).bind_lvalue_const(),
            )
            .as_ptr());
            let _b: *const i32 = &(*Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(child)).bind_lvalue_const(),
            )
            .as_ptr());
            std_greater_int_::operator_call(
                LvalueRef::bind(&raw const comp),
                LvalueRef::bind(_a),
                LvalueRef::bind(_b),
            )
        }) {
            return;
        }
        swap(
            (Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(parent)).bind_lvalue_const(),
            )
            .as_ptr())
            .bind_lvalue(),
            (Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(child)).bind_lvalue_const(),
            )
            .as_ptr())
            .bind_lvalue(),
        );
        child = parent;
    }
}
pub unsafe fn push_heap_9(
    first: ParameterObject<RandomAccessIterator<N>>,
    last: ParameterObject<RandomAccessIterator<N>>,
    mut comp: std_less_N_,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<N>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<N>);
    let mut child: isize = (({
        let mut __r: isize = 0;
        Subtraction::subtraction(
            &raw mut __r,
            (last).bind_lvalue_const(),
            (first).bind_lvalue_const(),
        );
        __r
    }) - (1_isize));
    'loop_: while ((child) > (0_isize)) {
        let mut parent: isize = (((child) - (1_isize)) / (2_isize));
        if !({
            let _a: *const N = &(*Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(parent)).bind_lvalue_const(),
            )
            .as_ptr());
            let _b: *const N = &(*Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(child)).bind_lvalue_const(),
            )
            .as_ptr());
            std_less_N_::operator_call(
                LvalueRef::bind(&raw const comp),
                LvalueRef::bind(_a),
                LvalueRef::bind(_b),
            )
        }) {
            return;
        }
        swap(
            (Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(parent)).bind_lvalue_const(),
            )
            .as_ptr())
            .bind_lvalue(),
            (Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(child)).bind_lvalue_const(),
            )
            .as_ptr())
            .bind_lvalue(),
        );
        child = parent;
    }
}
pub unsafe fn push_heap_10(
    first: ParameterObject<RandomAccessIterator<(i32, i32)>>,
    last: ParameterObject<RandomAccessIterator<(i32, i32)>>,
    mut comp: FnPtr<fn(ParameterObject<(i32, i32)>, ParameterObject<(i32, i32)>) -> bool>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<(i32, i32)>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<(i32, i32)>);
    let mut child: isize = (({
        let mut __r: isize = 0;
        Subtraction::subtraction(
            &raw mut __r,
            (last).bind_lvalue_const(),
            (first).bind_lvalue_const(),
        );
        __r
    }) - (1_isize));
    'loop_: while ((child) > (0_isize)) {
        let mut parent: isize = (((child) - (1_isize)) / (2_isize));
        if {
            temporary!(__tmp_42: (i32, i32) = ZeroInitialization::zero_init());
            temporary!(__tmp_43: (i32, i32) = ZeroInitialization::zero_init());
            !({
                temporary!(
                    __tmp_42,
                    Constructor::construct(
                        (&raw mut __tmp_42),
                        ((Subscripting::subscripting(
                            (first).bind_lvalue_const(),
                            (&(parent)).bind_lvalue_const()
                        )
                        .as_ptr())
                        .bind_lvalue_const(),)
                    )
                );
                temporary!(
                    __tmp_43,
                    Constructor::construct(
                        (&raw mut __tmp_43),
                        ((Subscripting::subscripting(
                            (first).bind_lvalue_const(),
                            (&(child)).bind_lvalue_const()
                        )
                        .as_ptr())
                        .bind_lvalue_const(),)
                    )
                );
                comp.call(
                    ParameterObject::bind(&mut __tmp_42),
                    ParameterObject::bind(&mut __tmp_43),
                )
            })
        } {
            return;
        }
        swap(
            (Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(parent)).bind_lvalue_const(),
            )
            .as_ptr())
            .bind_lvalue(),
            (Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(child)).bind_lvalue_const(),
            )
            .as_ptr())
            .bind_lvalue(),
        );
        child = parent;
    }
}
pub unsafe fn sift_down_13(
    first: ParameterObject<RandomAccessIterator<i32>>,
    mut parent: i64,
    mut n: i64,
    mut comp: std_less_int_,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    'loop_: while true {
        let mut child: i64 = (((2_i64) * (parent)) + (1_i64));
        if ((child) >= (n)) {
            return;
        }
        if (((child) + (1_i64)) < (n))
            && ({
                let _a: *const i32 = &(*Subscripting::subscripting(
                    (first).bind_lvalue_const(),
                    (&(child as isize)).bind_lvalue_const(),
                )
                .as_ptr());
                let _b: *const i32 = &(*Subscripting::subscripting(
                    (first).bind_lvalue_const(),
                    (&(((child) + (1_i64)) as isize)).bind_lvalue_const(),
                )
                .as_ptr());
                std_less_int_::operator_call(
                    LvalueRef::bind(&raw const comp),
                    LvalueRef::bind(_a),
                    LvalueRef::bind(_b),
                )
            })
        {
            child.prefix_inc();
        }
        if !({
            let _a: *const i32 = &(*Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(parent as isize)).bind_lvalue_const(),
            )
            .as_ptr());
            let _b: *const i32 = &(*Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(child as isize)).bind_lvalue_const(),
            )
            .as_ptr());
            std_less_int_::operator_call(
                LvalueRef::bind(&raw const comp),
                LvalueRef::bind(_a),
                LvalueRef::bind(_b),
            )
        }) {
            return;
        }
        swap(
            (Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(parent as isize)).bind_lvalue_const(),
            )
            .as_ptr())
            .bind_lvalue(),
            (Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(child as isize)).bind_lvalue_const(),
            )
            .as_ptr())
            .bind_lvalue(),
        );
        parent = child;
    }
}
pub unsafe fn sift_down_14(
    first: ParameterObject<RandomAccessIterator<i32>>,
    mut parent: i64,
    mut n: i64,
    mut comp: std_greater_int_,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    'loop_: while true {
        let mut child: i64 = (((2_i64) * (parent)) + (1_i64));
        if ((child) >= (n)) {
            return;
        }
        if (((child) + (1_i64)) < (n))
            && ({
                let _a: *const i32 = &(*Subscripting::subscripting(
                    (first).bind_lvalue_const(),
                    (&(child as isize)).bind_lvalue_const(),
                )
                .as_ptr());
                let _b: *const i32 = &(*Subscripting::subscripting(
                    (first).bind_lvalue_const(),
                    (&(((child) + (1_i64)) as isize)).bind_lvalue_const(),
                )
                .as_ptr());
                std_greater_int_::operator_call(
                    LvalueRef::bind(&raw const comp),
                    LvalueRef::bind(_a),
                    LvalueRef::bind(_b),
                )
            })
        {
            child.prefix_inc();
        }
        if !({
            let _a: *const i32 = &(*Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(parent as isize)).bind_lvalue_const(),
            )
            .as_ptr());
            let _b: *const i32 = &(*Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(child as isize)).bind_lvalue_const(),
            )
            .as_ptr());
            std_greater_int_::operator_call(
                LvalueRef::bind(&raw const comp),
                LvalueRef::bind(_a),
                LvalueRef::bind(_b),
            )
        }) {
            return;
        }
        swap(
            (Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(parent as isize)).bind_lvalue_const(),
            )
            .as_ptr())
            .bind_lvalue(),
            (Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(child as isize)).bind_lvalue_const(),
            )
            .as_ptr())
            .bind_lvalue(),
        );
        parent = child;
    }
}
pub unsafe fn sift_down_15(
    first: ParameterObject<RandomAccessIterator<(i32, i32)>>,
    mut parent: i64,
    mut n: i64,
    mut comp: FnPtr<fn(ParameterObject<(i32, i32)>, ParameterObject<(i32, i32)>) -> bool>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<(i32, i32)>);
    'loop_: while true {
        let mut child: i64 = (((2_i64) * (parent)) + (1_i64));
        if ((child) >= (n)) {
            return;
        }
        if {
            temporary!(__tmp_44: (i32, i32) = ZeroInitialization::zero_init());
            temporary!(__tmp_45: (i32, i32) = ZeroInitialization::zero_init());
            (((child) + (1_i64)) < (n))
                && ({
                    temporary!(
                        __tmp_44,
                        Constructor::construct(
                            (&raw mut __tmp_44),
                            ((Subscripting::subscripting(
                                (first).bind_lvalue_const(),
                                (&(child as isize)).bind_lvalue_const()
                            )
                            .as_ptr())
                            .bind_lvalue_const(),)
                        )
                    );
                    temporary!(
                        __tmp_45,
                        Constructor::construct(
                            (&raw mut __tmp_45),
                            ((Subscripting::subscripting(
                                (first).bind_lvalue_const(),
                                (&(((child) + (1_i64)) as isize)).bind_lvalue_const()
                            )
                            .as_ptr())
                            .bind_lvalue_const(),)
                        )
                    );
                    comp.call(
                        ParameterObject::bind(&mut __tmp_44),
                        ParameterObject::bind(&mut __tmp_45),
                    )
                })
        } {
            child.prefix_inc();
        }
        if {
            temporary!(__tmp_46: (i32, i32) = ZeroInitialization::zero_init());
            temporary!(__tmp_47: (i32, i32) = ZeroInitialization::zero_init());
            !({
                temporary!(
                    __tmp_46,
                    Constructor::construct(
                        (&raw mut __tmp_46),
                        ((Subscripting::subscripting(
                            (first).bind_lvalue_const(),
                            (&(parent as isize)).bind_lvalue_const()
                        )
                        .as_ptr())
                        .bind_lvalue_const(),)
                    )
                );
                temporary!(
                    __tmp_47,
                    Constructor::construct(
                        (&raw mut __tmp_47),
                        ((Subscripting::subscripting(
                            (first).bind_lvalue_const(),
                            (&(child as isize)).bind_lvalue_const()
                        )
                        .as_ptr())
                        .bind_lvalue_const(),)
                    )
                );
                comp.call(
                    ParameterObject::bind(&mut __tmp_46),
                    ParameterObject::bind(&mut __tmp_47),
                )
            })
        } {
            return;
        }
        swap(
            (Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(parent as isize)).bind_lvalue_const(),
            )
            .as_ptr())
            .bind_lvalue(),
            (Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(child as isize)).bind_lvalue_const(),
            )
            .as_ptr())
            .bind_lvalue(),
        );
        parent = child;
    }
}
pub unsafe fn pop_heap_6(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut comp: std_less_int_,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    let mut n: isize = (({
        let mut __r: isize = 0;
        Subtraction::subtraction(
            &raw mut __r,
            (last).bind_lvalue_const(),
            (first).bind_lvalue_const(),
        );
        __r
    }) - (1_isize));
    if ((n) > (0_isize)) {
        swap(
            (Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(0_isize)).bind_lvalue_const(),
            )
            .as_ptr())
            .bind_lvalue(),
            (Subscripting::subscripting((first).bind_lvalue_const(), (&(n)).bind_lvalue_const())
                .as_ptr())
            .bind_lvalue(),
        );
        {
            temporary!(__tmp_48: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_48,
                    Constructor::construct((&raw mut __tmp_48), ((first).bind_lvalue_const(),))
                );
                let _parent: i64 = (((n) - (n)) as i64);
                let _n: i64 = (n as i64);
                sift_down_13(ParameterObject::bind(&mut __tmp_48), _parent, _n, comp)
            })
        };
    }
}
pub unsafe fn pop_heap_8(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut comp: std_greater_int_,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    let mut n: isize = (({
        let mut __r: isize = 0;
        Subtraction::subtraction(
            &raw mut __r,
            (last).bind_lvalue_const(),
            (first).bind_lvalue_const(),
        );
        __r
    }) - (1_isize));
    if ((n) > (0_isize)) {
        swap(
            (Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(0_isize)).bind_lvalue_const(),
            )
            .as_ptr())
            .bind_lvalue(),
            (Subscripting::subscripting((first).bind_lvalue_const(), (&(n)).bind_lvalue_const())
                .as_ptr())
            .bind_lvalue(),
        );
        {
            temporary!(__tmp_49: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_49,
                    Constructor::construct((&raw mut __tmp_49), ((first).bind_lvalue_const(),))
                );
                let _parent: i64 = (((n) - (n)) as i64);
                let _n: i64 = (n as i64);
                sift_down_14(ParameterObject::bind(&mut __tmp_49), _parent, _n, comp)
            })
        };
    }
}
pub unsafe fn pop_heap_11(
    first: ParameterObject<RandomAccessIterator<(i32, i32)>>,
    last: ParameterObject<RandomAccessIterator<(i32, i32)>>,
    mut comp: FnPtr<fn(ParameterObject<(i32, i32)>, ParameterObject<(i32, i32)>) -> bool>,
) {
    let first = (first.as_ptr() as *mut RandomAccessIterator<(i32, i32)>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<(i32, i32)>);
    let mut n: isize = (({
        let mut __r: isize = 0;
        Subtraction::subtraction(
            &raw mut __r,
            (last).bind_lvalue_const(),
            (first).bind_lvalue_const(),
        );
        __r
    }) - (1_isize));
    if ((n) > (0_isize)) {
        swap(
            (Subscripting::subscripting(
                (first).bind_lvalue_const(),
                (&(0_isize)).bind_lvalue_const(),
            )
            .as_ptr())
            .bind_lvalue(),
            (Subscripting::subscripting((first).bind_lvalue_const(), (&(n)).bind_lvalue_const())
                .as_ptr())
            .bind_lvalue(),
        );
        {
            temporary!(__tmp_50: RandomAccessIterator<(i32, i32)> = ZeroInitialization::zero_init());
            ({
                temporary!(
                    __tmp_50,
                    Constructor::construct((&raw mut __tmp_50), ((first).bind_lvalue_const(),))
                );
                let _parent: i64 = (((n) - (n)) as i64);
                let _n: i64 = (n as i64);
                sift_down_15(
                    ParameterObject::bind(&mut __tmp_50),
                    _parent,
                    _n,
                    comp.copy_from(),
                )
            })
        };
    }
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
        let a = (a.as_ptr() as *mut CxxAllocator<(i32, i32)>);
        let args_2 = (args_2.as_ptr() as *mut i32);
        let args_3 = (args_3.as_ptr() as *mut i32);
        &({
            let __p: *mut (i32, i32) = (p as *mut ::libc::c_void).cast();
            (__p).write(((*args_2), (*args_3)));
            __p
        });
    }
}
impl Swappable for std___cpp2rust_list_iterator_int__true_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std___cpp2rust_list_iterator_int__true_ {
    type IndirectionResult = LvalueRef<Const<i32>>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let a = (a.as_ptr() as *const Self);
        LvalueRef::bind(
            &(*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr() as *const i32)),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_list_iterator_int__true_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = (a.as_ptr() as *mut Self);
        LvalueRef::bind(
            &mut (*((Self::operator_inc_6(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_list_iterator_int__true_ {
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(RvalueRef<Self>,)> for N {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        N::constructor_3(__return, RvalueRef::bind(args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std___cpp2rust_list_iterator_int__true_ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for N {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args).clone());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_list_iterator_int__true_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
