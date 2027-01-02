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
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_Pair__false__ {
    base_: std___cpp2rust_deque_iterator_Pair__false_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_Pair__false__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_Pair__false__ {
    type DifferenceType = isize;
    type ValueType = Pair;
    type Pointer = *mut Pair;
    type Reference = LvalueRef<Pair>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_Pair__true__ {
    base_: std___cpp2rust_deque_iterator_Pair__true_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_Pair__true__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_Pair__true__ {
    type DifferenceType = isize;
    type ValueType = Pair;
    type Pointer = *const Pair;
    type Reference = LvalueRef<Const<Pair>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_Owner__false__ {
    base_: std___cpp2rust_deque_iterator_Owner__false_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_Owner__false__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_Owner__false__ {
    type DifferenceType = isize;
    type ValueType = Owner;
    type Pointer = *mut Owner;
    type Reference = LvalueRef<Owner>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_Owner__true__ {
    base_: std___cpp2rust_deque_iterator_Owner__true_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_Owner__true__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_Owner__true__ {
    type DifferenceType = isize;
    type ValueType = Owner;
    type Pointer = *const Owner;
    type Reference = LvalueRef<Const<Owner>>;
    type IteratorCategory = RandomAccessIteratorTag;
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
pub unsafe fn __cpp2rust_new_node_0(
    allocator: LvalueRef<Const<CxxAllocator<Pair>>>,
    args_1: RvalueRef<i32>,
    args_2: RvalueRef<i32>,
) -> *mut Pair {
    let allocator = allocator.as_ptr() as *const CxxAllocator<Pair>;
    let args_1 = args_1.as_ptr() as *mut i32;
    let args_2 = args_2.as_ptr() as *mut i32;
    {
        return {
            let __p: *mut Pair = Box::leak(Box::new(<Pair>::zero_init()));
            Pair::constructor_3(__p, *args_1, *args_2);
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_1(allocator: LvalueRef<Const<CxxAllocator<Pair>>>) -> *mut Pair {
    let allocator = allocator.as_ptr() as *const CxxAllocator<Pair>;
    {
        return Box::leak(Box::<Pair>::new(<Pair>::default())) as *mut Pair;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_2(
    allocator: LvalueRef<Const<CxxAllocator<Pair>>>,
    args: LvalueRef<Pair>,
) -> *mut Pair {
    let allocator = allocator.as_ptr() as *const CxxAllocator<Pair>;
    let args = args.as_ptr() as *mut Pair;
    {
        return Box::leak(Box::new(*args)) as *mut Pair;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_3(
    allocator: LvalueRef<Const<CxxAllocator<Owner>>>,
    args: RvalueRef<Owner>,
) -> *mut Owner {
    let allocator = allocator.as_ptr() as *const CxxAllocator<Owner>;
    let args = args.as_ptr() as *mut Owner;
    {
        return {
            let __p: *mut Owner = Box::leak(Box::new(<Owner>::zero_init()));
            Owner::constructor_3(__p, RvalueRef::bind(args));
            __p
        };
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
pub unsafe fn __cpp2rust_new_element_5(
    allocator: LvalueRef<Const<CxxAllocator<Pair>>>,
    args_1: RvalueRef<i32>,
    args_2: RvalueRef<i32>,
) -> *mut Pair {
    let allocator = allocator.as_ptr() as *const CxxAllocator<Pair>;
    let args_1 = args_1.as_ptr() as *mut i32;
    let args_2 = args_2.as_ptr() as *mut i32;
    {
        return {
            let _args_1: *mut i32 = args_1;
            let _args_2: *mut i32 = args_2;
            __cpp2rust_new_node_0(
                LvalueRef::bind(allocator),
                RvalueRef::bind(_args_1),
                RvalueRef::bind(_args_2),
            )
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_element_6(
    allocator: LvalueRef<Const<CxxAllocator<Pair>>>,
) -> *mut Pair {
    let allocator = allocator.as_ptr() as *const CxxAllocator<Pair>;
    {
        return __cpp2rust_new_node_1(LvalueRef::bind(allocator));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_element_7(
    allocator: LvalueRef<Const<CxxAllocator<Pair>>>,
    args: LvalueRef<Pair>,
) -> *mut Pair {
    let allocator = allocator.as_ptr() as *const CxxAllocator<Pair>;
    let args = args.as_ptr() as *mut Pair;
    {
        return __cpp2rust_new_node_2(LvalueRef::bind(allocator), LvalueRef::bind(args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_element_8(
    allocator: LvalueRef<Const<CxxAllocator<Owner>>>,
    args: RvalueRef<Owner>,
) -> *mut Owner {
    let allocator = allocator.as_ptr() as *const CxxAllocator<Owner>;
    let args = args.as_ptr() as *mut Owner;
    {
        return __cpp2rust_new_node_3(LvalueRef::bind(allocator), RvalueRef::bind(args));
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
pub unsafe fn __cpp2rust_delete_10(
    allocator: LvalueRef<Const<CxxAllocator<Pair>>>,
    mut object: *mut Pair,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<Pair>;
    {
        {
            let __p = object;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_delete_11(
    allocator: LvalueRef<Const<CxxAllocator<Owner>>>,
    mut object: *mut Owner,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<Owner>;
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
pub unsafe fn __cpp2rust_delete_12(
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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_deque_iterator_Pair__false_ {
    pub __slots_: *mut *mut Pair,
    pub __mask_: usize,
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_Pair__false_ {}
impl IteratorTraits for std___cpp2rust_deque_iterator_Pair__false_ {
    type DifferenceType = isize;
    type ValueType = Pair;
    type Pointer = *mut Pair;
    type Reference = LvalueRef<Pair>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_deque_iterator_Pair__true_ {
    pub __slots_: *mut *mut Pair,
    pub __mask_: usize,
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_Pair__true_ {}
impl IteratorTraits for std___cpp2rust_deque_iterator_Pair__true_ {
    type DifferenceType = isize;
    type ValueType = Pair;
    type Pointer = *const Pair;
    type Reference = LvalueRef<Const<Pair>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_deque_iterator_Owner__false_ {
    pub __slots_: *mut *mut Owner,
    pub __mask_: usize,
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_Owner__false_ {}
impl IteratorTraits for std___cpp2rust_deque_iterator_Owner__false_ {
    type DifferenceType = isize;
    type ValueType = Owner;
    type Pointer = *mut Owner;
    type Reference = LvalueRef<Owner>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_deque_iterator_Owner__true_ {
    pub __slots_: *mut *mut Owner,
    pub __mask_: usize,
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_Owner__true_ {}
impl IteratorTraits for std___cpp2rust_deque_iterator_Owner__true_ {
    type DifferenceType = isize;
    type ValueType = Owner;
    type Pointer = *const Owner;
    type Reference = LvalueRef<Const<Owner>>;
    type IteratorCategory = RandomAccessIteratorTag;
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
impl std___cpp2rust_deque_iterator_int__true_ {}
impl IteratorTraits for std___cpp2rust_deque_iterator_int__true_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *const i32;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_deque_Pair__std_allocator_Pair__ {
    slots_: *mut *mut Pair,
    capacity_: usize,
    first_: usize,
    size_: usize,
    allocator_: CxxAllocator<Pair>,
}
impl std_deque_Pair__std_allocator_Pair__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).slots_).write(std::ptr::null_mut());
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).first_).write(0_usize);
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).allocator_).write(CxxAllocator::zero_init());
    }
    pub unsafe fn operator_index_37(this: LvalueRef<Self>, mut i: usize) -> LvalueRef<Pair> {
        let this = this.as_ptr() as *mut std_deque_Pair__std_allocator_Pair__;
        return LvalueRef::bind(
            &mut (*(*(*this).slots_.offset(
                ((((*this).first_).wrapping_add(i)) & (((*this).capacity_).wrapping_sub(1_usize)))
                    as isize,
            ))),
        );
    }
    pub unsafe fn front_41(this: LvalueRef<Self>) -> LvalueRef<Pair> {
        let this = this.as_ptr() as *mut std_deque_Pair__std_allocator_Pair__;
        return LvalueRef::bind(
            &mut (*((std_deque_Pair__std_allocator_Pair__::operator_index_37(
                LvalueRef::bind(&raw mut (*this)),
                0_usize,
            ))
            .as_ptr() as *mut Pair)),
        );
    }
    pub unsafe fn back_43(this: LvalueRef<Self>) -> LvalueRef<Pair> {
        let this = this.as_ptr() as *mut std_deque_Pair__std_allocator_Pair__;
        return LvalueRef::bind(
            &mut (*(({
                let _i: usize = ((*this).size_).wrapping_sub(1_usize);
                std_deque_Pair__std_allocator_Pair__::operator_index_37(
                    LvalueRef::bind(&raw mut (*this)),
                    _i,
                )
            })
            .as_ptr() as *mut Pair)),
        );
    }
    pub unsafe fn pop_front(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_deque_Pair__std_allocator_Pair__;
        {
            let _value: *mut Pair = *(*this)
                .slots_
                .offset((((*this).first_) & (((*this).capacity_).wrapping_sub(1_usize))) as isize);
            std_deque_Pair__std_allocator_Pair__::__delete(LvalueRef::bind(this), _value)
        };
        (*this).first_.prefix_inc();
        (*this).size_.prefix_dec();
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_deque_Pair__std_allocator_Pair__;
        'loop_: while ((*this).size_) > (0_usize) {
            std_deque_Pair__std_allocator_Pair__::pop_front(LvalueRef::bind(this));
        }
    }
    unsafe fn __delete(this: LvalueRef<Self>, mut value: *mut Pair) {
        let this = this.as_ptr() as *mut std_deque_Pair__std_allocator_Pair__;
        __cpp2rust_delete_10(LvalueRef::bind(&(*this).allocator_), value);
    }
    unsafe fn __reserve_one(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_deque_Pair__std_allocator_Pair__;
        if ((*this).size_) < ((*this).capacity_) {
            return;
        }
        let mut capacity: usize = if ((*this).capacity_) == (0_usize) {
            8_usize
        } else {
            ((*this).capacity_).wrapping_mul(2_usize)
        };
        let mut slots: *mut *mut Pair = Box::leak(
            (0..capacity)
                .map(|_| std::ptr::null_mut())
                .collect::<Box<[*mut Pair]>>(),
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
                        / ::std::mem::size_of::<*mut Pair>(),
                )))
            }
        };
        (*this).slots_ = slots;
        (*this).capacity_ = capacity;
        (*this).first_ = 0_usize;
    }
    unsafe fn __link_back(this: LvalueRef<Self>, mut value: *mut Pair) {
        let this = this.as_ptr() as *mut std_deque_Pair__std_allocator_Pair__;
        std_deque_Pair__std_allocator_Pair__::__reserve_one(LvalueRef::bind(this));
        (*(*this).slots_.offset(
            ((((*this).first_).wrapping_add((*this).size_))
                & (((*this).capacity_).wrapping_sub(1_usize))) as isize,
        )) = value;
        (*this).size_.prefix_inc();
    }
    pub unsafe fn emplace_back_47_int_int(
        this: LvalueRef<Self>,
        args_0: RvalueRef<i32>,
        args_1: RvalueRef<i32>,
    ) -> LvalueRef<Pair> {
        let this = this.as_ptr() as *mut std_deque_Pair__std_allocator_Pair__;
        let args_0 = args_0.as_ptr() as *mut i32;
        let args_1 = args_1.as_ptr() as *mut i32;
        {
            let __object = this;
            let _value: *mut Pair = {
                let _args_0: *mut i32 = args_0;
                let _args_1: *mut i32 = args_1;
                std_deque_Pair__std_allocator_Pair__::__new_63_int_int(
                    LvalueRef::bind(this),
                    RvalueRef::bind(_args_0),
                    RvalueRef::bind(_args_1),
                )
            };
            std_deque_Pair__std_allocator_Pair__::__link_back(LvalueRef::bind(__object), _value)
        };
        return LvalueRef::bind(
            (std_deque_Pair__std_allocator_Pair__::back_43(LvalueRef::bind(this))).as_ptr()
                as *mut Pair,
        );
    }
    pub unsafe fn emplace_back_47(this: LvalueRef<Self>) -> LvalueRef<Pair> {
        let this = this.as_ptr() as *mut std_deque_Pair__std_allocator_Pair__;
        {
            let __object = this;
            let _value: *mut Pair =
                std_deque_Pair__std_allocator_Pair__::__new_63(LvalueRef::bind(this));
            std_deque_Pair__std_allocator_Pair__::__link_back(LvalueRef::bind(__object), _value)
        };
        return LvalueRef::bind(
            (std_deque_Pair__std_allocator_Pair__::back_43(LvalueRef::bind(this))).as_ptr()
                as *mut Pair,
        );
    }
    pub unsafe fn emplace_back_47_struct_Pair_ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Pair>,
    ) -> LvalueRef<Pair> {
        let this = this.as_ptr() as *mut std_deque_Pair__std_allocator_Pair__;
        let args = args.as_ptr() as *mut Pair;
        {
            let __object = this;
            let _value: *mut Pair = std_deque_Pair__std_allocator_Pair__::__new_63_struct_Pair_ref(
                LvalueRef::bind(this),
                LvalueRef::bind(args),
            );
            std_deque_Pair__std_allocator_Pair__::__link_back(LvalueRef::bind(__object), _value)
        };
        return LvalueRef::bind(
            (std_deque_Pair__std_allocator_Pair__::back_43(LvalueRef::bind(this))).as_ptr()
                as *mut Pair,
        );
    }
    unsafe fn __new_63_int_int(
        this: LvalueRef<Self>,
        args_0: RvalueRef<i32>,
        args_1: RvalueRef<i32>,
    ) -> *mut Pair {
        let this = this.as_ptr() as *mut std_deque_Pair__std_allocator_Pair__;
        let args_0 = args_0.as_ptr() as *mut i32;
        let args_1 = args_1.as_ptr() as *mut i32;
        return {
            let _args_1: *mut i32 = args_0;
            let _args_2: *mut i32 = args_1;
            __cpp2rust_new_element_5(
                LvalueRef::bind(&(*this).allocator_),
                RvalueRef::bind(_args_1),
                RvalueRef::bind(_args_2),
            )
        };
    }
    unsafe fn __new_63(this: LvalueRef<Self>) -> *mut Pair {
        let this = this.as_ptr() as *mut std_deque_Pair__std_allocator_Pair__;
        return __cpp2rust_new_element_6(LvalueRef::bind(&(*this).allocator_));
    }
    unsafe fn __new_63_struct_Pair_ref(this: LvalueRef<Self>, args: LvalueRef<Pair>) -> *mut Pair {
        let this = this.as_ptr() as *mut std_deque_Pair__std_allocator_Pair__;
        let args = args.as_ptr() as *mut Pair;
        return __cpp2rust_new_element_7(
            LvalueRef::bind(&(*this).allocator_),
            LvalueRef::bind(args),
        );
    }
}
impl Destructible for std_deque_Pair__std_allocator_Pair__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_deque_Pair__std_allocator_Pair__;
        std_deque_Pair__std_allocator_Pair__::clear(LvalueRef::bind(this));
        {
            let __p = (*this).slots_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<*mut Pair>(),
                )))
            }
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_deque_Owner__std_allocator_Owner__ {
    slots_: *mut *mut Owner,
    capacity_: usize,
    first_: usize,
    size_: usize,
    allocator_: CxxAllocator<Owner>,
}
impl std_deque_Owner__std_allocator_Owner__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).slots_).write(std::ptr::null_mut());
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).first_).write(0_usize);
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).allocator_).write(CxxAllocator::zero_init());
    }
    pub unsafe fn operator_index_37(this: LvalueRef<Self>, mut i: usize) -> LvalueRef<Owner> {
        let this = this.as_ptr() as *mut std_deque_Owner__std_allocator_Owner__;
        return LvalueRef::bind(
            &mut (*(*(*this).slots_.offset(
                ((((*this).first_).wrapping_add(i)) & (((*this).capacity_).wrapping_sub(1_usize)))
                    as isize,
            ))),
        );
    }
    pub unsafe fn front_41(this: LvalueRef<Self>) -> LvalueRef<Owner> {
        let this = this.as_ptr() as *mut std_deque_Owner__std_allocator_Owner__;
        return LvalueRef::bind(
            &mut (*((std_deque_Owner__std_allocator_Owner__::operator_index_37(
                LvalueRef::bind(&raw mut (*this)),
                0_usize,
            ))
            .as_ptr() as *mut Owner)),
        );
    }
    pub unsafe fn back_43(this: LvalueRef<Self>) -> LvalueRef<Owner> {
        let this = this.as_ptr() as *mut std_deque_Owner__std_allocator_Owner__;
        return LvalueRef::bind(
            &mut (*(({
                let _i: usize = ((*this).size_).wrapping_sub(1_usize);
                std_deque_Owner__std_allocator_Owner__::operator_index_37(
                    LvalueRef::bind(&raw mut (*this)),
                    _i,
                )
            })
            .as_ptr() as *mut Owner)),
        );
    }
    pub unsafe fn pop_front(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_deque_Owner__std_allocator_Owner__;
        {
            let _value: *mut Owner = *(*this)
                .slots_
                .offset((((*this).first_) & (((*this).capacity_).wrapping_sub(1_usize))) as isize);
            std_deque_Owner__std_allocator_Owner__::__delete(LvalueRef::bind(this), _value)
        };
        (*this).first_.prefix_inc();
        (*this).size_.prefix_dec();
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_deque_Owner__std_allocator_Owner__;
        'loop_: while ((*this).size_) > (0_usize) {
            std_deque_Owner__std_allocator_Owner__::pop_front(LvalueRef::bind(this));
        }
    }
    unsafe fn __delete(this: LvalueRef<Self>, mut value: *mut Owner) {
        let this = this.as_ptr() as *mut std_deque_Owner__std_allocator_Owner__;
        __cpp2rust_delete_11(LvalueRef::bind(&(*this).allocator_), value);
    }
    unsafe fn __reserve_one(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_deque_Owner__std_allocator_Owner__;
        if ((*this).size_) < ((*this).capacity_) {
            return;
        }
        let mut capacity: usize = if ((*this).capacity_) == (0_usize) {
            8_usize
        } else {
            ((*this).capacity_).wrapping_mul(2_usize)
        };
        let mut slots: *mut *mut Owner = Box::leak(
            (0..capacity)
                .map(|_| std::ptr::null_mut())
                .collect::<Box<[*mut Owner]>>(),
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
                        / ::std::mem::size_of::<*mut Owner>(),
                )))
            }
        };
        (*this).slots_ = slots;
        (*this).capacity_ = capacity;
        (*this).first_ = 0_usize;
    }
    unsafe fn __link_back(this: LvalueRef<Self>, mut value: *mut Owner) {
        let this = this.as_ptr() as *mut std_deque_Owner__std_allocator_Owner__;
        std_deque_Owner__std_allocator_Owner__::__reserve_one(LvalueRef::bind(this));
        (*(*this).slots_.offset(
            ((((*this).first_).wrapping_add((*this).size_))
                & (((*this).capacity_).wrapping_sub(1_usize))) as isize,
        )) = value;
        (*this).size_.prefix_inc();
    }
    pub unsafe fn emplace_back_47_struct_Owner(
        this: LvalueRef<Self>,
        args: RvalueRef<Owner>,
    ) -> LvalueRef<Owner> {
        let this = this.as_ptr() as *mut std_deque_Owner__std_allocator_Owner__;
        let args = args.as_ptr() as *mut Owner;
        {
            let __object = this;
            let _value: *mut Owner = std_deque_Owner__std_allocator_Owner__::__new_63_struct_Owner(
                LvalueRef::bind(this),
                RvalueRef::bind(args),
            );
            std_deque_Owner__std_allocator_Owner__::__link_back(LvalueRef::bind(__object), _value)
        };
        return LvalueRef::bind(
            (std_deque_Owner__std_allocator_Owner__::back_43(LvalueRef::bind(this))).as_ptr()
                as *mut Owner,
        );
    }
    unsafe fn __new_63_struct_Owner(this: LvalueRef<Self>, args: RvalueRef<Owner>) -> *mut Owner {
        let this = this.as_ptr() as *mut std_deque_Owner__std_allocator_Owner__;
        let args = args.as_ptr() as *mut Owner;
        return __cpp2rust_new_element_8(
            LvalueRef::bind(&(*this).allocator_),
            RvalueRef::bind(args),
        );
    }
}
impl Destructible for std_deque_Owner__std_allocator_Owner__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_deque_Owner__std_allocator_Owner__;
        std_deque_Owner__std_allocator_Owner__::clear(LvalueRef::bind(this));
        {
            let __p = (*this).slots_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(::std::slice::from_raw_parts_mut(
                    __p,
                    libcc2rs::malloc_usable_size(__p as *mut ::libc::c_void)
                        / ::std::mem::size_of::<*mut Owner>(),
                )))
            }
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
    }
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
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).slots_).write(std::ptr::null_mut());
        (&raw mut (*this).capacity_).write(0_usize);
        (&raw mut (*this).first_).write(0_usize);
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).allocator_).write(CxxAllocator::zero_init());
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
    pub unsafe fn back_43(this: LvalueRef<Self>) -> LvalueRef<i32> {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        return LvalueRef::bind(
            &mut (*(({
                let _i: usize = ((*this).size_).wrapping_sub(1_usize);
                std_deque_int__std_allocator_int__::operator_index_37(
                    LvalueRef::bind(&raw mut (*this)),
                    _i,
                )
            })
            .as_ptr() as *mut i32)),
        );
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
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        'loop_: while ((*this).size_) > (0_usize) {
            std_deque_int__std_allocator_int__::pop_front(LvalueRef::bind(this));
        }
    }
    unsafe fn __delete(this: LvalueRef<Self>, mut value: *mut i32) {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        __cpp2rust_delete_12(LvalueRef::bind(&(*this).allocator_), value);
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
    pub unsafe fn emplace_back_47_int(
        this: LvalueRef<Self>,
        args: RvalueRef<i32>,
    ) -> LvalueRef<i32> {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        let args = args.as_ptr() as *mut i32;
        {
            let __object = this;
            let _value: *mut i32 = std_deque_int__std_allocator_int__::__new_63_int(
                LvalueRef::bind(this),
                RvalueRef::bind(args),
            );
            std_deque_int__std_allocator_int__::__link_back(LvalueRef::bind(__object), _value)
        };
        return LvalueRef::bind(
            (std_deque_int__std_allocator_int__::back_43(LvalueRef::bind(this))).as_ptr()
                as *mut i32,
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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_int_ {
    __empty: EmptyObject,
}
impl std_default_delete_int_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut i32) {
        let this = this.as_ptr() as *const std_default_delete_int_;
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((::std::mem::size_of::<i32>()) > (0_usize), "sizeof(T) > 0");;
        {
            let __p = p;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_default_delete_FromArray_ {
    __empty: EmptyObject,
}
impl std_default_delete_FromArray_ {
    pub unsafe fn operator_call(this: LvalueRef<Const<Self>>, mut p: *mut FromArray) {
        let this = this.as_ptr() as *const std_default_delete_FromArray_;
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(
            (::std::mem::size_of::<FromArray>()) > (0_usize),
            "sizeof(T) > 0"
        );;
        {
            let __p = p;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
impl std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub unsafe fn constructor_4_1(
        this: *mut Self,
        mut p: *mut i32,
        _a1: LvalueRef<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>,
        mut _a2: TrueType,
    ) {
        let _a1 =
            _a1.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_;
        (&raw mut (*this).pointer_).write(p);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub pointer_: *mut i32,
}
impl std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut i32) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut i32) {
        let this =
            this.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_;
        let mut deleter: std_default_delete_int_ = <std_default_delete_int_>::default();
        std_default_delete_int_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
    pub unsafe fn __reset(this: LvalueRef<Self>, mut p: *mut i32) {
        let this =
            this.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_;
        let mut old: *mut i32 = (*this).pointer_;
        (*this).pointer_ = p;
        if !((old).is_null()) {
            std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__destroy(
                LvalueRef::bind(this),
                old,
            );
        }
    }
    pub unsafe fn __assign_8_int_ptr_struct_std_default_delete_int__1(
        this: LvalueRef<Self>,
        mut p: *mut i32,
        _a1: LvalueRef<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>,
    ) {
        let this =
            this.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_;
        let _a1 =
            _a1.as_ptr() as *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_;
        std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__reset(
            LvalueRef::bind(this),
            p,
        );
    }
}
impl Default for std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    fn default() -> Self {
        unsafe {
            std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
                pointer_: std::ptr::null_mut(),
            }
        }
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___unique_ptr_data_FromArray_ptr__std_default_delete_FromArray___true_ {
    pub pointer_: *mut FromArray,
}
impl std___unique_ptr_data_FromArray_ptr__std_default_delete_FromArray___true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut p: *mut FromArray) {
        (&raw mut (*this).pointer_).write(p);
    }
    pub unsafe fn __destroy(this: LvalueRef<Self>, mut p: *mut FromArray) {
        let this = this.as_ptr()
            as *mut std___unique_ptr_data_FromArray_ptr__std_default_delete_FromArray___true_;
        let mut deleter: std_default_delete_FromArray_ = <std_default_delete_FromArray_>::default();
        std_default_delete_FromArray_::operator_call(LvalueRef::bind(&raw const deleter), p);
    }
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub unsafe fn construct_1(this: *mut Self) {
        (&raw mut (*this).data_)
            .write(<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>::default());
    }
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub unsafe fn constructor_3_2(this: *mut Self, mut p: *mut i32) {
        std___unique_ptr_data_int_ptr__std_default_delete_int___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_int__std_default_delete_int__ {
    data_: std___unique_ptr_data_int_ptr__std_default_delete_int___true_,
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        other: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let other = other.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        std___unique_ptr_data_int_ptr__std_default_delete_int___true_::constructor_4_1(
            &raw mut (*this).data_,
            std_unique_ptr_int__std_default_delete_int__::release(LvalueRef::bind(
                &raw mut (*other),
            )),
            LvalueRef::bind(&mut (*other).data_),
            TrueType,
        );
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.as_ptr() as *const std_unique_ptr_int__std_default_delete_int__;
        return LvalueRef::bind(&mut (*(*this).data_.pointer_));
    }
    pub unsafe fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_unique_ptr_int__std_default_delete_int__;
        return !(((*this).data_.pointer_).is_null());
    }
    pub unsafe fn release(this: LvalueRef<Self>) -> *mut i32 {
        let this = this.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        let mut p: *mut i32 = (*this).data_.pointer_;
        (*this).data_.pointer_ = std::ptr::null_mut();
        return p;
    }
}
impl Destructible for std_unique_ptr_int__std_default_delete_int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        if !(((*this).data_.pointer_).is_null()) {
            {
                let _p: *mut i32 = (*this).data_.pointer_;
                std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            };
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
impl MoveAssignable for std_unique_ptr_int__std_default_delete_int__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__> {
        let this = this.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        let other = other.as_ptr() as *mut std_unique_ptr_int__std_default_delete_int__;
        {
            let __object = &raw mut (*this).data_;
            let _p: *mut i32 = std_unique_ptr_int__std_default_delete_int__::release(
                LvalueRef::bind(&raw mut (*other)),
            );
            let _arg1: *mut std___unique_ptr_data_int_ptr__std_default_delete_int___true_ =
                &mut (*other).data_;
            std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__assign_8_int_ptr_struct_std_default_delete_int__1 ( LvalueRef::bind(__object) , _p , LvalueRef ::bind ( _arg1 ) , )
        };
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_unique_ptr_FromArray__std_default_delete_FromArray__ {
    pub unsafe fn constructor_3_1(this: *mut Self, mut p: *mut FromArray) {
        std___unique_ptr_data_FromArray_ptr__std_default_delete_FromArray___true_::constructor_2(
            &raw mut (*this).data_,
            p,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
pub struct std_unique_ptr_FromArray__std_default_delete_FromArray__ {
    data_: std___unique_ptr_data_FromArray_ptr__std_default_delete_FromArray___true_,
}
impl std_unique_ptr_FromArray__std_default_delete_FromArray__ {
    pub unsafe fn operator_arrow(this: LvalueRef<Const<Self>>) -> *mut FromArray {
        let this = this.as_ptr() as *const std_unique_ptr_FromArray__std_default_delete_FromArray__;
        return (*this).data_.pointer_;
    }
}
impl Destructible for std_unique_ptr_FromArray__std_default_delete_FromArray__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_unique_ptr_FromArray__std_default_delete_FromArray__;
        if !(((*this).data_.pointer_).is_null()) {
            {
                let _p: *mut FromArray = (*this).data_.pointer_;
                std___unique_ptr_data_FromArray_ptr__std_default_delete_FromArray___true_::__destroy(
                    LvalueRef::bind(&raw mut (*this).data_),
                    _p,
                )
            };
        }
        (*this).data_.pointer_ = std::ptr::null_mut();
    }
}
pub unsafe fn operator_eq_13(
    p: LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
    mut _a1: *mut ::libc::c_void,
) -> bool {
    let p = p.as_ptr() as *const std_unique_ptr_int__std_default_delete_int__;
    return !(std_unique_ptr_int__std_default_delete_int__::to_bool(LvalueRef::bind(
        &raw const (*p),
    )));
}
pub unsafe fn make_unique_14(
    __return: *mut std_unique_ptr_FromArray__std_default_delete_FromArray__,
    args: *const [i32; 3],
) {
    std_unique_ptr_FromArray__std_default_delete_FromArray__::constructor_3_1(__return, {
        let __p: *mut FromArray = Box::leak(Box::new(<FromArray>::zero_init()));
        FromArray::constructor_1(__p, args);
        __p
    });
    return;
}
pub unsafe fn make_unique_15(
    __return: *mut std_unique_ptr_int__std_default_delete_int__,
    args: RvalueRef<i32>,
) {
    let args = args.as_ptr() as *mut i32;
    std_unique_ptr_int__std_default_delete_int__::constructor_3_2(
        __return,
        Box::leak(Box::new(*args)) as *mut i32,
    );
    return;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Chunk {
    pub data: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Writer {
    pub output: *mut CxxVector<Chunk>,
    pub chunk: Chunk,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct JPEGData {
    pub com_data: CxxVector<CxxVector<u8>>,
    pub app_data: CxxVector<CxxVector<u8>>,
}
impl JPEGData {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<JPEGData>) {
        let _a0 = _a0.as_ptr() as *mut JPEGData;
        Constructor::construct(
            &raw mut (*this).com_data,
            ((&mut (*_a0).com_data).bind_rvalue(),),
        );
        Constructor::construct(
            &raw mut (*this).app_data,
            ((&mut (*_a0).app_data).bind_rvalue(),),
        );
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Constructor::construct(&raw mut (*this).com_data, ());
        Constructor::construct(&raw mut (*this).app_data, ());
    }
}
pub unsafe fn push_param_16(mut dest: *mut CxxVector<CxxVector<u8>>) {
    {
        temporary!(__tmp_0: CxxVector<u8> = ZeroInitialization::zero_init());
        CxxVector::push_back(
            (dest).bind_lvalue(),
            (temporary!(__tmp_0, Constructor::construct(&raw mut __tmp_0, ()))).bind_rvalue(),
        )
    };
}
pub unsafe fn push_local_from_field_17(mut jpg: *mut JPEGData, mut cond: bool) {
    let mut head: [u8; 3] = [1_u8, 2_u8, 3_u8];
    let mut dest: *mut CxxVector<CxxVector<u8>> = std::ptr::null_mut();
    if cond {
        dest = &mut (*jpg).com_data as *mut CxxVector<CxxVector<u8>>;
    } else {
        dest = &mut (*jpg).app_data as *mut CxxVector<CxxVector<u8>>;
    }
    {
        temporary!(__tmp_2: *mut u8 = ZeroInitialization::zero_init());
        temporary!(__tmp_3: *mut u8 = ZeroInitialization::zero_init());
        temporary!(__tmp_1: CxxVector<u8> = ZeroInitialization::zero_init());
        CxxVector::push_back(
            (dest).bind_lvalue(),
            (temporary!(__tmp_1, {
                Constructor::construct(&raw mut __tmp_1, ());
                let mut __pos = (*(&raw mut __tmp_1)).end();
                CxxVector::<u8, CxxAllocator<u8>>::insert_iterators(
                    (&raw mut __tmp_1).bind_lvalue(),
                    ParameterObject::bind(&raw mut __pos),
                    (temporary!(__tmp_2 = head.as_mut_ptr())).bind_parameter_object(),
                    (temporary!(__tmp_3 = head.as_mut_ptr().offset((3) as isize)))
                        .bind_parameter_object(),
                );
            }))
            .bind_rvalue(),
        )
    };
}
pub unsafe fn shrink_through_ptr_18(mut comps: *mut CxxVector<Chunk>) {
    CxxVector::shrink_to_fit((comps).bind_lvalue());
}
pub unsafe fn nested_push_move_19(mut bw: *mut Writer) {
    CxxVector::push_back(((*bw).output).bind_lvalue(), (*bw).chunk);
}
pub unsafe fn emplace_local_from_field_20(mut jpg: *mut JPEGData, mut cond: bool) {
    let mut head: [u8; 3] = [1_u8, 2_u8, 3_u8];
    let mut dest: *mut CxxVector<CxxVector<u8>> = std::ptr::null_mut();
    if cond {
        dest = &mut (*jpg).com_data as *mut CxxVector<CxxVector<u8>>;
    } else {
        dest = &mut (*jpg).app_data as *mut CxxVector<CxxVector<u8>>;
    }
    &mut *CxxVector::emplace_back(
        (dest).bind_lvalue(),
        (
            &mut head as *mut [u8; 3],
            <RvalueRef<*mut u8>>::bind(&mut (head.as_mut_ptr().offset((3) as isize))),
        ),
    );
}
pub unsafe fn nested_emplace_move_21(mut bw: *mut Writer) {
    &mut *CxxVector::emplace_back(((*bw).output).bind_lvalue(), (*bw).chunk);
}
pub unsafe fn self_ref_push_22(mut comps: *mut CxxVector<Chunk>) {
    CxxVector::push_back((comps).bind_lvalue(), *(*comps).front());
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Pair {
    pub first: i32,
    pub second: i32,
}
impl Pair {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, mut a: i32) {
        (&raw mut (*this).first).write(a);
        (&raw mut (*this).second).write(0);
    }
    pub unsafe fn constructor_3(this: *mut Self, mut a: i32, mut b: i32) {
        (&raw mut (*this).first).write(a);
        (&raw mut (*this).second).write((b) * (2));
    }
}
impl Default for Pair {
    fn default() -> Self {
        unsafe {
            Pair {
                first: -1_i32,
                second: -1_i32,
            }
        }
    }
}
pub unsafe fn emplace_ctor_args_23(mut pairs: *mut CxxVector<Pair>) {
    &mut *CxxVector::emplace_back((pairs).bind_lvalue(), <Pair>::default());
    &mut *CxxVector::emplace_back((pairs).bind_lvalue(), {
        let mut __v: Pair = ZeroInitialization::zero_init();
        Pair::constructor_2(&raw mut __v, 3);
        __v
    });
    &mut *CxxVector::emplace_back(
        (pairs).bind_lvalue(),
        (
            <RvalueRef<i32>>::bind(&mut (4)),
            <RvalueRef<i32>>::bind(&mut (5)),
        ),
    );
}
pub unsafe fn emplace_reads_last_24(mut pairs: *mut CxxVector<Pair>) {
    let mut k: i32 = 5;
    &mut *CxxVector::emplace_back(
        (pairs).bind_lvalue(),
        (
            <LvalueRef<i32>>::bind(&mut k),
            <RvalueRef<i32>>::bind(&mut (k.postfix_inc())),
        ),
    );
}
pub unsafe fn emplace_deque_25(mut queue: *mut std_deque_Pair__std_allocator_Pair__) {
    {
        temporary!(__tmp_4: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_5: i32 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_4 = 6);
            temporary!(__tmp_5 = 7);
            std_deque_Pair__std_allocator_Pair__::emplace_back_47_int_int(
                LvalueRef::bind(&raw mut (*queue)),
                RvalueRef::bind(&mut __tmp_4),
                RvalueRef::bind(&mut __tmp_5),
            )
        }
    };
    std_deque_Pair__std_allocator_Pair__::emplace_back_47(LvalueRef::bind(&raw mut (*queue)));
}
pub unsafe fn emplace_deque_self_read_26(queue: LvalueRef<std_deque_Pair__std_allocator_Pair__>) {
    let queue = queue.as_ptr() as *mut std_deque_Pair__std_allocator_Pair__;
    {
        let __object = &raw mut (*queue);
        let _args: *mut Pair =
            (std_deque_Pair__std_allocator_Pair__::front_41(LvalueRef::bind(&raw mut (*queue))))
                .as_ptr() as *mut Pair;
        std_deque_Pair__std_allocator_Pair__::emplace_back_47_struct_Pair_ref(
            LvalueRef::bind(__object),
            LvalueRef::bind(_args),
        )
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
pub struct Owner {
    pub value: std_unique_ptr_int__std_default_delete_int__,
}
impl Owner {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Owner>) {
        let _a0 = _a0.as_ptr() as *mut Owner;
        std_unique_ptr_int__std_default_delete_int__::constructor_6(
            &raw mut (*this).value,
            RvalueRef::bind(&mut (*_a0).value),
        );
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_unique_ptr_int__std_default_delete_int__::construct_1(&raw mut (*this).value);
    }
}
pub unsafe fn emplace_deque_self_move_27(queue: LvalueRef<std_deque_Owner__std_allocator_Owner__>) {
    let queue = queue.as_ptr() as *mut std_deque_Owner__std_allocator_Owner__;
    {
        let __object = &raw mut (*queue);
        let _args: *mut Owner =
            (std_deque_Owner__std_allocator_Owner__::front_41(LvalueRef::bind(&raw mut (*queue))))
                .as_ptr() as *mut Owner;
        std_deque_Owner__std_allocator_Owner__::emplace_back_47_struct_Owner(
            LvalueRef::bind(__object),
            RvalueRef::bind(_args),
        )
    };
}
pub unsafe fn emplace_scalar_28(mut values: *mut CxxVector<i64>, mut x: i32) {
    &mut *CxxVector::emplace_back((values).bind_lvalue(), 0_i64);
    &mut *CxxVector::emplace_back((values).bind_lvalue(), x as i64);
}
pub unsafe fn emplace_ref_through_ptr_29(mut pairs: *mut CxxVector<Pair>) {
    let p: *mut Pair = &mut *CxxVector::emplace_back(
        (pairs).bind_lvalue(),
        (
            <RvalueRef<i32>>::bind(&mut (1)),
            <RvalueRef<i32>>::bind(&mut (2)),
        ),
    );
    (*p).second = 3;
    (*CxxVector::emplace_back((pairs).bind_lvalue(), {
        let mut __v: Pair = ZeroInitialization::zero_init();
        Pair::constructor_2(&raw mut __v, 4);
        __v
    }))
    .second += 1;
}
pub unsafe fn emplace_addr_30(values: LvalueRef<CxxVector<i32>>) -> *mut i32 {
    let values = values.as_ptr() as *mut CxxVector<i32>;
    return &mut *CxxVector::emplace_back((values).bind_lvalue(), 9);
}
pub unsafe fn emplace_self_reads_31(
    mut values: *mut CxxVector<i64>,
    mut pairs: *mut CxxVector<Pair>,
) {
    &mut *CxxVector::emplace_back(
        (values).bind_lvalue(),
        ((*(values).cast_const()).size()) as i64,
    );
    &mut *CxxVector::emplace_back((pairs).bind_lvalue(), *(*pairs).element(0_usize));
    &mut *CxxVector::emplace_back(
        (pairs).bind_lvalue(),
        (
            <LvalueRef<i32>>::bind(&mut (*(*pairs).back()).first),
            <RvalueRef<i32>>::bind(&mut (((*(pairs).cast_const()).size()) as i32)),
        ),
    );
}
pub unsafe fn emplace_ref_self_read_32(values: LvalueRef<CxxVector<i64>>) -> LvalueRef<i64> {
    let values = values.as_ptr() as *mut CxxVector<i64>;
    return LvalueRef::bind(&mut *CxxVector::emplace_back(
        (values).bind_lvalue(),
        *(*values).front(),
    ));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Bytes {
    pub v: CxxVector<CxxVector<u8>>,
    pub b: [u8; 3],
}
impl Bytes {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Bytes>) {
        let _a0 = _a0.as_ptr() as *mut Bytes;
        Constructor::construct(&raw mut (*this).v, ((&mut (*_a0).v).bind_rvalue(),));
        (&raw mut (*this).b).write(std::array::from_fn::<_, 3, _>(|__i: usize| (*_a0).b[__i]));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Constructor::construct(&raw mut (*this).v, ());
        (&raw mut (*this).b).write([0_u8; 3]);
    }
}
pub unsafe fn emplace_from_element_33(mut v: *mut CxxVector<CxxVector<u8>>) {
    let mut p: *mut u8 = (*(*v).element(0_usize)).data();
    &mut *CxxVector::emplace_back(
        (v).bind_lvalue(),
        (
            <LvalueRef<*mut u8>>::bind(&mut p),
            <RvalueRef<*mut u8>>::bind(&mut (p.offset((3) as isize))),
        ),
    );
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Plain {
    pub a: i32,
    pub b: [f64; 2],
}
pub unsafe fn emplace_plain_34(mut v: *mut CxxVector<Plain>) {
    let mut p: Plain = Plain {
        a: 1,
        b: [2_f64, 3_f64],
    };
    &mut *CxxVector::emplace_back((v).bind_lvalue(), p);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct FromArray {
    pub n: i32,
}
impl FromArray {
    pub unsafe fn constructor_1(this: *mut Self, a: *const [i32; 3]) {
        (&raw mut (*this).n).write(0);
        {
            let mut __begin1: *const i32 = (*a).as_ptr();
            let mut __end1: *const i32 = (*a).as_ptr().offset((3_i64) as isize);
            'loop_: for _ in Iterator::new(
                (&mut __begin1).bind_lvalue(),
                (&mut __end1).bind_lvalue_const(),
            ) {
                let mut x: i32 = *__begin1;
                (*this).n += x;
            }
        }
    }
    pub unsafe fn constructor_2(this: *mut Self, a: *mut [i32; 2]) {
        (&raw mut (*this).n).write((*a)[(0) as usize]);
        (*a)[(0) as usize] = 0;
    }
}
pub unsafe fn emplace_from_arrays_35() {
    let constant: [i32; 3] = [4, 5, 6];
    let mut array: [i32; 2] = [7, 8];
    object!(v, CxxVector<FromArray>, |v| Constructor::construct(v, ()));
    &mut *CxxVector::emplace_back((&mut v).bind_lvalue(), (&constant as *const [i32; 3],));
    &mut *CxxVector::emplace_back((&mut v).bind_lvalue(), (&mut array as *mut [i32; 2],));
    assert!(
        (((*(v).element(0_usize)).n) == (15))
            && (((*(v).element(1_usize)).n) == (7))
            && ((array[(0) as usize]) == (0))
    );
    {
        temporary!(__tmp_6: std_unique_ptr_FromArray__std_default_delete_FromArray__ = ZeroInitialization::zero_init());
        assert!(
            ((*std_unique_ptr_FromArray__std_default_delete_FromArray__::operator_arrow(
                LvalueRef::bind(
                    &(*(temporary!(__tmp_6, make_unique_14(&raw mut __tmp_6, &constant,))))
                ),
            ))
            .n) == (15)
        )
    };
    object!(strings, CxxVector<Vec<libc::c_char>>, |strings| {
        Constructor::construct(strings, ())
    });
    &mut *CxxVector::emplace_back(
        (&mut strings).bind_lvalue(),
        (c"abc".as_ptr().cast::<[libc::c_char; 4]>() as *const [libc::c_char; 4],),
    );
    assert!(
        (*(strings).element(0_usize)) == {
            std::slice::from_raw_parts(
                c"abc".as_ptr(),
                (0..)
                    .take_while(|&i| *(c"abc".as_ptr()).add(i) != 0)
                    .count()
                    + 1,
            )
            .to_vec()
        }
    );
}
pub static mut all_counted_36: std::cell::LazyCell<*mut CxxVector<Counted>> =
    std::cell::LazyCell::new(|| unsafe { std::ptr::null_mut() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Counted {
    pub seen: usize,
}
impl Counted {
    pub unsafe fn constructor_1(this: *mut Self, mut _a0: i32) {
        (&raw mut (*this).seen).write(
            (*(*std::cell::LazyCell::force_mut(&mut *&raw mut all_counted_36)).cast_const()).size(),
        );
    }
}
pub unsafe fn emplace_counted_37(mut v: *mut CxxVector<Counted>) {
    &mut *CxxVector::emplace_back((v).bind_lvalue(), (<RvalueRef<i32>>::bind(&mut (1)),));
}
pub unsafe fn emplace_from_sibling_38(mut s: *mut Bytes) {
    let mut p: *mut u8 = (*s).b.as_mut_ptr();
    let mut v: *mut CxxVector<CxxVector<u8>> = &mut (*s).v as *mut CxxVector<CxxVector<u8>>;
    &mut *CxxVector::emplace_back(
        (v).bind_lvalue(),
        (
            <LvalueRef<*mut u8>>::bind(&mut p),
            <RvalueRef<*mut u8>>::bind(&mut (p.offset((3) as isize))),
        ),
    );
}
pub unsafe fn push_addresses_39(
    mut dest: *mut CxxVector<*mut Chunk>,
    chunks: LvalueRef<CxxVector<Chunk>>,
) {
    let chunks = chunks.as_ptr() as *mut CxxVector<Chunk>;
    {
        let mut __begin1: RandomAccessIterator<Chunk> = (*chunks).begin();
        let mut __end1: RandomAccessIterator<Chunk> = (*chunks).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let chunk: *mut Chunk =
                &mut (*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *mut Chunk));
            CxxVector::push_back((dest).bind_lvalue(), chunk);
        }
    }
}
pub unsafe fn push_values_40(v: LvalueRef<CxxVector<i32>>) {
    let v = v.as_ptr() as *mut CxxVector<i32>;
    let mut x: i32 = 3;
    CxxVector::push_back((v).bind_lvalue(), x);
    &mut *CxxVector::emplace_back((v).bind_lvalue(), x);
    CxxVector::push_back((v).bind_lvalue(), 5);
    {
        temporary!(__tmp_7: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        CxxVector::insert(
            (v).bind_lvalue(),
            (temporary!(
                __tmp_7,
                Constructor::construct(
                    &raw mut __tmp_7,
                    ((&mut ((*v).begin())).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            x,
        )
    };
    {
        temporary!(__tmp_9: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_8: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        CxxVector::insert(
            (v).bind_lvalue(),
            (temporary!(
                __tmp_8,
                Constructor::construct(
                    &raw mut __tmp_8,
                    ((temporary!(
                        __tmp_9,
                        Addition::addition(
                            &raw mut __tmp_9,
                            (&mut ((*v).begin())).bind_lvalue_const(),
                            (&(1_isize)).bind_lvalue_const()
                        )
                    ))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            9,
        )
    };
    let mut chunk: Chunk = Chunk { data: x };
    object!(chunks, CxxVector<Chunk>, |chunks| Constructor::construct(
        chunks,
        ()
    ));
    CxxVector::push_back((&mut chunks).bind_lvalue(), chunk);
    CxxVector::push_back((&mut chunks).bind_lvalue(), Chunk { data: 4 });
    assert!(
        (((*(chunks).element(0_usize)).data) == (3))
            && (((*(chunks).element(1_usize)).data) == (4))
    );
}
pub unsafe fn push_self_reads_41(mut v: *mut CxxVector<i32>) {
    CxxVector::push_back((v).bind_lvalue(), ((*(v).cast_const()).size()) as i32);
    CxxVector::push_back(
        (v).bind_lvalue(),
        if (*(v).cast_const()).empty() { 1 } else { 2 },
    );
    CxxVector::push_back((v).bind_lvalue(), *(*v).back());
    {
        temporary!(__tmp_10: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        CxxVector::insert(
            (v).bind_lvalue(),
            (temporary!(
                __tmp_10,
                Constructor::construct(
                    &raw mut __tmp_10,
                    ((&mut ((*v).begin())).bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (*(*v).front()) + (*(*v).element(1_usize)),
        )
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
pub struct Copied {
    pub n: i32,
}
impl Copied {
    pub unsafe fn constructor_1(this: *mut Self, mut x: i32) {
        (&raw mut (*this).n).write(x);
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<Copied>>) {
        let o = o.as_ptr() as *const Copied;
        (&raw mut (*this).n).write(((*o).n) + (1));
    }
    pub unsafe fn constructor_3(this: *mut Self, o: RvalueRef<Copied>) {
        let o = o.as_ptr() as *mut Copied;
        (&raw mut (*this).n).write(((*o).n) + (10));
    }
}
pub unsafe fn push_copied_42() {
    object!(v, CxxVector<Copied>, |v| Constructor::construct(v, ()));
    CxxVector::reserve((&mut v).bind_lvalue(), 3_usize);
    object!(c, Copied::constructor_1(1));
    CxxVector::push_back((&mut v).bind_lvalue(), (&mut c).bind_lvalue_const());
    {
        temporary!(__tmp_11: Copied = ZeroInitialization::zero_init());
        CxxVector::push_back(
            (&mut v).bind_lvalue(),
            (temporary!(__tmp_11, Copied::constructor_1(&raw mut __tmp_11, 2))).bind_rvalue(),
        )
    };
    CxxVector::push_back((&mut v).bind_lvalue(), (&mut c).bind_rvalue());
    assert!(
        (((*(v).element(0_usize)).n) == (2))
            && (((*(v).element(1_usize)).n) == (12))
            && (((*(v).element(2_usize)).n) == (11))
    );
}
pub unsafe fn fill_scalars_43() {
    let mut x: i32 = 4;
    object!(v, CxxVector<i32>, |v| Constructor::construct(
        v,
        (3_usize, (&mut x).bind_lvalue_const())
    ));
    CxxVector::resize_value(
        (&mut v).bind_lvalue(),
        5_usize,
        (&mut x).bind_lvalue_const(),
    );
    x = 8;
    {
        temporary!(__tmp_13: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_12: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        CxxVector::insert_fill(
            (&mut v).bind_lvalue(),
            (temporary!(
                __tmp_12,
                Constructor::construct(
                    &raw mut __tmp_12,
                    ((temporary!(
                        __tmp_13,
                        Addition::addition(
                            &raw mut __tmp_13,
                            (&mut ((v).begin())).bind_lvalue_const(),
                            (&(1_isize)).bind_lvalue_const()
                        )
                    ))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            2_usize,
            (&mut x).bind_lvalue_const(),
        )
    };
    assert!(
        (((v).size()) == (7_usize))
            && ((*(v).element(0_usize)) == (4))
            && ((*(v).element(1_usize)) == (8))
            && ((*(v).element(2_usize)) == (8))
            && ((*(v).element(6_usize)) == (4))
    );
    CxxVector::assign_fill(
        (&mut v).bind_lvalue(),
        2_usize,
        (&mut x).bind_lvalue_const(),
    );
    CxxVector::resize_value(
        (&mut v).bind_lvalue(),
        4_usize,
        (&mut *(v).element(1_usize)).bind_lvalue_const(),
    );
    assert!(
        (((v).size()) == (4_usize))
            && ((*(v).element(0_usize)) == (8))
            && ((*(v).element(3_usize)) == (8))
    );
}
pub unsafe fn sum_const_parameter_44(v: ParameterObject<CxxVector<i32>>) -> i32 {
    let v = v.as_ptr() as *const CxxVector<i32>;
    let mut sum: i32 = 0;
    {
        let mut i: usize = 0_usize;
        'loop_: while (i) < ((*v).size()) {
            'for_body: {
                sum += *(*v).element(i);
            }
            i.prefix_inc();
        }
    }
    return sum;
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(vecs, CxxVector<CxxVector<u8>>, |vecs| {
        Constructor::construct(vecs, ())
    });
    push_param_16(&mut vecs as *mut CxxVector<CxxVector<u8>>);
    assert!(((vecs).size()) == (1_usize));
    assert!((*(vecs).element(0_usize)).empty());
    object!(jpg, JPEGData::constructor_1());
    push_local_from_field_17(&mut jpg as *mut JPEGData, true);
    assert!(((jpg.com_data).size()) == (1_usize));
    assert!(((*(jpg.com_data).element(0_usize)).size()) == (3_usize));
    assert!(((*(*(jpg.com_data).element(0_usize)).element(0_usize)) as i32) == (1));
    assert!(((*(*(jpg.com_data).element(0_usize)).element(1_usize)) as i32) == (2));
    assert!(((*(*(jpg.com_data).element(0_usize)).element(2_usize)) as i32) == (3));
    assert!((jpg.app_data).empty());
    object!(chunks, CxxVector<Chunk>, |chunks| Constructor::construct(
        chunks,
        ()
    ));
    shrink_through_ptr_18(&mut chunks as *mut CxxVector<Chunk>);
    assert!((chunks).empty());
    let mut w: Writer = <Writer>::default();
    w.chunk.data = 42;
    w.output = &mut chunks as *mut CxxVector<Chunk>;
    nested_push_move_19(&mut w as *mut Writer);
    assert!(((chunks).size()) == (1_usize));
    assert!(((*(chunks).element(0_usize)).data) == (42));
    emplace_local_from_field_20(&mut jpg as *mut JPEGData, false);
    assert!(((jpg.app_data).size()) == (1_usize));
    assert!(((*(jpg.app_data).element(0_usize)).size()) == (3_usize));
    assert!(((*(*(jpg.app_data).element(0_usize)).element(0_usize)) as i32) == (1));
    assert!(((*(*(jpg.app_data).element(0_usize)).element(2_usize)) as i32) == (3));
    assert!(((jpg.com_data).size()) == (1_usize));
    w.chunk.data = 99;
    w.output = &mut chunks as *mut CxxVector<Chunk>;
    nested_emplace_move_21(&mut w as *mut Writer);
    assert!(((chunks).size()) == (2_usize));
    assert!(((*(chunks).element(1_usize)).data) == (99));
    self_ref_push_22(&mut chunks as *mut CxxVector<Chunk>);
    assert!(((chunks).size()) == (3_usize));
    assert!(((*(chunks).element(2_usize)).data) == (42));
    object!(reserved, CxxVector<Chunk>, |reserved| {
        Constructor::construct(reserved, ())
    });
    CxxVector::reserve((&mut reserved).bind_lvalue(), 2_usize);
    CxxVector::push_back((&mut reserved).bind_lvalue(), *(chunks).element(1_usize));
    self_ref_push_22(&mut reserved as *mut CxxVector<Chunk>);
    assert!(((reserved).size()) == (2_usize));
    assert!(
        (((*(reserved).element(0_usize)).data) == (99))
            && (((*(reserved).element(1_usize)).data) == (99))
    );
    object!(pairs, CxxVector<Pair>, |pairs| Constructor::construct(
        pairs,
        ()
    ));
    emplace_ctor_args_23(&mut pairs as *mut CxxVector<Pair>);
    assert!(((pairs).size()) == (3_usize));
    assert!(
        (((*(pairs).element(0_usize)).first) == (-1_i32))
            && (((*(pairs).element(0_usize)).second) == (-1_i32))
    );
    assert!(
        (((*(pairs).element(1_usize)).first) == (3))
            && (((*(pairs).element(1_usize)).second) == (0))
    );
    assert!(
        (((*(pairs).element(2_usize)).first) == (4))
            && (((*(pairs).element(2_usize)).second) == (10))
    );
    emplace_reads_last_24(&mut pairs as *mut CxxVector<Pair>);
    assert!(
        (((*(pairs).element(3_usize)).first) == (6))
            && (((*(pairs).element(3_usize)).second) == (10))
    );
    object!(queue, std_deque_Pair__std_allocator_Pair__::constructor_1());
    emplace_deque_25(&mut queue as *mut std_deque_Pair__std_allocator_Pair__);
    assert!(
        (((*((std_deque_Pair__std_allocator_Pair__::front_41(LvalueRef::bind(&raw mut queue),))
            .as_ptr() as *mut Pair))
            .first)
            == (6))
            && (((*((std_deque_Pair__std_allocator_Pair__::front_41(LvalueRef::bind(
                &raw mut queue
            ),))
            .as_ptr() as *mut Pair))
                .second)
                == (14))
    );
    assert!( (   ( ( * ((std_deque_Pair__std_allocator_Pair__::back_43 ( LvalueRef::bind(&raw mut queue ) , ) ).as_ptr() as *mut Pair ) ) . first ) == ( - 1_i32 )   ) && (   ( ( * ((std_deque_Pair__std_allocator_Pair__::back_43 ( LvalueRef::bind(&raw mut queue ) , ) ).as_ptr() as *mut Pair ) ) . second ) == ( - 1_i32 )   )  );
    emplace_deque_self_read_26(LvalueRef::bind(&mut queue));
    assert!( (   ( ( * ((std_deque_Pair__std_allocator_Pair__::back_43 ( LvalueRef::bind(&raw mut queue ) , ) ).as_ptr() as *mut Pair ) ) . first ) == ( 6 )   ) && (   ( ( * ((std_deque_Pair__std_allocator_Pair__::back_43 ( LvalueRef::bind(&raw mut queue ) , ) ).as_ptr() as *mut Pair ) ) . second ) == ( 14 )   )  );
    object!(
        owners,
        std_deque_Owner__std_allocator_Owner__::constructor_1()
    );
    {
        temporary!(__tmp_15: i32 = ZeroInitialization::zero_init());
        temporary!(__tmp_14: Owner = ZeroInitialization::zero_init());
        {
            let __object = &raw mut owners;
            temporary!(__tmp_14, {
                {
                    temporary!(__tmp_15 = 3);
                    make_unique_15(
                        &raw mut (*&raw mut __tmp_14).value,
                        RvalueRef::bind(&mut __tmp_15),
                    )
                };
            });
            std_deque_Owner__std_allocator_Owner__::emplace_back_47_struct_Owner(
                LvalueRef::bind(__object),
                RvalueRef::bind(&mut __tmp_14),
            )
        }
    };
    emplace_deque_self_move_27(LvalueRef::bind(&mut owners));
    assert!(
        ({
            let _p: *const std_unique_ptr_int__std_default_delete_int__ =
                &(*((std_deque_Owner__std_allocator_Owner__::front_41(LvalueRef::bind(
                    &raw mut owners,
                )))
                .as_ptr() as *mut Owner))
                    .value;
            operator_eq_13(LvalueRef::bind(_p), std::ptr::null_mut())
        }) && ((*((std_unique_ptr_int__std_default_delete_int__::operator_deref(LvalueRef::bind(
            &raw const (*((std_deque_Owner__std_allocator_Owner__::back_43(LvalueRef::bind(
                &raw mut owners
            ),))
            .as_ptr() as *mut Owner))
                .value
        ),))
        .as_ptr() as *mut i32))
            == (3))
    );
    object!(values, CxxVector<i64>, |values| Constructor::construct(
        values,
        ()
    ));
    emplace_scalar_28(&mut values as *mut CxxVector<i64>, 7);
    assert!(((values).size()) == (2_usize));
    assert!((*(values).element(0_usize)) == (0_i64));
    assert!((*(values).element(1_usize)) == (7_i64));
    object!(ints, CxxVector<i32>, |ints| Constructor::construct(
        ints,
        ()
    ));
    &mut *CxxVector::emplace_back((&mut ints).bind_lvalue(), 0);
    let r: *mut i32 = &mut *CxxVector::emplace_back((&mut ints).bind_lvalue(), 1);
    (*r) = 5;
    let mut q: *mut i32 = emplace_addr_30(LvalueRef::bind(&mut ints));
    (*q) += 1;
    assert!(
        (((ints).size()) == (3_usize))
            && ((*(ints).element(1_usize)) == (5))
            && ((*(ints).element(2_usize)) == (10))
    );
    object!(
        ints_queue,
        std_deque_int__std_allocator_int__::constructor_1()
    );
    {
        temporary!(__tmp_16: i32 = ZeroInitialization::zero_init());
        (*(({
            temporary!(__tmp_16 = 2);
            std_deque_int__std_allocator_int__::emplace_back_47_int(
                LvalueRef::bind(&raw mut ints_queue),
                RvalueRef::bind(&mut __tmp_16),
            )
        })
        .as_ptr() as *mut i32)) += 3
    };
    assert!(
        (*((std_deque_int__std_allocator_int__::front_41(LvalueRef::bind(&raw mut ints_queue),))
            .as_ptr() as *mut i32))
            == (5)
    );
    object!(more_pairs, CxxVector<Pair>, |more_pairs| {
        Constructor::construct(more_pairs, ())
    });
    emplace_ref_through_ptr_29(&mut more_pairs as *mut CxxVector<Pair>);
    assert!(
        (((*(more_pairs).element(0_usize)).first) == (1))
            && (((*(more_pairs).element(0_usize)).second) == (3))
    );
    assert!(
        (((*(more_pairs).element(1_usize)).first) == (4))
            && (((*(more_pairs).element(1_usize)).second) == (1))
    );
    object!(self_values, CxxVector<i64>, |self_values| {
        Constructor::construct(
            self_values,
            (
                (&mut (CxxInitializerList::new(&mut ([7_i64]) as *const i64, 1)))
                    .bind_parameter_object(),
            ),
        )
    });
    object!(self_pairs, CxxVector<Pair>, |self_pairs| {
        Constructor::construct(self_pairs, ())
    });
    &mut *CxxVector::emplace_back(
        (&mut self_pairs).bind_lvalue(),
        (
            <RvalueRef<i32>>::bind(&mut (1)),
            <RvalueRef<i32>>::bind(&mut (2)),
        ),
    );
    emplace_self_reads_31(
        &mut self_values as *mut CxxVector<i64>,
        &mut self_pairs as *mut CxxVector<Pair>,
    );
    (*((emplace_ref_self_read_32(LvalueRef::bind(&mut self_values))).as_ptr() as *mut i64)) +=
        1_i64;
    assert!(
        (((self_values).size()) == (3_usize))
            && ((*(self_values).element(1_usize)) == (1_i64))
            && ((*(self_values).element(2_usize)) == (8_i64))
    );
    assert!(
        (((*(self_pairs).element(1_usize)).first) == (1))
            && (((*(self_pairs).element(1_usize)).second) == (4))
    );
    assert!(
        (((*(self_pairs).element(2_usize)).first) == (1))
            && (((*(self_pairs).element(2_usize)).second) == (4))
    );
    object!(rows, CxxVector<CxxVector<u8>>, |rows| {
        temporary!(__tmp_17: [ CxxVector<u8> ; 1] = ZeroInitialization::zero_init());
        Constructor::construct(
            rows,
            ((&mut (CxxInitializerList::new(
                temporary!(__tmp_17, {
                    Constructor::construct(
                        &raw mut (*&raw mut __tmp_17)[0],
                        ((&mut (CxxInitializerList::new(
                            &mut ([1_u8, 2_u8, 3_u8]) as *const u8,
                            3,
                        )))
                            .bind_parameter_object(),),
                    );
                }) as *const CxxVector<u8>,
                1,
            )))
                .bind_parameter_object(),),
        )
    });
    emplace_from_element_33(&mut rows as *mut CxxVector<CxxVector<u8>>);
    assert!(
        (((rows).size()) == (2_usize))
            && (((*(*(rows).element(1_usize)).element(2_usize)) as i32) == (3))
    );
    object!(bytes, Bytes, |bytes| {
        Constructor::construct(&raw mut (*bytes).v, ());
        (&raw mut (*bytes).b).write([4_u8, 5_u8, 6_u8]);
    });
    emplace_from_sibling_38(&mut bytes as *mut Bytes);
    assert!(
        (((bytes.v).size()) == (1_usize))
            && (((*(*(bytes.v).element(0_usize)).element(2_usize)) as i32) == (6))
    );
    object!(plains, CxxVector<Plain>, |plains| Constructor::construct(
        plains,
        ()
    ));
    emplace_plain_34(&mut plains as *mut CxxVector<Plain>);
    assert!(
        (((*(plains).element(0_usize)).a) == (1))
            && (((*(plains).element(0_usize)).b[(1) as usize]) == (3_f64))
    );
    emplace_from_arrays_35();
    object!(counted, CxxVector<Counted>, |counted| {
        Constructor::construct(counted, ())
    });
    (*std::cell::LazyCell::force_mut(&mut *&raw mut all_counted_36)) =
        &mut counted as *mut CxxVector<Counted>;
    emplace_counted_37(&mut counted as *mut CxxVector<Counted>);
    emplace_counted_37(&mut counted as *mut CxxVector<Counted>);
    assert!(
        (((*(counted).element(0_usize)).seen) == (0_usize))
            && (((*(counted).element(1_usize)).seen) == (1_usize))
    );
    object!(pointers, CxxVector<*mut Chunk>, |pointers| {
        Constructor::construct(pointers, ())
    });
    push_addresses_39(
        &mut pointers as *mut CxxVector<*mut Chunk>,
        LvalueRef::bind(&mut chunks),
    );
    assert!(
        (((pointers).size()) == (3_usize))
            && ((*(pointers).element(0_usize))
                == (&mut (*(chunks).element(0_usize)) as *mut Chunk))
            && ((*(pointers).element(2_usize))
                == (&mut (*(chunks).element(2_usize)) as *mut Chunk))
    );
    object!(pushed, CxxVector<i32>, |pushed| Constructor::construct(
        pushed,
        ()
    ));
    push_values_40(LvalueRef::bind(&mut pushed));
    assert!(
        (((pushed).size()) == (5_usize))
            && ((*(pushed).element(0_usize)) == (3))
            && ((*(pushed).element(1_usize)) == (9))
    );
    assert!(
        ((*(pushed).element(2_usize)) == (3))
            && ((*(pushed).element(3_usize)) == (3))
            && ((*(pushed).element(4_usize)) == (5))
    );
    push_self_reads_41(&mut pushed as *mut CxxVector<i32>);
    assert!((((pushed).size()) == (9_usize)) && ((*(pushed).element(0_usize)) == (12)));
    assert!(
        ((*(pushed).element(6_usize)) == (5))
            && ((*(pushed).element(7_usize)) == (2))
            && ((*(pushed).element(8_usize)) == (2))
    );
    push_copied_42();
    fill_scalars_43();
    {
        temporary!(__tmp_18: CxxVector<i32> = ZeroInitialization::zero_init());
        assert!(
            ({
                temporary!(
                    __tmp_18,
                    Constructor::construct(
                        &raw mut __tmp_18,
                        (
                            (&mut (CxxInitializerList::new(&mut ([1, 2, 3,]) as *const i32, 3)))
                                .bind_parameter_object(),
                        )
                    )
                );
                sum_const_parameter_44(ParameterObject::bind(&mut __tmp_18))
            }) == (6)
        )
    };
    return 0;
}
pub unsafe fn allocator_allocate_45(
    self_: LvalueRef<CxxAllocator<u8>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut u8 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<u8>;
    return <CxxAllocator<u8> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_46(
    self_: LvalueRef<CxxAllocator<Chunk>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut Chunk {
    let self_ = self_.as_ptr() as *mut CxxAllocator<Chunk>;
    return <CxxAllocator<Chunk> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_47(
    self_: LvalueRef<CxxAllocator<CxxVector<u8>>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut CxxVector<u8> {
    let self_ = self_.as_ptr() as *mut CxxAllocator<CxxVector<u8>>;
    return <CxxAllocator<CxxVector<u8>> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_48(
    self_: LvalueRef<CxxAllocator<Pair>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut Pair {
    let self_ = self_.as_ptr() as *mut CxxAllocator<Pair>;
    return <CxxAllocator<Pair> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_49(
    self_: LvalueRef<CxxAllocator<i64>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut i64 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<i64>;
    return <CxxAllocator<i64> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_50(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut i32 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<i32>;
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_51(
    self_: LvalueRef<CxxAllocator<Plain>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut Plain {
    let self_ = self_.as_ptr() as *mut CxxAllocator<Plain>;
    return <CxxAllocator<Plain> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_52(
    self_: LvalueRef<CxxAllocator<FromArray>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut FromArray {
    let self_ = self_.as_ptr() as *mut CxxAllocator<FromArray>;
    return <CxxAllocator<FromArray> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_53(
    self_: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut Vec<libc::c_char> {
    let self_ = self_.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    return <CxxAllocator<Vec<libc::c_char>> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_54(
    self_: LvalueRef<CxxAllocator<Counted>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut Counted {
    let self_ = self_.as_ptr() as *mut CxxAllocator<Counted>;
    return <CxxAllocator<Counted> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_55(
    self_: LvalueRef<CxxAllocator<*mut Chunk>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut *mut Chunk {
    let self_ = self_.as_ptr() as *mut CxxAllocator<*mut Chunk>;
    return <CxxAllocator<*mut Chunk> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_56(
    self_: LvalueRef<CxxAllocator<Copied>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut Copied {
    let self_ = self_.as_ptr() as *mut CxxAllocator<Copied>;
    return <CxxAllocator<Copied> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_57(_a0: LvalueRef<Const<CxxAllocator<u8>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<u8>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<u8>() as u64) as usize;
}
pub unsafe fn allocator_max_size_58(_a0: LvalueRef<Const<CxxAllocator<Chunk>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<Chunk>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<Chunk>() as u64) as usize;
}
pub unsafe fn allocator_max_size_59(_a0: LvalueRef<Const<CxxAllocator<CxxVector<u8>>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<CxxVector<u8>>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<CxxVector<u8>>() as u64) as usize;
}
pub unsafe fn allocator_max_size_60(_a0: LvalueRef<Const<CxxAllocator<Pair>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<Pair>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<Pair>() as u64) as usize;
}
pub unsafe fn allocator_max_size_61(_a0: LvalueRef<Const<CxxAllocator<i64>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i64>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i64>() as u64) as usize;
}
pub unsafe fn allocator_max_size_62(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub unsafe fn allocator_max_size_63(_a0: LvalueRef<Const<CxxAllocator<Plain>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<Plain>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<Plain>() as u64) as usize;
}
pub unsafe fn allocator_max_size_64(_a0: LvalueRef<Const<CxxAllocator<FromArray>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<FromArray>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<FromArray>() as u64) as usize;
}
pub unsafe fn allocator_max_size_65(
    _a0: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<Vec<libc::c_char>>() as u64) as usize;
}
pub unsafe fn allocator_max_size_66(_a0: LvalueRef<Const<CxxAllocator<Counted>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<Counted>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<Counted>() as u64) as usize;
}
pub unsafe fn allocator_max_size_67(_a0: LvalueRef<Const<CxxAllocator<*mut Chunk>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<*mut Chunk>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<*mut Chunk>() as u64) as usize;
}
pub unsafe fn allocator_max_size_68(_a0: LvalueRef<Const<CxxAllocator<Copied>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<Copied>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<Copied>() as u64) as usize;
}
pub unsafe fn allocator_construct_69(
    _a0: LvalueRef<CxxAllocator<u8>>,
    mut object: *mut u8,
    args: LvalueRef<u8>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<u8>;
    let args = args.as_ptr() as *mut u8;
    {
        let __p: *mut u8 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_70(
    _a0: LvalueRef<CxxAllocator<CxxVector<u8>>>,
    mut object: *mut CxxVector<u8>,
    args: LvalueRef<Const<CxxVector<u8>>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<CxxVector<u8>>;
    let args = args.as_ptr() as *const CxxVector<u8>;
    {
        let __p: *mut CxxVector<u8> = (object as *mut ::libc::c_void).cast();
        Constructor::construct(__p, ((args).bind_lvalue_const(),));
        __p
    };
}
pub unsafe fn allocator_construct_71(
    _a0: LvalueRef<CxxAllocator<CxxVector<u8>>>,
    mut object: *mut CxxVector<u8>,
    args: RvalueRef<CxxVector<u8>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<CxxVector<u8>>;
    let args = args.as_ptr() as *mut CxxVector<u8>;
    {
        let __p: *mut CxxVector<u8> = (object as *mut ::libc::c_void).cast();
        Constructor::construct(__p, ((args).bind_rvalue(),));
        __p
    };
}
pub unsafe fn allocator_construct_72(
    _a0: LvalueRef<CxxAllocator<u8>>,
    mut object: *mut u8,
    args: RvalueRef<u8>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<u8>;
    let args = args.as_ptr() as *mut u8;
    {
        let __p: *mut u8 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_73(
    _a0: LvalueRef<CxxAllocator<Chunk>>,
    mut object: *mut Chunk,
    args: RvalueRef<Chunk>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Chunk>;
    let args = args.as_ptr() as *mut Chunk;
    {
        let __p: *mut Chunk = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_74(
    _a0: LvalueRef<CxxAllocator<Chunk>>,
    mut object: *mut Chunk,
    args: LvalueRef<Const<Chunk>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Chunk>;
    let args = args.as_ptr() as *const Chunk;
    {
        let __p: *mut Chunk = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_75(
    _a0: LvalueRef<CxxAllocator<Pair>>,
    mut object: *mut Pair,
    args: RvalueRef<Pair>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Pair>;
    let args = args.as_ptr() as *mut Pair;
    {
        let __p: *mut Pair = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_76(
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
pub unsafe fn allocator_construct_77(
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
pub unsafe fn allocator_construct_78(
    _a0: LvalueRef<CxxAllocator<Plain>>,
    mut object: *mut Plain,
    args: RvalueRef<Plain>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Plain>;
    let args = args.as_ptr() as *mut Plain;
    {
        let __p: *mut Plain = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_79(
    _a0: LvalueRef<CxxAllocator<FromArray>>,
    mut object: *mut FromArray,
    args: RvalueRef<FromArray>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<FromArray>;
    let args = args.as_ptr() as *mut FromArray;
    {
        let __p: *mut FromArray = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_80(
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
pub unsafe fn allocator_construct_81(
    _a0: LvalueRef<CxxAllocator<Counted>>,
    mut object: *mut Counted,
    args: RvalueRef<Counted>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Counted>;
    let args = args.as_ptr() as *mut Counted;
    {
        let __p: *mut Counted = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_82(
    _a0: LvalueRef<CxxAllocator<*mut Chunk>>,
    mut object: *mut *mut Chunk,
    args: RvalueRef<*mut Chunk>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<*mut Chunk>;
    let args = args.as_ptr() as *mut *mut Chunk;
    {
        let __p: *mut *mut Chunk = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_83(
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
pub unsafe fn allocator_construct_84(
    _a0: LvalueRef<CxxAllocator<Copied>>,
    mut object: *mut Copied,
    args: RvalueRef<Copied>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Copied>;
    let args = args.as_ptr() as *mut Copied;
    {
        let __p: *mut Copied = (object as *mut ::libc::c_void).cast();
        Copied::constructor_3(__p, RvalueRef::bind(args));
        __p
    };
}
pub unsafe fn allocator_construct_85(
    _a0: LvalueRef<CxxAllocator<Copied>>,
    mut object: *mut Copied,
    args: LvalueRef<Const<Copied>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Copied>;
    let args = args.as_ptr() as *const Copied;
    {
        let __p: *mut Copied = (object as *mut ::libc::c_void).cast();
        Copied::constructor_2(__p, LvalueRef::bind(args));
        __p
    };
}
pub unsafe fn allocator_construct_86(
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
pub unsafe fn allocator_construct_87(
    _a0: LvalueRef<CxxAllocator<u8>>,
    mut object: *mut u8,
    args: LvalueRef<Const<u8>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<u8>;
    let args = args.as_ptr() as *const u8;
    {
        let __p: *mut u8 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_destroy_88(_a0: LvalueRef<CxxAllocator<u8>>, mut object: *mut u8) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<u8>;
}
pub unsafe fn allocator_destroy_89(_a0: LvalueRef<CxxAllocator<Chunk>>, mut object: *mut Chunk) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Chunk>;
}
pub unsafe fn allocator_destroy_90(
    _a0: LvalueRef<CxxAllocator<CxxVector<u8>>>,
    mut object: *mut CxxVector<u8>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<CxxVector<u8>>;
    Destructible::destroy(ReferenceBinding::bind_lvalue(object));
}
pub unsafe fn allocator_destroy_91(_a0: LvalueRef<CxxAllocator<Pair>>, mut object: *mut Pair) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Pair>;
}
pub unsafe fn allocator_destroy_92(_a0: LvalueRef<CxxAllocator<i64>>, mut object: *mut i64) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i64>;
}
pub unsafe fn allocator_destroy_93(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
}
pub unsafe fn allocator_destroy_94(_a0: LvalueRef<CxxAllocator<Plain>>, mut object: *mut Plain) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Plain>;
}
pub unsafe fn allocator_destroy_95(
    _a0: LvalueRef<CxxAllocator<FromArray>>,
    mut object: *mut FromArray,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<FromArray>;
}
pub unsafe fn allocator_destroy_96(
    _a0: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut object: *mut Vec<libc::c_char>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    Destructible::destroy(ReferenceBinding::bind_lvalue(object));
}
pub unsafe fn allocator_destroy_97(
    _a0: LvalueRef<CxxAllocator<Counted>>,
    mut object: *mut Counted,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Counted>;
}
pub unsafe fn allocator_destroy_98(
    _a0: LvalueRef<CxxAllocator<*mut Chunk>>,
    mut object: *mut *mut Chunk,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<*mut Chunk>;
}
pub unsafe fn allocator_destroy_99(_a0: LvalueRef<CxxAllocator<Copied>>, mut object: *mut Copied) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Copied>;
}
pub unsafe fn allocator_operator_EqualEqual_100(
    _a0: LvalueRef<Const<CxxAllocator<CxxVector<u8>>>>,
    _a1: LvalueRef<Const<CxxAllocator<CxxVector<u8>>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<CxxVector<u8>>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<CxxVector<u8>>;
    return true;
}
pub struct OrphanRuleMarker;
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<CxxVector<u8>>,
        (*mut [u8; 3], RvalueRef<*mut u8>),
        OrphanRuleMarker,
    > for CxxVector<u8>
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<CxxVector<u8>>>,
        p: *mut CxxVector<u8>,
        __args: (*mut [u8; 3], RvalueRef<*mut u8>),
    ) {
        let (args_2, args_3) = __args;
        let a = a.as_ptr() as *mut CxxAllocator<CxxVector<u8>>;
        let args_3 = args_3.as_ptr() as *mut *mut u8;
        {
            temporary!(__tmp_19: *mut u8 = ZeroInitialization::zero_init());
            temporary!(__tmp_20: *mut u8 = ZeroInitialization::zero_init());
            &({
                let __p: *mut CxxVector<u8> = (p as *mut ::libc::c_void).cast();
                {
                    Constructor::construct(__p, ());
                    let mut __pos = (*(__p)).end();
                    CxxVector::<u8, CxxAllocator<u8>>::insert_iterators(
                        (__p).bind_lvalue(),
                        ParameterObject::bind(&raw mut __pos),
                        (temporary!(__tmp_19 = (*args_2).as_mut_ptr())).bind_parameter_object(),
                        (temporary!(__tmp_20 = *args_3)).bind_parameter_object(),
                    );
                };
                __p
            })
        };
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<Self>,
        (RvalueRef<i32>, RvalueRef<i32>),
        OrphanRuleMarker,
    > for Pair
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<Self>>,
        p: *mut Self,
        __args: (RvalueRef<i32>, RvalueRef<i32>),
    ) {
        let (args_2, args_3) = __args;
        let a = a.as_ptr() as *mut CxxAllocator<Self>;
        let args_2 = args_2.as_ptr() as *mut i32;
        let args_3 = args_3.as_ptr() as *mut i32;
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            Pair::constructor_3(__p, *args_2, *args_3);
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<Self>,
        (LvalueRef<i32>, RvalueRef<i32>),
        OrphanRuleMarker,
    > for Pair
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<Self>>,
        p: *mut Self,
        __args: (LvalueRef<i32>, RvalueRef<i32>),
    ) {
        let (args_2, args_3) = __args;
        let a = a.as_ptr() as *mut CxxAllocator<Self>;
        let args_2 = args_2.as_ptr() as *mut i32;
        let args_3 = args_3.as_ptr() as *mut i32;
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            Pair::constructor_3(__p, *args_2, *args_3);
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<CxxVector<u8>>,
        (LvalueRef<*mut u8>, RvalueRef<*mut u8>),
        OrphanRuleMarker,
    > for CxxVector<u8>
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<CxxVector<u8>>>,
        p: *mut CxxVector<u8>,
        __args: (LvalueRef<*mut u8>, RvalueRef<*mut u8>),
    ) {
        let (args_2, args_3) = __args;
        let a = a.as_ptr() as *mut CxxAllocator<CxxVector<u8>>;
        let args_2 = args_2.as_ptr() as *mut *mut u8;
        let args_3 = args_3.as_ptr() as *mut *mut u8;
        {
            temporary!(__tmp_21: *mut u8 = ZeroInitialization::zero_init());
            temporary!(__tmp_22: *mut u8 = ZeroInitialization::zero_init());
            &({
                let __p: *mut CxxVector<u8> = (p as *mut ::libc::c_void).cast();
                {
                    Constructor::construct(__p, ());
                    let mut __pos = (*(__p)).end();
                    CxxVector::<u8, CxxAllocator<u8>>::insert_iterators(
                        (__p).bind_lvalue(),
                        ParameterObject::bind(&raw mut __pos),
                        (temporary!(__tmp_21 = *args_2)).bind_parameter_object(),
                        (temporary!(__tmp_22 = *args_3)).bind_parameter_object(),
                    );
                };
                __p
            })
        };
    }
}
impl Cpp17EmplaceConstructible<CxxAllocator<Self>, (*const [i32; 3],), OrphanRuleMarker>
    for FromArray
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<Self>>,
        p: *mut Self,
        __args: (*const [i32; 3],),
    ) {
        let (args,) = __args;
        let a = a.as_ptr() as *mut CxxAllocator<Self>;
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            FromArray::constructor_1(__p, args);
            __p
        });
    }
}
impl Cpp17EmplaceConstructible<CxxAllocator<Self>, (*mut [i32; 2],), OrphanRuleMarker>
    for FromArray
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<Self>>,
        p: *mut Self,
        __args: (*mut [i32; 2],),
    ) {
        let (args,) = __args;
        let a = a.as_ptr() as *mut CxxAllocator<Self>;
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            FromArray::constructor_2(__p, args);
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<Vec<libc::c_char>>,
        (*const [libc::c_char; 4],),
        OrphanRuleMarker,
    > for Vec<libc::c_char>
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
        p: *mut Vec<libc::c_char>,
        __args: (*const [libc::c_char; 4],),
    ) {
        let (args,) = __args;
        let a = a.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
        &({
            let __p: *mut Vec<libc::c_char> = (p as *mut ::libc::c_void).cast();
            (__p).write({
                let mut __tmp_23 = { (*args).as_ptr() };
                std::slice::from_raw_parts(
                    __tmp_23,
                    (0..).take_while(|&i| *(__tmp_23).add(i) != 0).count() + 1,
                )
                .to_vec()
            });
            __p
        });
    }
}
impl Cpp17EmplaceConstructible<CxxAllocator<Self>, (RvalueRef<i32>,), OrphanRuleMarker>
    for Counted
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<Self>>,
        p: *mut Self,
        __args: (RvalueRef<i32>,),
    ) {
        let (args,) = __args;
        let a = a.as_ptr() as *mut CxxAllocator<Self>;
        let args = args.as_ptr() as *mut i32;
        &({
            let __p: *mut Self = (p as *mut ::libc::c_void).cast();
            Counted::constructor_1(__p, *args);
            __p
        });
    }
}
impl Constructor<(RvalueRef<Self>,)> for Chunk {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Chunk {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for Pair {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for Plain {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for FromArray {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for Counted {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for Copied {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        Copied::constructor_3(__return, RvalueRef::bind(args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Copied {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        Copied::constructor_2(__return, LvalueRef::bind(args));
    }
}
impl CopyAssignable for std_deque_Owner__std_allocator_Owner__ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_deque_Owner__std_allocator_Owner__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_deque_Owner__std_allocator_Owner__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_deque_Owner__std_allocator_Owner__::move_assign is never defined")
    }
}
impl CopyAssignable for std_deque_Pair__std_allocator_Pair__ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_deque_Pair__std_allocator_Pair__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_deque_Pair__std_allocator_Pair__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_deque_Pair__std_allocator_Pair__::move_assign is never defined")
    }
}
impl CopyAssignable for std_deque_int__std_allocator_int__ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_deque_int__std_allocator_int__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_deque_int__std_allocator_int__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_deque_int__std_allocator_int__::move_assign is never defined")
    }
}
impl MoveAssignable for std_unique_ptr_FromArray__std_default_delete_FromArray__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_FromArray__std_default_delete_FromArray__::move_assign is never defined"
        )
    }
}
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const all_counted_36);
}
