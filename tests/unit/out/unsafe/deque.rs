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
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__ {
    base_: std___cpp2rust_deque_iterator_int__false_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut base: std___cpp2rust_deque_iterator_int__false_,
    ) {
        (&raw mut (*this).base_).write(base);
    }
    pub unsafe fn base(this: LvalueRef<Const<Self>>) -> std___cpp2rust_deque_iterator_int__false_ {
        let this =
            this.as_ptr() as *const std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__;
        return (*this).base_;
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this =
            this.as_ptr() as *const std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__;
        let mut position: std___cpp2rust_deque_iterator_int__false_ = (*this).base_;
        std___cpp2rust_deque_iterator_int__false_::operator_dec_9(LvalueRef::bind(
            &raw mut position,
        ));
        return LvalueRef::bind(
            &mut (*((std___cpp2rust_deque_iterator_int__false_::operator_deref(LvalueRef::bind(
                &raw const position,
            )))
            .as_ptr() as *mut i32)),
        );
    }
    pub unsafe fn operator_inc_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__> {
        let this =
            this.as_ptr() as *mut std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__;
        std___cpp2rust_deque_iterator_int__false_::operator_dec_9(LvalueRef::bind(
            &raw mut (*this).base_,
        ));
        return LvalueRef::bind(&mut (*this));
    }
}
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
pub unsafe fn operator_ne_0(
    a: LvalueRef<Const<std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__>>,
    b: LvalueRef<Const<std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__>>,
) -> bool {
    let a = a.as_ptr() as *const std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__;
    let b = b.as_ptr() as *const std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__;
    return {
        temporary!(__tmp_0: std___cpp2rust_deque_iterator_int__false_ = ZeroInitialization::zero_init());
        temporary!(__tmp_1: std___cpp2rust_deque_iterator_int__false_ = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_0 = std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__::base(
                    LvalueRef::bind(&raw const (*a)),
                )
            );
            temporary!(
                __tmp_1 = std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__::base(
                    LvalueRef::bind(&raw const (*b)),
                )
            );
            operator_ne_1(LvalueRef::bind(&mut __tmp_0), LvalueRef::bind(&mut __tmp_1))
        }
    };
}
pub unsafe fn __invoke_2(f: RvalueRef<FnPtr<fn(i32) -> i32>>, args: RvalueRef<i32>) -> i32 {
    let f = f.as_ptr() as *mut FnPtr<fn(i32) -> i32>;
    let args = args.as_ptr() as *mut i32;
    {
        return (*f).call(*args);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_3(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: LvalueRef<Const<i32>>,
) -> *mut i32 {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
    let args = args.as_ptr() as *const i32;
    {
        return Box::leak(Box::new(*args)) as *mut i32;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_4(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: RvalueRef<i32>,
) -> *mut i32 {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
    let args = args.as_ptr() as *mut i32;
    {
        return Box::leak(Box::new(*args)) as *mut i32;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_5(
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    args: LvalueRef<Const<Vec<libc::c_char>>>,
) -> *mut Vec<libc::c_char> {
    let allocator = allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    let args = args.as_ptr() as *const Vec<libc::c_char>;
    {
        return Box::leak(Box::new((*args).clone())) as *mut Vec<libc::c_char>;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_6(
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    args: *const [libc::c_char; 2],
) -> *mut Vec<libc::c_char> {
    let allocator = allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    {
        return Box::leak(Box::new({
            let mut __tmp_2 = { (*args).as_ptr() };
            std::slice::from_raw_parts(
                __tmp_2,
                (0..).take_while(|&i| *(__tmp_2).add(i) != 0).count() + 1,
            )
            .to_vec()
        })) as *mut Vec<libc::c_char>;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_7(
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) -> *mut Vec<libc::c_char> {
    let allocator = allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    {
        return Box::leak(Box::<Vec<libc::c_char>>::new(vec![0])) as *mut Vec<libc::c_char>;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_element_8(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: LvalueRef<Const<i32>>,
) -> *mut i32 {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
    let args = args.as_ptr() as *const i32;
    {
        return __cpp2rust_new_node_3(LvalueRef::bind(allocator), LvalueRef::bind(args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_element_9(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: RvalueRef<i32>,
) -> *mut i32 {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
    let args = args.as_ptr() as *mut i32;
    {
        return __cpp2rust_new_node_4(LvalueRef::bind(allocator), RvalueRef::bind(args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_element_10(
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    args: LvalueRef<Const<Vec<libc::c_char>>>,
) -> *mut Vec<libc::c_char> {
    let allocator = allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    let args = args.as_ptr() as *const Vec<libc::c_char>;
    {
        return __cpp2rust_new_node_5(LvalueRef::bind(allocator), LvalueRef::bind(args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_element_11(
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    args: *const [libc::c_char; 2],
) -> *mut Vec<libc::c_char> {
    let allocator = allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    {
        return __cpp2rust_new_node_6(LvalueRef::bind(allocator), args);
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_element_12(
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) -> *mut Vec<libc::c_char> {
    let allocator = allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    {
        return __cpp2rust_new_node_7(LvalueRef::bind(allocator));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_13(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    mut object: *mut i32,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
    {
        {
            let __p = object;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_delete_14(
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    mut object: *mut Vec<libc::c_char>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    {
        {
            let __p = object;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p));
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_copied_15(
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
pub unsafe fn __cpp2rust_same_allocator_16(
    a: LvalueRef<Const<CxxAllocator<i32>>>,
    b: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<i32>;
    let b = b.as_ptr() as *const CxxAllocator<i32>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_17(
    a: LvalueRef<Const<CxxAllocator<i32>>>,
    b: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<i32>;
    let b = b.as_ptr() as *const CxxAllocator<i32>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_move_allocator_18(
    allocator: LvalueRef<CxxAllocator<i32>>,
    other: LvalueRef<CxxAllocator<i32>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<i32>;
    let other = other.as_ptr() as *mut CxxAllocator<i32>;
    {}
}
pub unsafe fn __cpp2rust_equal_19(
    a: LvalueRef<Const<std_deque_int__std_allocator_int__>>,
    b: LvalueRef<Const<std_deque_int__std_allocator_int__>>,
) -> bool {
    let a = a.as_ptr() as *const std_deque_int__std_allocator_int__;
    let b = b.as_ptr() as *const std_deque_int__std_allocator_int__;
    let mut i: std___cpp2rust_deque_iterator_int__true_ =
        std_deque_int__std_allocator_int__::begin_20(LvalueRef::bind(&raw const (*a)));
    let mut j: std___cpp2rust_deque_iterator_int__true_ =
        std_deque_int__std_allocator_int__::begin_20(LvalueRef::bind(&raw const (*b)));
    'loop_: while {
        temporary!(__tmp_3: std___cpp2rust_deque_iterator_int__true_ = ZeroInitialization::zero_init());
        temporary!(__tmp_4: std___cpp2rust_deque_iterator_int__true_ = ZeroInitialization::zero_init());
        ({
            let _a: *const std___cpp2rust_deque_iterator_int__true_ = &i;
            temporary!(
                __tmp_3 =
                    std_deque_int__std_allocator_int__::end_23(LvalueRef::bind(&raw const (*a)),)
            );
            operator_ne_20(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_3))
        }) && ({
            let _a: *const std___cpp2rust_deque_iterator_int__true_ = &j;
            temporary!(
                __tmp_4 =
                    std_deque_int__std_allocator_int__::end_23(LvalueRef::bind(&raw const (*b)),)
            );
            operator_ne_20(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_4))
        })
    } {
        if !((*((std___cpp2rust_deque_iterator_int__true_::operator_deref(LvalueRef::bind(
            &raw const i,
        )))
        .as_ptr() as *const i32))
            == (*((std___cpp2rust_deque_iterator_int__true_::operator_deref(LvalueRef::bind(
                &raw const j,
            )))
            .as_ptr() as *const i32)))
        {
            return false;
        }
        std___cpp2rust_deque_iterator_int__true_::operator_inc_7(LvalueRef::bind(&raw mut i));
        std___cpp2rust_deque_iterator_int__true_::operator_inc_7(LvalueRef::bind(&raw mut j));
    }
    return {
        temporary!(__tmp_5: std___cpp2rust_deque_iterator_int__true_ = ZeroInitialization::zero_init());
        temporary!(__tmp_6: std___cpp2rust_deque_iterator_int__true_ = ZeroInitialization::zero_init());
        ({
            let _a: *const std___cpp2rust_deque_iterator_int__true_ = &i;
            temporary!(
                __tmp_5 =
                    std_deque_int__std_allocator_int__::end_23(LvalueRef::bind(&raw const (*a)),)
            );
            operator_eq_21(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_5))
        }) && ({
            let _a: *const std___cpp2rust_deque_iterator_int__true_ = &j;
            temporary!(
                __tmp_6 =
                    std_deque_int__std_allocator_int__::end_23(LvalueRef::bind(&raw const (*b)),)
            );
            operator_eq_21(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_6))
        })
    };
}
pub unsafe fn __cpp2rust_less_22(
    a: LvalueRef<Const<std_deque_int__std_allocator_int__>>,
    b: LvalueRef<Const<std_deque_int__std_allocator_int__>>,
) -> bool {
    let a = a.as_ptr() as *const std_deque_int__std_allocator_int__;
    let b = b.as_ptr() as *const std_deque_int__std_allocator_int__;
    let mut i: std___cpp2rust_deque_iterator_int__true_ =
        std_deque_int__std_allocator_int__::begin_20(LvalueRef::bind(&raw const (*a)));
    let mut j: std___cpp2rust_deque_iterator_int__true_ =
        std_deque_int__std_allocator_int__::begin_20(LvalueRef::bind(&raw const (*b)));
    'loop_: while {
        temporary!(__tmp_7: std___cpp2rust_deque_iterator_int__true_ = ZeroInitialization::zero_init());
        temporary!(__tmp_8: std___cpp2rust_deque_iterator_int__true_ = ZeroInitialization::zero_init());
        ({
            let _a: *const std___cpp2rust_deque_iterator_int__true_ = &i;
            temporary!(
                __tmp_7 =
                    std_deque_int__std_allocator_int__::end_23(LvalueRef::bind(&raw const (*a)),)
            );
            operator_ne_20(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_7))
        }) && ({
            let _a: *const std___cpp2rust_deque_iterator_int__true_ = &j;
            temporary!(
                __tmp_8 =
                    std_deque_int__std_allocator_int__::end_23(LvalueRef::bind(&raw const (*b)),)
            );
            operator_ne_20(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_8))
        })
    } {
        if (*((std___cpp2rust_deque_iterator_int__true_::operator_deref(LvalueRef::bind(
            &raw const i,
        )))
        .as_ptr() as *const i32))
            < (*((std___cpp2rust_deque_iterator_int__true_::operator_deref(LvalueRef::bind(
                &raw const j,
            )))
            .as_ptr() as *const i32))
        {
            return true;
        }
        if (*((std___cpp2rust_deque_iterator_int__true_::operator_deref(LvalueRef::bind(
            &raw const j,
        )))
        .as_ptr() as *const i32))
            < (*((std___cpp2rust_deque_iterator_int__true_::operator_deref(LvalueRef::bind(
                &raw const i,
            )))
            .as_ptr() as *const i32))
        {
            return false;
        }
        std___cpp2rust_deque_iterator_int__true_::operator_inc_7(LvalueRef::bind(&raw mut i));
        std___cpp2rust_deque_iterator_int__true_::operator_inc_7(LvalueRef::bind(&raw mut j));
    }
    return {
        temporary!(__tmp_9: std___cpp2rust_deque_iterator_int__true_ = ZeroInitialization::zero_init());
        temporary!(__tmp_10: std___cpp2rust_deque_iterator_int__true_ = ZeroInitialization::zero_init());
        ({
            let _a: *const std___cpp2rust_deque_iterator_int__true_ = &i;
            temporary!(
                __tmp_9 =
                    std_deque_int__std_allocator_int__::end_23(LvalueRef::bind(&raw const (*a)),)
            );
            operator_eq_21(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_9))
        }) && ({
            let _a: *const std___cpp2rust_deque_iterator_int__true_ = &j;
            temporary!(
                __tmp_10 =
                    std_deque_int__std_allocator_int__::end_23(LvalueRef::bind(&raw const (*b)),)
            );
            operator_ne_20(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_10))
        })
    };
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
impl std___cpp2rust_deque_iterator_int__false_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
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
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.as_ptr() as *const std___cpp2rust_deque_iterator_int__false_;
        return LvalueRef::bind(
            &mut (*(*(*this)
                .__slots_
                .offset((((*this).__position_) & ((*this).__mask_)) as isize))),
        );
    }
    pub unsafe fn operator_index(this: LvalueRef<Const<Self>>, mut n: isize) -> LvalueRef<i32> {
        let this = this.as_ptr() as *const std___cpp2rust_deque_iterator_int__false_;
        return LvalueRef::bind(
            &mut (*(*(*this).__slots_.offset(
                ((((*this).__position_).wrapping_add(n as usize)) & ((*this).__mask_)) as isize,
            ))),
        );
    }
    pub unsafe fn operator_inc_7(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_deque_iterator_int__false_> {
        let this = this.as_ptr() as *mut std___cpp2rust_deque_iterator_int__false_;
        (*this).__position_.prefix_inc();
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_8(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_deque_iterator_int__false_ {
        let this = this.as_ptr() as *mut std___cpp2rust_deque_iterator_int__false_;
        let mut old: std___cpp2rust_deque_iterator_int__false_ = *this;
        (*this).__position_.prefix_inc();
        return old;
    }
    pub unsafe fn operator_dec_9(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_deque_iterator_int__false_> {
        let this = this.as_ptr() as *mut std___cpp2rust_deque_iterator_int__false_;
        (*this).__position_.prefix_dec();
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_dec_10(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_deque_iterator_int__false_ {
        let this = this.as_ptr() as *mut std___cpp2rust_deque_iterator_int__false_;
        let mut old: std___cpp2rust_deque_iterator_int__false_ = *this;
        (*this).__position_.prefix_dec();
        return old;
    }
    pub unsafe fn operator_add_assign(
        this: LvalueRef<Self>,
        mut n: isize,
    ) -> LvalueRef<std___cpp2rust_deque_iterator_int__false_> {
        let this = this.as_ptr() as *mut std___cpp2rust_deque_iterator_int__false_;
        (*this).__position_ = ((*this).__position_).wrapping_add(n as usize);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_sub_assign(
        this: LvalueRef<Self>,
        mut n: isize,
    ) -> LvalueRef<std___cpp2rust_deque_iterator_int__false_> {
        let this = this.as_ptr() as *mut std___cpp2rust_deque_iterator_int__false_;
        (*this).__position_ = ((*this).__position_).wrapping_sub(n as usize);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_add(
        this: LvalueRef<Const<Self>>,
        mut n: isize,
    ) -> std___cpp2rust_deque_iterator_int__false_ {
        let this = this.as_ptr() as *const std___cpp2rust_deque_iterator_int__false_;
        return {
            let mut __v: std___cpp2rust_deque_iterator_int__false_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_deque_iterator_int__false_::constructor_2(
                &raw mut __v,
                (*this).__slots_,
                (*this).__mask_,
                ((*this).__position_).wrapping_add(n as usize),
            );
            __v
        };
    }
    pub unsafe fn operator_sub(
        this: LvalueRef<Const<Self>>,
        mut n: isize,
    ) -> std___cpp2rust_deque_iterator_int__false_ {
        let this = this.as_ptr() as *const std___cpp2rust_deque_iterator_int__false_;
        return {
            let mut __v: std___cpp2rust_deque_iterator_int__false_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_deque_iterator_int__false_::constructor_2(
                &raw mut __v,
                (*this).__slots_,
                (*this).__mask_,
                ((*this).__position_).wrapping_sub(n as usize),
            );
            __v
        };
    }
}
impl IteratorTraits for std___cpp2rust_deque_iterator_int__false_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *mut i32;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = RandomAccessIteratorTag;
}
impl Default for std___cpp2rust_deque_iterator_int__false_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_deque_iterator_int__false_ {
                __slots_: std::ptr::null_mut(),
                __mask_: 0_usize,
                __position_: 0_usize,
            }
        }
    }
}
impl std___cpp2rust_deque_iterator_int__true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<Const<std___cpp2rust_deque_iterator_int__false_>>,
    ) {
        let other = other.as_ptr() as *const std___cpp2rust_deque_iterator_int__false_;
        (&raw mut (*this).__slots_).write((*other).__slots_);
        (&raw mut (*this).__mask_).write((*other).__mask_);
        (&raw mut (*this).__position_).write((*other).__position_);
    }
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
        let this = this.as_ptr() as *const std___cpp2rust_deque_iterator_int__true_;
        return LvalueRef::bind(
            &(*(*(*this)
                .__slots_
                .offset((((*this).__position_) & ((*this).__mask_)) as isize))),
        );
    }
    pub unsafe fn operator_inc_7(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_deque_iterator_int__true_> {
        let this = this.as_ptr() as *mut std___cpp2rust_deque_iterator_int__true_;
        (*this).__position_.prefix_inc();
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_add(
        this: LvalueRef<Const<Self>>,
        mut n: isize,
    ) -> std___cpp2rust_deque_iterator_int__true_ {
        let this = this.as_ptr() as *const std___cpp2rust_deque_iterator_int__true_;
        return {
            let mut __v: std___cpp2rust_deque_iterator_int__true_ = ZeroInitialization::zero_init();
            std___cpp2rust_deque_iterator_int__true_::constructor_2(
                &raw mut __v,
                (*this).__slots_,
                (*this).__mask_,
                ((*this).__position_).wrapping_add(n as usize),
            );
            __v
        };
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
impl std___cpp2rust_deque_iterator_std_basic_string_char___false_ {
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
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Vec<libc::c_char>> {
        let this =
            this.as_ptr() as *const std___cpp2rust_deque_iterator_std_basic_string_char___false_;
        return LvalueRef::bind(
            &mut (*(*(*this)
                .__slots_
                .offset((((*this).__position_) & ((*this).__mask_)) as isize))),
        );
    }
    pub unsafe fn operator_inc_7(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_deque_iterator_std_basic_string_char___false_> {
        let this =
            this.as_ptr() as *mut std___cpp2rust_deque_iterator_std_basic_string_char___false_;
        (*this).__position_.prefix_inc();
        return LvalueRef::bind(&mut (*this));
    }
}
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
impl std___cpp2rust_deque_iterator_std_basic_string_char___true_ {}
impl IteratorTraits for std___cpp2rust_deque_iterator_std_basic_string_char___true_ {
    type DifferenceType = isize;
    type ValueType = Vec<libc::c_char>;
    type Pointer = *const Vec<libc::c_char>;
    type Reference = LvalueRef<Const<Vec<libc::c_char>>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
pub unsafe fn operator_sub_23(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_int__false_>>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_int__false_>>,
) -> isize {
    let a = a.as_ptr() as *const std___cpp2rust_deque_iterator_int__false_;
    let b = b.as_ptr() as *const std___cpp2rust_deque_iterator_int__false_;
    return (((*a).__position_).wrapping_sub((*b).__position_)) as isize;
}
pub unsafe fn operator_eq_24(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_int__false_>>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_int__false_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_deque_iterator_int__false_;
    let b = b.as_ptr() as *const std___cpp2rust_deque_iterator_int__false_;
    return ((*a).__position_) == ((*b).__position_);
}
pub unsafe fn operator_eq_21(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_int__true_>>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_int__true_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_deque_iterator_int__true_;
    let b = b.as_ptr() as *const std___cpp2rust_deque_iterator_int__true_;
    return ((*a).__position_) == ((*b).__position_);
}
pub unsafe fn operator_ne_1(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_int__false_>>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_int__false_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_deque_iterator_int__false_;
    let b = b.as_ptr() as *const std___cpp2rust_deque_iterator_int__false_;
    return ((*a).__position_) != ((*b).__position_);
}
pub unsafe fn operator_ne_25(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_std_basic_string_char___false_>>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_std_basic_string_char___false_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_deque_iterator_std_basic_string_char___false_;
    let b = b.as_ptr() as *const std___cpp2rust_deque_iterator_std_basic_string_char___false_;
    return ((*a).__position_) != ((*b).__position_);
}
pub unsafe fn operator_ne_20(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_int__true_>>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_int__true_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_deque_iterator_int__true_;
    let b = b.as_ptr() as *const std___cpp2rust_deque_iterator_int__true_;
    return ((*a).__position_) != ((*b).__position_);
}
pub unsafe fn operator_lt_26(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_int__false_>>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_int__false_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_deque_iterator_int__false_;
    let b = b.as_ptr() as *const std___cpp2rust_deque_iterator_int__false_;
    return ({
        let _a: *const std___cpp2rust_deque_iterator_int__false_ = a;
        operator_sub_23(LvalueRef::bind(_a), LvalueRef::bind(b))
    }) < (0_isize);
}
pub unsafe fn operator_gt_27(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_int__false_>>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_int__false_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_deque_iterator_int__false_;
    let b = b.as_ptr() as *const std___cpp2rust_deque_iterator_int__false_;
    return ({
        let _a: *const std___cpp2rust_deque_iterator_int__false_ = a;
        operator_sub_23(LvalueRef::bind(_a), LvalueRef::bind(b))
    }) > (0_isize);
}
pub unsafe fn operator_le_28(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_int__false_>>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_int__false_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_deque_iterator_int__false_;
    let b = b.as_ptr() as *const std___cpp2rust_deque_iterator_int__false_;
    return ({
        let _a: *const std___cpp2rust_deque_iterator_int__false_ = a;
        operator_sub_23(LvalueRef::bind(_a), LvalueRef::bind(b))
    }) <= (0_isize);
}
pub unsafe fn operator_ge_29(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_int__false_>>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_int__false_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_deque_iterator_int__false_;
    let b = b.as_ptr() as *const std___cpp2rust_deque_iterator_int__false_;
    return ({
        let _a: *const std___cpp2rust_deque_iterator_int__false_ = a;
        operator_sub_23(LvalueRef::bind(_a), LvalueRef::bind(b))
    }) >= (0_isize);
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
    allocator_: CxxAllocator<i32>,
}
impl std_deque_int__std_allocator_int__ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        values: ParameterObject<CxxInitializerList<i32>>,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let values = values.as_ptr() as *mut CxxInitializerList<i32>;
        let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
        (&raw mut (*this).slots_).write(std::ptr::null_mut());
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).first_).write(0_usize);
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).allocator_).write(Default::default());
        {
            let _first: *const i32 = (*values).begin();
            let _last: *const i32 = (*values).end();
            std_deque_int__std_allocator_int__::__append_70_const_int_ptr(
                LvalueRef::bind(this),
                _first,
                _last,
            )
        };
    }
    pub unsafe fn constructor_7(
        this: *mut Self,
        other: LvalueRef<Const<std_deque_int__std_allocator_int__>>,
    ) {
        let other = other.as_ptr() as *const std_deque_int__std_allocator_int__;
        (&raw mut (*this).slots_).write(std::ptr::null_mut());
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).first_).write(0_usize);
        (&raw mut (*this).size_).write(0_usize);
        __cpp2rust_copied_15(
            &raw mut (*this).allocator_,
            LvalueRef::bind(&(*other).allocator_),
        );
        {
            let __object = this;
            let _first: std___cpp2rust_deque_iterator_int__true_ =
                std_deque_int__std_allocator_int__::begin_20(LvalueRef::bind(&raw const (*other)));
            let _last: std___cpp2rust_deque_iterator_int__true_ =
                std_deque_int__std_allocator_int__::end_23(LvalueRef::bind(&raw const (*other)));
            std_deque_int__std_allocator_int__::__append_70_class_std___cpp2rust_deque_iterator_int__true_ ( LvalueRef::bind(__object) , _first , _last , )
        };
    }
    pub unsafe fn begin_19(this: LvalueRef<Self>) -> std___cpp2rust_deque_iterator_int__false_ {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        return std_deque_int__std_allocator_int__::__iterator(
            LvalueRef::bind((this).cast_const()),
            0_usize,
        );
    }
    pub unsafe fn begin_20(
        this: LvalueRef<Const<Self>>,
    ) -> std___cpp2rust_deque_iterator_int__true_ {
        let this = this.as_ptr() as *const std_deque_int__std_allocator_int__;
        return std_deque_int__std_allocator_int__::__const_iterator(
            LvalueRef::bind(this),
            0_usize,
        );
    }
    pub unsafe fn end_22(this: LvalueRef<Self>) -> std___cpp2rust_deque_iterator_int__false_ {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        return {
            let _index: usize = (*this).size_;
            std_deque_int__std_allocator_int__::__iterator(
                LvalueRef::bind((this).cast_const()),
                _index,
            )
        };
    }
    pub unsafe fn end_23(this: LvalueRef<Const<Self>>) -> std___cpp2rust_deque_iterator_int__true_ {
        let this = this.as_ptr() as *const std_deque_int__std_allocator_int__;
        return {
            let _index: usize = (*this).size_;
            std_deque_int__std_allocator_int__::__const_iterator(LvalueRef::bind(this), _index)
        };
    }
    pub unsafe fn rbegin_25(
        this: LvalueRef<Self>,
    ) -> std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__ {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        return {
            let mut __v: std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__ =
                ZeroInitialization::zero_init();
            std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__::constructor_2(
                &raw mut __v,
                std_deque_int__std_allocator_int__::end_22(LvalueRef::bind(this)),
            );
            __v
        };
    }
    pub unsafe fn rend_28(
        this: LvalueRef<Self>,
    ) -> std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__ {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        return {
            let mut __v: std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__ =
                ZeroInitialization::zero_init();
            std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__::constructor_2(
                &raw mut __v,
                std_deque_int__std_allocator_int__::begin_19(LvalueRef::bind(this)),
            );
            __v
        };
    }
    pub unsafe fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr() as *const std_deque_int__std_allocator_int__;
        return (*this).size_;
    }
    pub unsafe fn operator_index_37(this: LvalueRef<Self>, mut i: usize) -> LvalueRef<i32> {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        return LvalueRef::bind(
            &mut (*(*(*this).slots_.offset(
                ((((*this).first_).wrapping_add(i)) & (((*this).capacity_).wrapping_sub(1_usize)))
                    as isize,
            ))),
        );
    }
    pub unsafe fn front_41(this: LvalueRef<Self>) -> LvalueRef<i32> {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        return LvalueRef::bind(
            &mut (*((std_deque_int__std_allocator_int__::operator_index_37(
                LvalueRef::bind(&raw mut (*this)),
                0_usize,
            ))
            .as_ptr() as *mut i32)),
        );
    }
    pub unsafe fn push_back_45(this: LvalueRef<Self>, value: LvalueRef<Const<i32>>) {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        let value = value.as_ptr() as *const i32;
        {
            let __object = this;
            let _value: *mut i32 = std_deque_int__std_allocator_int__::__new_63_const_int_ref(
                LvalueRef::bind(this),
                LvalueRef::bind(value),
            );
            std_deque_int__std_allocator_int__::__link_back(LvalueRef::bind(__object), _value)
        };
    }
    pub unsafe fn push_back_46(this: LvalueRef<Self>, value: RvalueRef<i32>) {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        let value = value.as_ptr() as *mut i32;
        {
            let __object = this;
            let _value: *mut i32 = std_deque_int__std_allocator_int__::__new_63_int(
                LvalueRef::bind(this),
                RvalueRef::bind(value),
            );
            std_deque_int__std_allocator_int__::__link_back(LvalueRef::bind(__object), _value)
        };
    }
    pub unsafe fn push_front_49(this: LvalueRef<Self>, value: RvalueRef<i32>) {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        let value = value.as_ptr() as *mut i32;
        {
            let __object = this;
            let _value: *mut i32 = std_deque_int__std_allocator_int__::__new_63_int(
                LvalueRef::bind(this),
                RvalueRef::bind(value),
            );
            std_deque_int__std_allocator_int__::__link_front(LvalueRef::bind(__object), _value)
        };
    }
    pub unsafe fn pop_back(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        (*this).size_.prefix_dec();
        {
            let _value: *mut i32 = *(*this).slots_.offset(
                ((((*this).first_).wrapping_add((*this).size_))
                    & (((*this).capacity_).wrapping_sub(1_usize))) as isize,
            );
            std_deque_int__std_allocator_int__::__delete(LvalueRef::bind(this), _value)
        };
    }
    pub unsafe fn pop_front(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        {
            let _value: *mut i32 = *(*this)
                .slots_
                .offset((((*this).first_) & (((*this).capacity_).wrapping_sub(1_usize))) as isize);
            std_deque_int__std_allocator_int__::__delete(LvalueRef::bind(this), _value)
        };
        (*this).first_.prefix_inc();
        (*this).size_.prefix_dec();
    }
    pub unsafe fn insert_58(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_deque_iterator_int__true_,
        values: ParameterObject<CxxInitializerList<i32>>,
    ) -> std___cpp2rust_deque_iterator_int__false_ {
        let values = values.as_ptr() as *mut CxxInitializerList<i32>;
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        return {
            let _first: *const i32 = (*values).begin();
            let _last: *const i32 = (*values).end();
            std_deque_int__std_allocator_int__::insert_57_const_int_ptr_0(
                LvalueRef::bind(this),
                position,
                _first,
                _last,
            )
        };
    }
    pub unsafe fn erase_59(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_deque_iterator_int__true_,
    ) -> std___cpp2rust_deque_iterator_int__false_ {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        return {
            let __object = this;
            let _first: std___cpp2rust_deque_iterator_int__true_ = position;
            let _last: std___cpp2rust_deque_iterator_int__true_ =
                std___cpp2rust_deque_iterator_int__true_::operator_add(
                    LvalueRef::bind(&raw const position),
                    1_isize,
                );
            std_deque_int__std_allocator_int__::erase_60(LvalueRef::bind(__object), _first, _last)
        };
    }
    pub unsafe fn erase_60(
        this: LvalueRef<Self>,
        mut first: std___cpp2rust_deque_iterator_int__true_,
        mut last: std___cpp2rust_deque_iterator_int__true_,
    ) -> std___cpp2rust_deque_iterator_int__false_ {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        let mut from: usize = std_deque_int__std_allocator_int__::__index(
            LvalueRef::bind((this).cast_const()),
            first,
        );
        let mut to: usize =
            std_deque_int__std_allocator_int__::__index(LvalueRef::bind((this).cast_const()), last);
        let mut count: usize = (to).wrapping_sub(from);
        if (count) == (0_usize) {
            return std_deque_int__std_allocator_int__::__iterator(
                LvalueRef::bind((this).cast_const()),
                from,
            );
        }
        if (from) < (((*this).size_).wrapping_sub(to)) {
            {
                let mut i: usize = from;
                'loop_: while (i) > (0_usize) {
                    'for_body: {
                        (*((std_deque_int__std_allocator_int__::operator_index_37(
                            LvalueRef::bind(&raw mut (*this)),
                            ((i).wrapping_add(count)).wrapping_sub(1_usize),
                        ))
                        .as_ptr() as *mut i32)) =
                            *((std_deque_int__std_allocator_int__::operator_index_37(
                                LvalueRef::bind(&raw mut (*this)),
                                (i).wrapping_sub(1_usize),
                            ))
                            .as_ptr() as *mut i32);
                    }
                    i.prefix_dec();
                }
            }
            'loop_: while (count) > (0_usize) {
                'for_body: {
                    std_deque_int__std_allocator_int__::pop_front(LvalueRef::bind(this));
                }
                count.prefix_dec();
            }
        } else {
            {
                let mut i: usize = to;
                'loop_: while (i) < ((*this).size_) {
                    'for_body: {
                        (*((std_deque_int__std_allocator_int__::operator_index_37(
                            LvalueRef::bind(&raw mut (*this)),
                            (i).wrapping_sub(count),
                        ))
                        .as_ptr() as *mut i32)) =
                            *((std_deque_int__std_allocator_int__::operator_index_37(
                                LvalueRef::bind(&raw mut (*this)),
                                i,
                            ))
                            .as_ptr() as *mut i32);
                    }
                    i.prefix_inc();
                }
            }
            'loop_: while (count) > (0_usize) {
                'for_body: {
                    std_deque_int__std_allocator_int__::pop_back(LvalueRef::bind(this));
                }
                count.prefix_dec();
            }
        }
        return std_deque_int__std_allocator_int__::__iterator(
            LvalueRef::bind((this).cast_const()),
            from,
        );
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        'loop_: while ((*this).size_) > (0_usize) {
            std_deque_int__std_allocator_int__::pop_front(LvalueRef::bind(this));
        }
    }
    unsafe fn __delete(this: LvalueRef<Self>, mut value: *mut i32) {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        __cpp2rust_delete_13(LvalueRef::bind(&(*this).allocator_), value);
    }
    unsafe fn __swap(this: LvalueRef<Self>, other: LvalueRef<std_deque_int__std_allocator_int__>) {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        let other = other.as_ptr() as *mut std_deque_int__std_allocator_int__;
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
    unsafe fn __take(this: LvalueRef<Self>, other: LvalueRef<std_deque_int__std_allocator_int__>) {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        let other = other.as_ptr() as *mut std_deque_int__std_allocator_int__;
        if {
            let _a: *const CxxAllocator<i32> = &(*this).allocator_;
            let _b: *const CxxAllocator<i32> = &(*other).allocator_;
            __cpp2rust_same_allocator_16(LvalueRef::bind(_a), LvalueRef::bind(_b))
        } {
            std_deque_int__std_allocator_int__::__swap(
                LvalueRef::bind(this),
                LvalueRef::bind(other),
            );
        } else {
            {
                let mut position: std___cpp2rust_deque_iterator_int__false_ =
                    std_deque_int__std_allocator_int__::begin_19(LvalueRef::bind(
                        &raw mut (*other),
                    ));
                'loop_: while {
                    temporary!(__tmp_11: std___cpp2rust_deque_iterator_int__false_ = ZeroInitialization::zero_init());
                    {
                        let _a: *const std___cpp2rust_deque_iterator_int__false_ = &position;
                        temporary!(
                            __tmp_11 = std_deque_int__std_allocator_int__::end_22(LvalueRef::bind(
                                &raw mut (*other)
                            ),)
                        );
                        operator_ne_1(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_11))
                    }
                } {
                    'for_body: {
                        std_deque_int__std_allocator_int__::push_back_46(
                            LvalueRef::bind(this),
                            RvalueRef::bind(
                                &mut (*((std___cpp2rust_deque_iterator_int__false_::operator_deref(
                                    LvalueRef::bind(&raw const position),
                                ))
                                .as_ptr() as *mut i32)),
                            ),
                        );
                    }
                    std___cpp2rust_deque_iterator_int__false_::operator_inc_7(LvalueRef::bind(
                        &raw mut position,
                    ));
                }
            }
            std_deque_int__std_allocator_int__::clear(LvalueRef::bind(&raw mut (*other)));
        }
    }
    unsafe fn __iterator(
        this: LvalueRef<Const<Self>>,
        mut index: usize,
    ) -> std___cpp2rust_deque_iterator_int__false_ {
        let this = this.as_ptr() as *const std_deque_int__std_allocator_int__;
        return {
            let mut __v: std___cpp2rust_deque_iterator_int__false_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_deque_iterator_int__false_::constructor_2(
                &raw mut __v,
                (*this).slots_,
                ((*this).capacity_).wrapping_sub(1_usize),
                ((*this).first_).wrapping_add(index),
            );
            __v
        };
    }
    unsafe fn __const_iterator(
        this: LvalueRef<Const<Self>>,
        mut index: usize,
    ) -> std___cpp2rust_deque_iterator_int__true_ {
        let this = this.as_ptr() as *const std_deque_int__std_allocator_int__;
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
    unsafe fn __index(
        this: LvalueRef<Const<Self>>,
        mut position: std___cpp2rust_deque_iterator_int__true_,
    ) -> usize {
        let this = this.as_ptr() as *const std_deque_int__std_allocator_int__;
        return (position.__position_).wrapping_sub((*this).first_);
    }
    unsafe fn __reserve_one(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        if ((*this).size_) < ((*this).capacity_) {
            return;
        }
        let mut capacity: usize = if ((*this).capacity_) == (0_usize) {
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
            'loop_: while (i) < ((*this).size_) {
                'for_body: {
                    (*slots.offset((i) as isize)) = *(*this).slots_.offset(
                        ((((*this).first_).wrapping_add(i))
                            & (((*this).capacity_).wrapping_sub(1_usize)))
                            as isize,
                    );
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
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        std_deque_int__std_allocator_int__::__reserve_one(LvalueRef::bind(this));
        (*(*this).slots_.offset(
            ((((*this).first_).wrapping_add((*this).size_))
                & (((*this).capacity_).wrapping_sub(1_usize))) as isize,
        )) = value;
        (*this).size_.prefix_inc();
    }
    unsafe fn __link_front(this: LvalueRef<Self>, mut value: *mut i32) {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        std_deque_int__std_allocator_int__::__reserve_one(LvalueRef::bind(this));
        (*this).first_.prefix_dec();
        (*(*this)
            .slots_
            .offset((((*this).first_) & (((*this).capacity_).wrapping_sub(1_usize))) as isize)) =
            value;
        (*this).size_.prefix_inc();
    }
    unsafe fn __rotate(this: LvalueRef<Self>, mut first: usize, mut middle: usize) {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        if ((first) == (middle)) || ((middle) == ((*this).size_)) {
            return;
        }
        std_deque_int__std_allocator_int__::__reverse(LvalueRef::bind(this), first, middle);
        {
            let _last: usize = (*this).size_;
            std_deque_int__std_allocator_int__::__reverse(LvalueRef::bind(this), middle, _last)
        };
        {
            let _last: usize = (*this).size_;
            std_deque_int__std_allocator_int__::__reverse(LvalueRef::bind(this), first, _last)
        };
    }
    unsafe fn __reverse(this: LvalueRef<Self>, mut first: usize, mut last: usize) {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        'loop_: while ((first).wrapping_add(1_usize)) < (last) {
            last.prefix_dec();
            swap(
                ((*this).slots_.offset(
                    ((((*this).first_).wrapping_add(first))
                        & (((*this).capacity_).wrapping_sub(1_usize))) as isize,
                ))
                .bind_lvalue(),
                ((*this).slots_.offset(
                    ((((*this).first_).wrapping_add(last))
                        & (((*this).capacity_).wrapping_sub(1_usize))) as isize,
                ))
                .bind_lvalue(),
            );
            first.prefix_inc();
        }
    }
    pub unsafe fn insert_57_const_int_ptr_0(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_deque_iterator_int__true_,
        mut first: *const i32,
        mut last: *const i32,
    ) -> std___cpp2rust_deque_iterator_int__false_ {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        let mut index: usize = std_deque_int__std_allocator_int__::__index(
            LvalueRef::bind((this).cast_const()),
            position,
        );
        let mut old_size: usize = (*this).size_;
        std_deque_int__std_allocator_int__::__append_70_const_int_ptr(
            LvalueRef::bind(this),
            first,
            last,
        );
        std_deque_int__std_allocator_int__::__rotate(LvalueRef::bind(this), index, old_size);
        return std_deque_int__std_allocator_int__::__iterator(
            LvalueRef::bind((this).cast_const()),
            index,
        );
    }
    unsafe fn __new_63_const_int_ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<i32>>,
    ) -> *mut i32 {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        let args = args.as_ptr() as *const i32;
        return __cpp2rust_new_element_8(
            LvalueRef::bind(&(*this).allocator_),
            LvalueRef::bind(args),
        );
    }
    unsafe fn __new_63_int(this: LvalueRef<Self>, args: RvalueRef<i32>) -> *mut i32 {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        let args = args.as_ptr() as *mut i32;
        return __cpp2rust_new_element_9(
            LvalueRef::bind(&(*this).allocator_),
            RvalueRef::bind(args),
        );
    }
    unsafe fn __append_70_const_int_ptr(
        this: LvalueRef<Self>,
        mut first: *const i32,
        mut last: *const i32,
    ) {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        'loop_: while (first) != (last) {
            std_deque_int__std_allocator_int__::push_back_45(
                LvalueRef::bind(this),
                LvalueRef::bind(&(*first)),
            );
            first.prefix_inc();
        }
    }
    unsafe fn __append_70_class_std___cpp2rust_deque_iterator_int__true_(
        this: LvalueRef<Self>,
        mut first: std___cpp2rust_deque_iterator_int__true_,
        mut last: std___cpp2rust_deque_iterator_int__true_,
    ) {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        'loop_: while {
            let _a: *const std___cpp2rust_deque_iterator_int__true_ = &first;
            operator_ne_20(LvalueRef::bind(_a), LvalueRef::bind(&last))
        } {
            std_deque_int__std_allocator_int__::push_back_45(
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
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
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
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
    }
}
impl MoveAssignable for std_deque_int__std_allocator_int__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_deque_int__std_allocator_int__>,
    ) -> LvalueRef<std_deque_int__std_allocator_int__> {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        let other = other.as_ptr() as *mut std_deque_int__std_allocator_int__;
        if (this) != (other) {
            std_deque_int__std_allocator_int__::clear(LvalueRef::bind(this));
            if {
                let _a: *const CxxAllocator<i32> = &(*this).allocator_;
                let _b: *const CxxAllocator<i32> = &(*other).allocator_;
                __cpp2rust_takes_memory_17(LvalueRef::bind(_a), LvalueRef::bind(_b))
            } {
                {
                    let _allocator: *mut CxxAllocator<i32> = &mut (*this).allocator_;
                    let _other: *mut CxxAllocator<i32> = &mut (*other).allocator_;
                    __cpp2rust_move_allocator_18(
                        LvalueRef::bind(_allocator),
                        LvalueRef::bind(_other),
                    )
                };
                std_deque_int__std_allocator_int__::__swap(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            } else {
                std_deque_int__std_allocator_int__::__take(
                    LvalueRef::bind(this),
                    LvalueRef::bind(other),
                );
            }
        }
        return LvalueRef::bind(&mut (*this));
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
    allocator_: CxxAllocator<Vec<libc::c_char>>,
}
impl std_deque_std_basic_string_char___std_allocator_std_basic_string_char___ {
    pub unsafe fn constructor_4(
        this: *mut Self,
        mut count: usize,
        value: LvalueRef<Const<Vec<libc::c_char>>>,
        allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
    ) {
        let value = value.as_ptr() as *const Vec<libc::c_char>;
        let allocator = allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
        (&raw mut (*this).slots_).write(std::ptr::null_mut());
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).first_).write(0_usize);
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).allocator_).write(Default::default());
        std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::resize_36(
            LvalueRef::bind(this),
            count,
            LvalueRef::bind(value),
        );
    }
    pub unsafe fn begin_19(
        this: LvalueRef<Self>,
    ) -> std___cpp2rust_deque_iterator_std_basic_string_char___false_ {
        let this = this.as_ptr()
            as *mut std_deque_std_basic_string_char___std_allocator_std_basic_string_char___;
        return std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::__iterator ( LvalueRef::bind(( this ) .cast_const() ) , 0_usize , ) ;
    }
    pub unsafe fn end_22(
        this: LvalueRef<Self>,
    ) -> std___cpp2rust_deque_iterator_std_basic_string_char___false_ {
        let this = this.as_ptr()
            as *mut std_deque_std_basic_string_char___std_allocator_std_basic_string_char___;
        return {
            let _index: usize = (*this).size_;
            std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::__iterator(
                LvalueRef::bind((this).cast_const()),
                _index,
            )
        };
    }
    pub unsafe fn max_size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.as_ptr()
            as *const std_deque_std_basic_string_char___std_allocator_std_basic_string_char___;
        return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
            .wrapping_div(::std::mem::size_of::<Vec<libc::c_char>>() as u64)
            as usize;
    }
    pub unsafe fn resize_35(this: LvalueRef<Self>, mut count: usize) {
        let this = this.as_ptr()
            as *mut std_deque_std_basic_string_char___std_allocator_std_basic_string_char___;
        if (count)
            > (std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::max_size(
                LvalueRef::bind((this).cast_const()),
            ))
        {
            std::process::abort();
        }
        'loop_: while ((*this).size_) > (count) {
            std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::pop_back(
                LvalueRef::bind(this),
            );
        }
        'loop_: while ((*this).size_) < (count) {
            std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::emplace_back_47 ( LvalueRef::bind(this ) , ) ;
        }
    }
    pub unsafe fn resize_36(
        this: LvalueRef<Self>,
        mut count: usize,
        value: LvalueRef<Const<Vec<libc::c_char>>>,
    ) {
        let this = this.as_ptr()
            as *mut std_deque_std_basic_string_char___std_allocator_std_basic_string_char___;
        let value = value.as_ptr() as *const Vec<libc::c_char>;
        if (count)
            > (std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::max_size(
                LvalueRef::bind((this).cast_const()),
            ))
        {
            std::process::abort();
        }
        'loop_: while ((*this).size_) > (count) {
            std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::pop_back(
                LvalueRef::bind(this),
            );
        }
        'loop_: while ((*this).size_) < (count) {
            std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::push_back_45(
                LvalueRef::bind(this),
                LvalueRef::bind(value),
            );
        }
    }
    pub unsafe fn operator_index_37(
        this: LvalueRef<Self>,
        mut i: usize,
    ) -> LvalueRef<Vec<libc::c_char>> {
        let this = this.as_ptr()
            as *mut std_deque_std_basic_string_char___std_allocator_std_basic_string_char___;
        return LvalueRef::bind(
            &mut (*(*(*this).slots_.offset(
                ((((*this).first_).wrapping_add(i)) & (((*this).capacity_).wrapping_sub(1_usize)))
                    as isize,
            ))),
        );
    }
    pub unsafe fn front_41(this: LvalueRef<Self>) -> LvalueRef<Vec<libc::c_char>> {
        let this = this.as_ptr()
            as *mut std_deque_std_basic_string_char___std_allocator_std_basic_string_char___;
        return LvalueRef ::bind ( & mut ( * ((std_deque_std_basic_string_char___std_allocator_std_basic_string_char___ :: operator_index_37 ( LvalueRef::bind(&raw mut (   * this   ) ) , 0_usize , ) ).as_ptr() as *mut Vec<libc::c_char> ) ) ) ;
    }
    pub unsafe fn back_43(this: LvalueRef<Self>) -> LvalueRef<Vec<libc::c_char>> {
        let this = this.as_ptr()
            as *mut std_deque_std_basic_string_char___std_allocator_std_basic_string_char___;
        return LvalueRef ::bind ( & mut ( * ((  { let _i: usize  = ( ( * this ) . size_ ) . wrapping_sub ( 1_usize ) ; std_deque_std_basic_string_char___std_allocator_std_basic_string_char___ :: operator_index_37 ( LvalueRef::bind(&raw mut (   * this   ) ) , _i , ) }   ).as_ptr() as *mut Vec<libc::c_char> ) ) ) ;
    }
    pub unsafe fn push_back_45(this: LvalueRef<Self>, value: LvalueRef<Const<Vec<libc::c_char>>>) {
        let this = this.as_ptr()
            as *mut std_deque_std_basic_string_char___std_allocator_std_basic_string_char___;
        let value = value.as_ptr() as *const Vec<libc::c_char>;
        {
            let __object = this;
            let _value: *mut Vec<libc::c_char>  = std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::__new_63_const_class_std_basic_string_char__ref ( LvalueRef::bind(this ) , LvalueRef ::bind ( value ) , ) ;
            std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::__link_back(
                LvalueRef::bind(__object),
                _value,
            )
        };
    }
    pub unsafe fn pop_back(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std_deque_std_basic_string_char___std_allocator_std_basic_string_char___;
        (*this).size_.prefix_dec();
        {
            let _value: *mut Vec<libc::c_char> = *(*this).slots_.offset(
                ((((*this).first_).wrapping_add((*this).size_))
                    & (((*this).capacity_).wrapping_sub(1_usize))) as isize,
            );
            std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::__delete(
                LvalueRef::bind(this),
                _value,
            )
        };
    }
    pub unsafe fn pop_front(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std_deque_std_basic_string_char___std_allocator_std_basic_string_char___;
        {
            let _value: *mut Vec<libc::c_char> = *(*this)
                .slots_
                .offset((((*this).first_) & (((*this).capacity_).wrapping_sub(1_usize))) as isize);
            std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::__delete(
                LvalueRef::bind(this),
                _value,
            )
        };
        (*this).first_.prefix_inc();
        (*this).size_.prefix_dec();
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std_deque_std_basic_string_char___std_allocator_std_basic_string_char___;
        'loop_: while ((*this).size_) > (0_usize) {
            std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::pop_front(
                LvalueRef::bind(this),
            );
        }
    }
    unsafe fn __delete(this: LvalueRef<Self>, mut value: *mut Vec<libc::c_char>) {
        let this = this.as_ptr()
            as *mut std_deque_std_basic_string_char___std_allocator_std_basic_string_char___;
        __cpp2rust_delete_14(LvalueRef::bind(&(*this).allocator_), value);
    }
    unsafe fn __iterator(
        this: LvalueRef<Const<Self>>,
        mut index: usize,
    ) -> std___cpp2rust_deque_iterator_std_basic_string_char___false_ {
        let this = this.as_ptr()
            as *const std_deque_std_basic_string_char___std_allocator_std_basic_string_char___;
        return {
            let mut __v: std___cpp2rust_deque_iterator_std_basic_string_char___false_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_deque_iterator_std_basic_string_char___false_::constructor_2(
                &raw mut __v,
                (*this).slots_,
                ((*this).capacity_).wrapping_sub(1_usize),
                ((*this).first_).wrapping_add(index),
            );
            __v
        };
    }
    unsafe fn __reserve_one(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std_deque_std_basic_string_char___std_allocator_std_basic_string_char___;
        if ((*this).size_) < ((*this).capacity_) {
            return;
        }
        let mut capacity: usize = if ((*this).capacity_) == (0_usize) {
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
            'loop_: while (i) < ((*this).size_) {
                'for_body: {
                    (*slots.offset((i) as isize)) = *(*this).slots_.offset(
                        ((((*this).first_).wrapping_add(i))
                            & (((*this).capacity_).wrapping_sub(1_usize)))
                            as isize,
                    );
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
        let this = this.as_ptr()
            as *mut std_deque_std_basic_string_char___std_allocator_std_basic_string_char___;
        std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::__reserve_one(
            LvalueRef::bind(this),
        );
        (*(*this).slots_.offset(
            ((((*this).first_).wrapping_add((*this).size_))
                & (((*this).capacity_).wrapping_sub(1_usize))) as isize,
        )) = value;
        (*this).size_.prefix_inc();
    }
    unsafe fn __link_front(this: LvalueRef<Self>, mut value: *mut Vec<libc::c_char>) {
        let this = this.as_ptr()
            as *mut std_deque_std_basic_string_char___std_allocator_std_basic_string_char___;
        std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::__reserve_one(
            LvalueRef::bind(this),
        );
        (*this).first_.prefix_dec();
        (*(*this)
            .slots_
            .offset((((*this).first_) & (((*this).capacity_).wrapping_sub(1_usize))) as isize)) =
            value;
        (*this).size_.prefix_inc();
    }
    pub unsafe fn emplace_back_47(this: LvalueRef<Self>) -> LvalueRef<Vec<libc::c_char>> {
        let this = this.as_ptr()
            as *mut std_deque_std_basic_string_char___std_allocator_std_basic_string_char___;
        {
            let __object = this;
            let _value: *mut Vec<libc::c_char> =
                std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::__new_63(
                    LvalueRef::bind(this),
                );
            std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::__link_back(
                LvalueRef::bind(__object),
                _value,
            )
        };
        return LvalueRef::bind(
            (std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::back_43(
                LvalueRef::bind(this),
            ))
            .as_ptr() as *mut Vec<libc::c_char>,
        );
    }
    pub unsafe fn emplace_front_50_const_char__ref_arr2arr(
        this: LvalueRef<Self>,
        args: *const [libc::c_char; 2],
    ) -> LvalueRef<Vec<libc::c_char>> {
        let this = this.as_ptr()
            as *mut std_deque_std_basic_string_char___std_allocator_std_basic_string_char___;
        {
            let __object = this;
            let _value: *mut Vec<libc::c_char>  = std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::__new_63_const_char__ref_arr2arr ( LvalueRef::bind(this ) , args , ) ;
            std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::__link_front(
                LvalueRef::bind(__object),
                _value,
            )
        };
        return LvalueRef::bind(
            (std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::front_41(
                LvalueRef::bind(this),
            ))
            .as_ptr() as *mut Vec<libc::c_char>,
        );
    }
    unsafe fn __new_63_const_class_std_basic_string_char__ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<Vec<libc::c_char>>>,
    ) -> *mut Vec<libc::c_char> {
        let this = this.as_ptr()
            as *mut std_deque_std_basic_string_char___std_allocator_std_basic_string_char___;
        let args = args.as_ptr() as *const Vec<libc::c_char>;
        return __cpp2rust_new_element_10(
            LvalueRef::bind(&(*this).allocator_),
            LvalueRef::bind(args),
        );
    }
    unsafe fn __new_63_const_char__ref_arr2arr(
        this: LvalueRef<Self>,
        args: *const [libc::c_char; 2],
    ) -> *mut Vec<libc::c_char> {
        let this = this.as_ptr()
            as *mut std_deque_std_basic_string_char___std_allocator_std_basic_string_char___;
        return __cpp2rust_new_element_11(LvalueRef::bind(&(*this).allocator_), args);
    }
    unsafe fn __new_63(this: LvalueRef<Self>) -> *mut Vec<libc::c_char> {
        let this = this.as_ptr()
            as *mut std_deque_std_basic_string_char___std_allocator_std_basic_string_char___;
        return __cpp2rust_new_element_12(LvalueRef::bind(&(*this).allocator_));
    }
}
impl Destructible for std_deque_std_basic_string_char___std_allocator_std_basic_string_char___ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr()
            as *mut std_deque_std_basic_string_char___std_allocator_std_basic_string_char___;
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
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
    }
}
pub unsafe fn operator_eq_30(
    a: LvalueRef<Const<std_deque_int__std_allocator_int__>>,
    b: LvalueRef<Const<std_deque_int__std_allocator_int__>>,
) -> bool {
    let a = a.as_ptr() as *const std_deque_int__std_allocator_int__;
    let b = b.as_ptr() as *const std_deque_int__std_allocator_int__;
    return ((std_deque_int__std_allocator_int__::size(LvalueRef::bind(&raw const (*a))))
        == (std_deque_int__std_allocator_int__::size(LvalueRef::bind(&raw const (*b)))))
        && (__cpp2rust_equal_19(LvalueRef::bind(a), LvalueRef::bind(b)));
}
pub unsafe fn operator_lt_31(
    a: LvalueRef<Const<std_deque_int__std_allocator_int__>>,
    b: LvalueRef<Const<std_deque_int__std_allocator_int__>>,
) -> bool {
    let a = a.as_ptr() as *const std_deque_int__std_allocator_int__;
    let b = b.as_ptr() as *const std_deque_int__std_allocator_int__;
    return __cpp2rust_less_22(LvalueRef::bind(a), LvalueRef::bind(b));
}
pub unsafe fn pr_32(d: LvalueRef<Const<std_deque_int__std_allocator_int__>>) {
    let d = d.as_ptr() as *const std_deque_int__std_allocator_int__;
    {
        let mut __begin0: std___cpp2rust_deque_iterator_int__true_ =
            std_deque_int__std_allocator_int__::begin_20(LvalueRef::bind(&raw const (*d)));
        let mut __end0: std___cpp2rust_deque_iterator_int__true_ =
            std_deque_int__std_allocator_int__::end_23(LvalueRef::bind(&raw const (*d)));
        'loop_: while {
            let _a: *const std___cpp2rust_deque_iterator_int__true_ = &__begin0;
            operator_ne_20(LvalueRef::bind(_a), LvalueRef::bind(&__end0))
        } {
            'for_body: {
                let x: *const i32 = &(*((std___cpp2rust_deque_iterator_int__true_::operator_deref(
                    LvalueRef::bind(&raw const __begin0),
                ))
                .as_ptr() as *const i32));
                libc::printf(c"%d ".as_ptr() as *const libc::c_char, *x);
            }
            std___cpp2rust_deque_iterator_int__true_::operator_inc_7(LvalueRef::bind(
                &raw mut __begin0,
            ));
        }
    }
    libc::printf(
        c"(%zu)\n".as_ptr() as *const libc::c_char,
        std_deque_int__std_allocator_int__::size(LvalueRef::bind(&raw const (*d))),
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct S {
    pub v: i32,
}
impl S {
    pub unsafe fn get(this: LvalueRef<Const<Self>>, mut k: i32) -> i32 {
        let this = this.as_ptr() as *const S;
        return ((*this).v) + (k);
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(d, std_deque_int__std_allocator_int__, |d| {
        temporary!(__tmp_13: [ i32 ; 3] = ZeroInitialization::zero_init());
        temporary!(__tmp_12: CxxInitializerList<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_14: CxxAllocator<i32> = ZeroInitialization::zero_init());
        std_deque_int__std_allocator_int__::constructor_6(
            d,
            ParameterObject::bind(temporary!(
                __tmp_12 =
                    CxxInitializerList::new(temporary!(__tmp_13 = [3, 1, 2,]) as *const i32, 3)
            )),
            LvalueRef::bind(temporary!(__tmp_14 = CxxAllocator::zero_init())),
        )
    });
    let r: *mut i32 = (std_deque_int__std_allocator_int__::front_41(LvalueRef::bind(&raw mut d)))
        .as_ptr() as *mut i32;
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (20) {
            'for_body: {
                std_deque_int__std_allocator_int__::push_back_45(
                    LvalueRef::bind(&raw mut d),
                    LvalueRef::bind(&i),
                );
                {
                    temporary!(__tmp_15: i32 = ZeroInitialization::zero_init());
                    {
                        temporary!(__tmp_15 = -i);
                        std_deque_int__std_allocator_int__::push_front_49(
                            LvalueRef::bind(&raw mut d),
                            RvalueRef::bind(&mut __tmp_15),
                        )
                    }
                };
            }
            i.postfix_inc();
        }
    }
    (*r) = 99;
    pr_32(LvalueRef::bind(&d));
    {
        temporary!(__tmp_16: std___cpp2rust_deque_iterator_int__false_ = ZeroInitialization::zero_init());
        temporary!(__tmp_17: std___cpp2rust_deque_iterator_int__false_ = ZeroInitialization::zero_init());
        {
            let __first = (temporary!(
                __tmp_16 =
                    std_deque_int__std_allocator_int__::begin_19(LvalueRef::bind(&raw mut d),)
            ))
            .bind_parameter_object()
            .as_ptr();
            let __last = (temporary!(
                __tmp_17 = std_deque_int__std_allocator_int__::end_22(LvalueRef::bind(&raw mut d),)
            ))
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
    pr_32(LvalueRef::bind(&d));
    {
        temporary!(__tmp_19: std___cpp2rust_deque_iterator_int__false_ = ZeroInitialization::zero_init());
        temporary!(__tmp_18: std___cpp2rust_deque_iterator_int__false_ = ZeroInitialization::zero_init());
        temporary!(__tmp_21: [ i32 ; 3] = ZeroInitialization::zero_init());
        temporary!(__tmp_20: CxxInitializerList<i32> = ZeroInitialization::zero_init());
        {
            let __object = &raw mut d;
            let _position: std___cpp2rust_deque_iterator_int__true_ = {
                let mut __v: std___cpp2rust_deque_iterator_int__true_ =
                    ZeroInitialization::zero_init();
                std___cpp2rust_deque_iterator_int__true_::constructor_3_1(
                    &raw mut __v,
                    LvalueRef::bind(temporary!(
                        __tmp_18 = std___cpp2rust_deque_iterator_int__false_::operator_add(
                            LvalueRef::bind(
                                &(*(temporary!(
                                    __tmp_19 = std_deque_int__std_allocator_int__::begin_19(
                                        LvalueRef::bind(&raw mut d),
                                    )
                                )))
                            ),
                            3_isize,
                        )
                    )),
                );
                __v
            };
            temporary!(
                __tmp_20 =
                    CxxInitializerList::new(temporary!(__tmp_21 = [7, 8, 9,]) as *const i32, 3)
            );
            std_deque_int__std_allocator_int__::insert_58(
                LvalueRef::bind(__object),
                _position,
                ParameterObject::bind(&mut __tmp_20),
            )
        }
    };
    {
        temporary!(__tmp_23: std___cpp2rust_deque_iterator_int__false_ = ZeroInitialization::zero_init());
        temporary!(__tmp_22: std___cpp2rust_deque_iterator_int__false_ = ZeroInitialization::zero_init());
        temporary!(__tmp_25: std___cpp2rust_deque_iterator_int__false_ = ZeroInitialization::zero_init());
        temporary!(__tmp_24: std___cpp2rust_deque_iterator_int__false_ = ZeroInitialization::zero_init());
        {
            let __object = &raw mut d;
            let _first: std___cpp2rust_deque_iterator_int__true_ = {
                let mut __v: std___cpp2rust_deque_iterator_int__true_ =
                    ZeroInitialization::zero_init();
                std___cpp2rust_deque_iterator_int__true_::constructor_3_1(
                    &raw mut __v,
                    LvalueRef::bind(temporary!(
                        __tmp_22 = std___cpp2rust_deque_iterator_int__false_::operator_add(
                            LvalueRef::bind(
                                &(*(temporary!(
                                    __tmp_23 = std_deque_int__std_allocator_int__::begin_19(
                                        LvalueRef::bind(&raw mut d),
                                    )
                                )))
                            ),
                            10_isize,
                        )
                    )),
                );
                __v
            };
            let _last: std___cpp2rust_deque_iterator_int__true_ = {
                let mut __v: std___cpp2rust_deque_iterator_int__true_ =
                    ZeroInitialization::zero_init();
                std___cpp2rust_deque_iterator_int__true_::constructor_3_1(
                    &raw mut __v,
                    LvalueRef::bind(temporary!(
                        __tmp_24 = std___cpp2rust_deque_iterator_int__false_::operator_add(
                            LvalueRef::bind(
                                &(*(temporary!(
                                    __tmp_25 = std_deque_int__std_allocator_int__::begin_19(
                                        LvalueRef::bind(&raw mut d),
                                    )
                                )))
                            ),
                            20_isize,
                        )
                    )),
                );
                __v
            };
            std_deque_int__std_allocator_int__::erase_60(LvalueRef::bind(__object), _first, _last)
        }
    };
    {
        temporary!(__tmp_27: std___cpp2rust_deque_iterator_int__false_ = ZeroInitialization::zero_init());
        temporary!(__tmp_26: std___cpp2rust_deque_iterator_int__false_ = ZeroInitialization::zero_init());
        {
            let __object = &raw mut d;
            let _position: std___cpp2rust_deque_iterator_int__true_ = {
                let mut __v: std___cpp2rust_deque_iterator_int__true_ =
                    ZeroInitialization::zero_init();
                std___cpp2rust_deque_iterator_int__true_::constructor_3_1(
                    &raw mut __v,
                    LvalueRef::bind(temporary!(
                        __tmp_26 = std___cpp2rust_deque_iterator_int__false_::operator_add(
                            LvalueRef::bind(
                                &(*(temporary!(
                                    __tmp_27 = std_deque_int__std_allocator_int__::begin_19(
                                        LvalueRef::bind(&raw mut d),
                                    )
                                )))
                            ),
                            1_isize,
                        )
                    )),
                );
                __v
            };
            std_deque_int__std_allocator_int__::erase_59(LvalueRef::bind(__object), _position)
        }
    };
    pr_32(LvalueRef::bind(&d));
    libc::printf(
        c"%d %d\n".as_ptr() as *const libc::c_char,
        *((std_deque_int__std_allocator_int__::operator_index_37(
            LvalueRef::bind(&raw mut d),
            4_usize,
        ))
        .as_ptr() as *mut i32),
        {
            let _first: std___cpp2rust_deque_iterator_int__false_ =
                std_deque_int__std_allocator_int__::begin_19(LvalueRef::bind(&raw mut d));
            let _last: std___cpp2rust_deque_iterator_int__false_ =
                std_deque_int__std_allocator_int__::end_22(LvalueRef::bind(&raw mut d));
            accumulate_33(_first, _last, 0)
        },
    );
    {
        let mut i: std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__ =
            std_deque_int__std_allocator_int__::rbegin_25(LvalueRef::bind(&raw mut d));
        'loop_: while {
            temporary!(__tmp_28: std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__ = ZeroInitialization::zero_init());
            {
                let _a: *const std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__ = &i;
                temporary!(
                    __tmp_28 =
                        std_deque_int__std_allocator_int__::rend_28(LvalueRef::bind(&raw mut d),)
                );
                operator_ne_0(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_28))
            }
        } {
            'for_body: {
                libc:: printf ( c"%d " .as_ptr() as *const libc::c_char ,     * ((std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__ :: operator_deref ( LvalueRef::bind(&raw const i ) , ) ).as_ptr() as *mut i32 )     , ) ;
            }
            std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__::operator_inc_8(
                LvalueRef::bind(&raw mut i),
            );
        }
    }
    libc::printf(c"\n".as_ptr() as *const libc::c_char);
    object!(
        e,
        std_deque_int__std_allocator_int__::constructor_7(LvalueRef::bind(&d))
    );
    std_deque_int__std_allocator_int__::pop_front(LvalueRef::bind(&raw mut e));
    libc::printf(
        c"%d%d\n".as_ptr() as *const libc::c_char,
        ({
            let _a: *const std_deque_int__std_allocator_int__ = &e;
            operator_eq_30(LvalueRef::bind(_a), LvalueRef::bind(&d))
        }) as i32,
        ({
            let _a: *const std_deque_int__std_allocator_int__ = &e;
            operator_lt_31(LvalueRef::bind(_a), LvalueRef::bind(&d))
        }) as i32,
    );
    object!(v, CxxVector<i32>, |v| {
        temporary!(__tmp_29: std___cpp2rust_deque_iterator_int__false_ = ZeroInitialization::zero_init());
        temporary!(__tmp_30: std___cpp2rust_deque_iterator_int__false_ = ZeroInitialization::zero_init());
        {
            Constructor::construct(v, ());
            let mut __pos = (*(v)).end();
            CxxVector::<i32, CxxAllocator<i32>>::insert_iterators(
                (v).bind_lvalue(),
                ParameterObject::bind(&raw mut __pos),
                (temporary!(
                    __tmp_29 =
                        std_deque_int__std_allocator_int__::begin_19(LvalueRef::bind(&raw mut d),)
                ))
                .bind_parameter_object(),
                (temporary!(
                    __tmp_30 =
                        std_deque_int__std_allocator_int__::end_22(LvalueRef::bind(&raw mut d),)
                ))
                .bind_parameter_object(),
            );
        }
    });
    {
        temporary!(__tmp_31: std___cpp2rust_deque_iterator_int__false_ = ZeroInitialization::zero_init());
        temporary!(__tmp_32: std___cpp2rust_deque_iterator_int__false_ = ZeroInitialization::zero_init());
        libc::printf(
            c"%zu %d\n".as_ptr() as *const libc::c_char,
            (v).size(),
            ({
                temporary!(
                    __tmp_31 =
                        std_deque_int__std_allocator_int__::end_22(LvalueRef::bind(&raw mut d),)
                );
                temporary!(
                    __tmp_32 =
                        std_deque_int__std_allocator_int__::begin_19(LvalueRef::bind(&raw mut d),)
                );
                operator_sub_23(
                    LvalueRef::bind(&mut __tmp_31),
                    LvalueRef::bind(&mut __tmp_32),
                )
            }) as i32,
        )
    };
    assign!(e = RvalueRef(d));
    {
        let _first: std___cpp2rust_deque_iterator_int__false_ =
            std_deque_int__std_allocator_int__::begin_19(LvalueRef::bind(&raw mut e));
        let _last: std___cpp2rust_deque_iterator_int__false_ =
            std_deque_int__std_allocator_int__::end_22(LvalueRef::bind(&raw mut e));
        reverse_34(_first, _last)
    };
    pr_32(LvalueRef::bind(&e));
    object!(
        s,
        std_deque_std_basic_string_char___std_allocator_std_basic_string_char___,
        |s| {
            temporary!(__tmp_33: Vec<libc::c_char> = ZeroInitialization::zero_init());
            temporary!(__tmp_34: CxxAllocator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
            std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::constructor_4(
                s,
                3_usize,
                LvalueRef::bind(temporary!(
                    __tmp_33 = std::slice::from_raw_parts(
                        c"q".as_ptr(),
                        (0..).take_while(|&i| *(c"q".as_ptr()).add(i) != 0).count() + 1
                    )
                    .to_vec()
                )),
                LvalueRef::bind(temporary!(__tmp_34 = CxxAllocator::zero_init())),
            )
        }
    );
    std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::emplace_front_50_const_char__ref_arr2arr ( LvalueRef::bind(&raw mut s ) , & std::mem::transmute(*b"z\0") , ) ;
    std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::resize_35(
        LvalueRef::bind(&raw mut s),
        5_usize,
    );
    {
        let mut __begin1: std___cpp2rust_deque_iterator_std_basic_string_char___false_ =
            std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::begin_19(
                LvalueRef::bind(&raw mut s),
            );
        let mut __end1: std___cpp2rust_deque_iterator_std_basic_string_char___false_ =
            std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::end_22(
                LvalueRef::bind(&raw mut s),
            );
        'loop_: while {
            let _a: *const std___cpp2rust_deque_iterator_std_basic_string_char___false_ = &__begin1;
            operator_ne_25(LvalueRef::bind(_a), LvalueRef::bind(&__end1))
        } {
            'for_body: {
                let x : *mut Vec<libc::c_char> = & mut ( * ((std___cpp2rust_deque_iterator_std_basic_string_char___false_ :: operator_deref ( LvalueRef::bind(&raw const __begin1 ) , ) ).as_ptr() as *mut Vec<libc::c_char> ) ) ;
                libc::printf(c"[%s]".as_ptr() as *const libc::c_char, (*x).as_ptr());
            }
            std___cpp2rust_deque_iterator_std_basic_string_char___false_::operator_inc_7(
                LvalueRef::bind(&raw mut __begin1),
            );
        }
    }
    object!(it, std___cpp2rust_deque_iterator_int__false_, |it| {
        temporary!(__tmp_36: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_37: std___cpp2rust_deque_iterator_int__false_ = ZeroInitialization::zero_init());
        temporary!(__tmp_38: std___cpp2rust_deque_iterator_int__false_ = ZeroInitialization::zero_init());
        match (temporary!(__tmp_36 = 99) as *const i32,) {
            (__tmp_35,) => {
                let __it = (temporary!(
                    __tmp_37 =
                        std_deque_int__std_allocator_int__::begin_19(LvalueRef::bind(&raw mut e),)
                ))
                .bind_parameter_object()
                .as_ptr();
                let __last = (temporary!(
                    __tmp_38 =
                        std_deque_int__std_allocator_int__::end_22(LvalueRef::bind(&raw mut e),)
                ))
                .bind_parameter_object()
                .as_ptr();
                while NotEqualComparable::is_not_equal(
                    __it.bind_lvalue_const(),
                    __last.bind_lvalue_const(),
                ) && !Cpp17EqualityComparable::is_equal(
                    Indirection::indirection(__it.bind_lvalue_const()),
                    (&(*__tmp_35)).bind_lvalue_const(),
                ) {
                    PrefixIncrement::prefix_increment(__it.bind_lvalue());
                }
                Constructor::construct(it, (__it.bind_rvalue(),));
            }
        }
    });
    {
        temporary!(__tmp_39: std___cpp2rust_deque_iterator_int__false_ = ZeroInitialization::zero_init());
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            ({
                let _a: *const std___cpp2rust_deque_iterator_int__false_ = &it;
                temporary!(
                    __tmp_39 =
                        std_deque_int__std_allocator_int__::begin_19(LvalueRef::bind(&raw mut e),)
                );
                operator_sub_23(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_39))
            }) as i32,
        )
    };
    {
        temporary!(__tmp_40: FnPtr<fn(i32 ,) -> i32 > = ZeroInitialization::zero_init());
        temporary!(__tmp_41: i32 = ZeroInitialization::zero_init());
        libc::printf(c"%d\n".as_ptr() as *const libc::c_char, {
            temporary!(
                __tmp_40 = FnPtr::<fn(i32) -> i32>::new(|mut a: i32| -> i32 {
                    unsafe {
                        return (a) * (2);
                    }
                })
            );
            temporary!(__tmp_41 = 4);
            invoke_35(
                RvalueRef::bind(&mut __tmp_40),
                RvalueRef::bind(&mut __tmp_41),
            )
        })
    };
    return 0;
}
pub unsafe fn invoke_35(f: RvalueRef<FnPtr<fn(i32) -> i32>>, args: RvalueRef<i32>) -> i32 {
    let f = f.as_ptr() as *mut FnPtr<fn(i32) -> i32>;
    let args = args.as_ptr() as *mut i32;
    return __invoke_2(RvalueRef::bind(f), RvalueRef::bind(args));
}
pub unsafe fn iter_swap_36(
    mut a: std___cpp2rust_deque_iterator_int__false_,
    mut b: std___cpp2rust_deque_iterator_int__false_,
) {
    swap(
        ((std___cpp2rust_deque_iterator_int__false_::operator_deref(LvalueRef::bind(&raw const a)))
            .as_ptr() as *mut i32)
            .bind_lvalue(),
        ((std___cpp2rust_deque_iterator_int__false_::operator_deref(LvalueRef::bind(&raw const b)))
            .as_ptr() as *mut i32)
            .bind_lvalue(),
    );
}
pub unsafe fn reverse_34(
    mut first: std___cpp2rust_deque_iterator_int__false_,
    mut last: std___cpp2rust_deque_iterator_int__false_,
) {
    'loop_: while {
        let _a: *const std___cpp2rust_deque_iterator_int__false_ = &first;
        operator_ne_1(LvalueRef::bind(_a), LvalueRef::bind(&last))
    } {
        std___cpp2rust_deque_iterator_int__false_::operator_dec_9(LvalueRef::bind(&raw mut last));
        if {
            let _a: *const std___cpp2rust_deque_iterator_int__false_ = &first;
            operator_eq_24(LvalueRef::bind(_a), LvalueRef::bind(&last))
        } {
            return;
        }
        iter_swap_36(first, last);
        std___cpp2rust_deque_iterator_int__false_::operator_inc_7(LvalueRef::bind(&raw mut first));
    }
}
pub unsafe fn accumulate_33(
    mut first: std___cpp2rust_deque_iterator_int__false_,
    mut last: std___cpp2rust_deque_iterator_int__false_,
    mut init: i32,
) -> i32 {
    'loop_: while {
        let _a: *const std___cpp2rust_deque_iterator_int__false_ = &first;
        operator_ne_1(LvalueRef::bind(_a), LvalueRef::bind(&last))
    } {
        'for_body: {
            init = (init)
                + (*((std___cpp2rust_deque_iterator_int__false_::operator_deref(LvalueRef::bind(
                    &raw const first,
                )))
                .as_ptr() as *mut i32));
        }
        std___cpp2rust_deque_iterator_int__false_::operator_inc_7(LvalueRef::bind(&raw mut first));
    }
    return init;
}
pub unsafe fn allocator_allocate_37(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut i32 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<i32>;
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_38(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub unsafe fn allocator_construct_39(
    _a0: LvalueRef<CxxAllocator<i32>>,
    mut object: *mut i32,
    args: LvalueRef<i32>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
    let args = args.as_ptr() as *mut i32;
    {
        let __p: *mut i32 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_40(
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
pub unsafe fn allocator_destroy_41(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
}
impl AdditionAssignment<isize, LvalueRef<Self>, LvalueRef<Const<isize>>>
    for std___cpp2rust_deque_iterator_int__false_
{
    type AdditionAssignmentResult = LvalueRef<Self>;
    unsafe fn addition_assignment(
        a: LvalueRef<Self>,
        b: LvalueRef<Const<isize>>,
    ) -> LvalueRef<Self> {
        let a = a.as_ptr() as *mut Self;
        let b = b.as_ptr() as *const isize;
        LvalueRef::bind(
            &mut (*((Self::operator_add_assign(LvalueRef::bind(&raw mut (*a)), (*b) as isize))
                .as_ptr() as *mut Self)),
        )
    }
}
impl SubtractionAssignment<isize, LvalueRef<Self>, LvalueRef<Const<isize>>>
    for std___cpp2rust_deque_iterator_int__false_
{
    type SubtractionAssignmentResult = LvalueRef<Self>;
    unsafe fn subtraction_assignment(
        a: LvalueRef<Self>,
        b: LvalueRef<Const<isize>>,
    ) -> LvalueRef<Self> {
        let a = a.as_ptr() as *mut Self;
        let b = b.as_ptr() as *const isize;
        LvalueRef::bind(
            &mut (*((Self::operator_sub_assign(LvalueRef::bind(&raw mut (*a)), (*b) as isize))
                .as_ptr() as *mut Self)),
        )
    }
}
impl Addition<isize, LvalueRef<Const<Self>>, LvalueRef<Const<isize>>>
    for std___cpp2rust_deque_iterator_int__false_
{
    type AdditionResult = Self;
    unsafe fn addition(__return: *mut Self, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<isize>>) {
        let a = a.as_ptr() as *const Self;
        let b = b.as_ptr() as *const isize;
        __return.write(Self::operator_add(
            LvalueRef::bind(&raw const (*a)),
            (*b) as isize,
        ));
    }
}
impl Subtraction<isize, LvalueRef<Const<Self>>, LvalueRef<Const<isize>>>
    for std___cpp2rust_deque_iterator_int__false_
{
    type SubtractionResult = Self;
    unsafe fn subtraction(
        __return: *mut Self,
        a: LvalueRef<Const<Self>>,
        b: LvalueRef<Const<isize>>,
    ) {
        let a = a.as_ptr() as *const Self;
        let b = b.as_ptr() as *const isize;
        __return.write(Self::operator_sub(
            LvalueRef::bind(&raw const (*a)),
            (*b) as isize,
        ));
    }
}
impl Subtraction<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std___cpp2rust_deque_iterator_int__false_
{
    type SubtractionResult = isize;
    unsafe fn subtraction(
        __return: *mut isize,
        a: LvalueRef<Const<Self>>,
        b: LvalueRef<Const<Self>>,
    ) {
        let a = a.as_ptr() as *const Self;
        let b = b.as_ptr() as *const Self;
        __return.write({
            let _a: *const Self = a;
            operator_sub_23(LvalueRef::bind(_a), LvalueRef::bind(b))
        });
    }
}
impl Subscripting<isize, LvalueRef<Const<Self>>, LvalueRef<Const<isize>>>
    for std___cpp2rust_deque_iterator_int__false_
{
    type SubscriptingResult = LvalueRef<i32>;
    unsafe fn subscripting(
        a: LvalueRef<Const<Self>>,
        b: LvalueRef<Const<isize>>,
    ) -> LvalueRef<i32> {
        let a = a.as_ptr() as *const Self;
        let b = b.as_ptr() as *const isize;
        LvalueRef::bind(
            &mut (*((Self::operator_index(LvalueRef::bind(&raw const (*a)), (*b) as isize)).as_ptr()
                as *mut i32)),
        )
    }
}
impl PrefixDecrement<LvalueRef<Self>> for std___cpp2rust_deque_iterator_int__false_ {
    type PrefixDecrementResult = LvalueRef<Self>;
    unsafe fn prefix_decrement(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_ptr() as *mut Self;
        LvalueRef::bind(
            &mut (*((Self::operator_dec_9(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixDecrement<LvalueRef<Self>> for std___cpp2rust_deque_iterator_int__false_ {
    type PostfixDecrementResult = Self;
    unsafe fn postfix_decrement(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_dec_10(
            LvalueRef::bind(&raw mut (*a)),
            0,
        ));
    }
}
impl Swappable for std___cpp2rust_deque_iterator_int__false_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std___cpp2rust_deque_iterator_int__false_ {
    type IndirectionResult = LvalueRef<i32>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let a = a.as_ptr() as *const Self;
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr() as *mut i32)),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_deque_iterator_int__false_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_ptr() as *mut Self;
        LvalueRef::bind(
            &mut (*((Self::operator_inc_7(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_deque_iterator_int__false_ {
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_8(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std___cpp2rust_deque_iterator_int__false_
{
    type Result = bool;
    unsafe fn less(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.as_ptr() as *const Self;
        let b = b.as_ptr() as *const Self;
        __return.write({
            let _a: *const Self = a;
            operator_lt_26(LvalueRef::bind(_a), LvalueRef::bind(b))
        });
    }
}
impl GreaterThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std___cpp2rust_deque_iterator_int__false_
{
    type GreaterResult = bool;
    unsafe fn greater(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.as_ptr() as *const Self;
        let b = b.as_ptr() as *const Self;
        __return.write({
            let _a: *const Self = a;
            operator_gt_27(LvalueRef::bind(_a), LvalueRef::bind(b))
        });
    }
}
impl LessEqualComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std___cpp2rust_deque_iterator_int__false_
{
    type LessEqualResult = bool;
    unsafe fn less_equal(
        __return: *mut bool,
        a: LvalueRef<Const<Self>>,
        b: LvalueRef<Const<Self>>,
    ) {
        let a = a.as_ptr() as *const Self;
        let b = b.as_ptr() as *const Self;
        __return.write({
            let _a: *const Self = a;
            operator_le_28(LvalueRef::bind(_a), LvalueRef::bind(b))
        });
    }
}
impl GreaterEqualComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std___cpp2rust_deque_iterator_int__false_
{
    type GreaterEqualResult = bool;
    unsafe fn greater_equal(
        __return: *mut bool,
        a: LvalueRef<Const<Self>>,
        b: LvalueRef<Const<Self>>,
    ) {
        let a = a.as_ptr() as *const Self;
        let b = b.as_ptr() as *const Self;
        __return.write({
            let _a: *const Self = a;
            operator_ge_29(LvalueRef::bind(_a), LvalueRef::bind(b))
        });
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std___cpp2rust_deque_iterator_int__false_ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Cpp17EqualityComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std___cpp2rust_deque_iterator_int__false_
{
    type EqualResult = bool;
    unsafe fn equal(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.as_ptr() as *const Self;
        let b = b.as_ptr() as *const Self;
        __return.write({
            let _a: *const Self = a;
            operator_eq_24(LvalueRef::bind(_a), LvalueRef::bind(b))
        });
    }
}
impl NotEqualComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std___cpp2rust_deque_iterator_int__false_
{
    type NotEqualResult = bool;
    unsafe fn not_equal(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.as_ptr() as *const Self;
        let b = b.as_ptr() as *const Self;
        __return.write({
            let _a: *const Self = a;
            operator_ne_1(LvalueRef::bind(_a), LvalueRef::bind(b))
        });
    }
}
impl Constructor<()> for std___cpp2rust_deque_iterator_int__false_ {
    unsafe fn construct(__return: *mut Self, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_deque_iterator_int__false_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl CopyAssignable for std_deque_int__std_allocator_int__ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_deque_int__std_allocator_int__::copy_assign is never defined")
    }
}
impl CopyAssignable for std_deque_std_basic_string_char___std_allocator_std_basic_string_char___ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::copy_assign is never defined"
        )
    }
}
impl MoveAssignable for std_deque_std_basic_string_char___std_allocator_std_basic_string_char___ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::move_assign is never defined"
        )
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
