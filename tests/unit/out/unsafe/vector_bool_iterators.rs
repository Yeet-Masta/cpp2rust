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
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__ {
    base_: std___cpp2rust_deque_iterator_int__false_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__ {
    type DifferenceType = i64;
    type ValueType = i32;
    type Pointer = *mut i32;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_int__true__ {
    base_: std___cpp2rust_deque_iterator_int__true_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_int__true__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_int__true__ {
    type DifferenceType = i64;
    type ValueType = i32;
    type Pointer = *const i32;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
pub static mut in_place_index_0: std::cell::LazyCell<std_in_place_index_t_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_0_>::default() });
pub unsafe fn __cpp2rust_new_node_1(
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
pub unsafe fn __cpp2rust_new_element_2(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: LvalueRef<Const<i32>>,
) -> *mut i32 {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
    let args = args.as_ptr() as *const i32;
    {
        return __cpp2rust_new_node_1(LvalueRef::bind(allocator), LvalueRef::bind(args));
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_3(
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
#[is_three_way_comparable]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_deque_iterator_int__false_ {
    pub __slots_: *mut *mut i32,
    pub __mask_: usize,
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_int__false_ {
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
}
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
#[is_three_way_comparable]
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
#[is_three_way_comparable]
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
    pub unsafe fn begin_19(this: LvalueRef<Self>) -> std___cpp2rust_deque_iterator_int__false_ {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        return std_deque_int__std_allocator_int__::__iterator(
            LvalueRef::bind((this).cast_const()),
            0_usize,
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
        __cpp2rust_delete_3(LvalueRef::bind(&(*this).allocator_), value);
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
    unsafe fn __new_63_const_int_ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<i32>>,
    ) -> *mut i32 {
        let this = this.as_ptr() as *mut std_deque_int__std_allocator_int__;
        let args = args.as_ptr() as *const i32;
        return __cpp2rust_new_element_2(
            LvalueRef::bind(&(*this).allocator_),
            LvalueRef::bind(args),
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
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut l: i64 = 1_i64;
    let mut p: isize = 2_isize;
    object!(v, CxxVector<i32>, |v| Constructor::construct(
        v,
        (
            (&mut (CxxInitializerList::new(&mut ([1, 2, 3, 4,]) as *const i32, 4)))
                .bind_parameter_object(),
        )
    ));
    {
        temporary!(__tmp_0: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_1: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_2: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        libc::printf(
            c"%d %d %d\n".as_ptr() as *const libc::c_char,
            *((Indirection::indirection(
                (temporary!(
                    __tmp_0,
                    Addition::addition(
                        &raw mut __tmp_0,
                        (&mut ((v).begin())).bind_lvalue_const(),
                        (&(l as isize)).bind_lvalue_const()
                    )
                ))
                .bind_lvalue_const(),
            ))
            .as_ptr() as *mut i32),
            *((Indirection::indirection(
                (temporary!(
                    __tmp_1,
                    Addition::addition(
                        &raw mut __tmp_1,
                        (&mut ((v).begin())).bind_lvalue_const(),
                        (&(p)).bind_lvalue_const()
                    )
                ))
                .bind_lvalue_const(),
            ))
            .as_ptr() as *mut i32),
            *Subscripting::subscripting(
                (temporary!(__tmp_2 = (v).begin())).bind_lvalue_const(),
                (&(l as isize)).bind_lvalue_const(),
            )
            .as_ptr(),
        )
    };
    object!(d, std_deque_int__std_allocator_int__, |d| {
        temporary!(__tmp_4: [ i32 ; 4] = ZeroInitialization::zero_init());
        temporary!(__tmp_3: CxxInitializerList<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_5: CxxAllocator<i32> = ZeroInitialization::zero_init());
        std_deque_int__std_allocator_int__::constructor_6(
            d,
            ParameterObject::bind(temporary!(
                __tmp_3 =
                    CxxInitializerList::new(temporary!(__tmp_4 = [1, 2, 3, 4,]) as *const i32, 4)
            )),
            LvalueRef::bind(temporary!(__tmp_5 = CxxAllocator::zero_init())),
        )
    });
    {
        temporary!(__tmp_7: std___cpp2rust_deque_iterator_int__false_ = ZeroInitialization::zero_init());
        temporary!(__tmp_6: std___cpp2rust_deque_iterator_int__false_ = ZeroInitialization::zero_init());
        temporary!(__tmp_9: std___cpp2rust_deque_iterator_int__false_ = ZeroInitialization::zero_init());
        temporary!(__tmp_8: std___cpp2rust_deque_iterator_int__false_ = ZeroInitialization::zero_init());
        temporary!(__tmp_10: std___cpp2rust_deque_iterator_int__false_ = ZeroInitialization::zero_init());
        libc::printf(
            c"%d %d %d\n".as_ptr() as *const libc::c_char,
            *((std___cpp2rust_deque_iterator_int__false_::operator_deref(LvalueRef::bind(
                &(*(temporary!(
                    __tmp_6 = std___cpp2rust_deque_iterator_int__false_::operator_add(
                        LvalueRef::bind(
                            &(*(temporary!(
                                __tmp_7 = std_deque_int__std_allocator_int__::begin_19(
                                    LvalueRef::bind(&raw mut d),
                                )
                            )))
                        ),
                        l as isize,
                    )
                ))),
            )))
            .as_ptr() as *mut i32),
            *((std___cpp2rust_deque_iterator_int__false_::operator_deref(LvalueRef::bind(
                &(*(temporary!(
                    __tmp_8 = std___cpp2rust_deque_iterator_int__false_::operator_add(
                        LvalueRef::bind(
                            &(*(temporary!(
                                __tmp_9 = std_deque_int__std_allocator_int__::begin_19(
                                    LvalueRef::bind(&raw mut d),
                                )
                            )))
                        ),
                        p,
                    )
                ))),
            )))
            .as_ptr() as *mut i32),
            *((std___cpp2rust_deque_iterator_int__false_::operator_index(
                LvalueRef::bind(
                    &(*(temporary!(
                        __tmp_10 = std_deque_int__std_allocator_int__::begin_19(LvalueRef::bind(
                            &raw mut d
                        ),)
                    ))),
                ),
                1_isize,
            ))
            .as_ptr() as *mut i32),
        )
    };
    object!(b, CxxVector<bool>, |b| Constructor::construct(
        b,
        (
            (&mut (CxxInitializerList::new(&mut ([true, false, true,]) as *const bool, 3)))
                .bind_parameter_object(),
        )
    ));
    let mut i: RandomAccessIterator<bool> = (b).begin();
    {
        temporary!(__tmp_11: RandomAccessIterator<bool> = ZeroInitialization::zero_init());
        temporary!(__tmp_12: RandomAccessIterator<bool> = ZeroInitialization::zero_init());
        libc::printf(
            c"%d %d\n".as_ptr() as *const libc::c_char,
            (*(Indirection::indirection(
                (temporary!(
                    __tmp_11,
                    Addition::addition(
                        &raw mut __tmp_11,
                        (&mut i).bind_lvalue_const(),
                        (&(l as isize)).bind_lvalue_const()
                    )
                ))
                .bind_lvalue_const(),
            )
            .as_ptr())) as i32,
            (*(Indirection::indirection(
                (temporary!(
                    __tmp_12,
                    Addition::addition(
                        &raw mut __tmp_12,
                        (&mut i).bind_lvalue_const(),
                        (&(p)).bind_lvalue_const()
                    )
                ))
                .bind_lvalue_const(),
            )
            .as_ptr())) as i32,
        )
    };
    AdditionAssignment::addition_assignment(
        (&mut i).bind_lvalue(),
        (&(l as isize)).bind_lvalue_const(),
    )
    .as_ptr();
    SubtractionAssignment::subtraction_assignment(
        (&mut i).bind_lvalue(),
        (&(1_isize)).bind_lvalue_const(),
    )
    .as_ptr();
    {
        temporary!(__tmp_13: RandomAccessIterator<bool> = ZeroInitialization::zero_init());
        libc::printf(
            c"%d %ld\n".as_ptr() as *const libc::c_char,
            (*(Subscripting::subscripting(
                (&mut i).bind_lvalue_const(),
                (&(2_isize)).bind_lvalue_const(),
            )
            .as_ptr())) as i32,
            ({
                let mut __r: isize = 0;
                Subtraction::subtraction(
                    &raw mut __r,
                    (temporary!(__tmp_13 = (b).end())).bind_lvalue_const(),
                    (&mut i).bind_lvalue_const(),
                );
                __r
            }) as i64,
        )
    };
    let c: *const CxxVector<bool> = &b;
    let mut j: RandomAccessIterator<bool> = (*c).begin();
    {
        temporary!(__tmp_14: RandomAccessIterator<bool> = ZeroInitialization::zero_init());
        libc::printf(
            c"%d %d\n".as_ptr() as *const libc::c_char,
            (*Indirection::indirection(
                (temporary!(
                    __tmp_14,
                    Addition::addition(
                        &raw mut __tmp_14,
                        (&mut j).bind_lvalue_const(),
                        (&(1_isize)).bind_lvalue_const()
                    )
                ))
                .bind_lvalue_const(),
            )
            .as_ptr()) as i32,
            (*Subscripting::subscripting(
                (&mut j).bind_lvalue_const(),
                (&(((l) + (1_i64)) as isize)).bind_lvalue_const(),
            )
            .as_ptr()) as i32,
        )
    };
    return 0;
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_in_place_index_t_0_;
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
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_index_0);
}
