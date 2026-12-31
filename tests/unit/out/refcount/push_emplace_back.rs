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
#[byte_size(24)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_Pair__false__ {
    #[offset(0)]
    #[byte_size(24)]
    base_: std___cpp2rust_deque_iterator_Pair__false_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_Pair__false__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_Pair__false__ {
    type DifferenceType = isize;
    type ValueType = Pair;
    type Pointer = Ptr<Pair>;
    type Reference = LvalueRef<Pair>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_Pair__true__ {
    #[offset(0)]
    #[byte_size(24)]
    base_: std___cpp2rust_deque_iterator_Pair__true_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_Pair__true__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_Pair__true__ {
    type DifferenceType = isize;
    type ValueType = Pair;
    type Pointer = Ptr<Pair>;
    type Reference = LvalueRef<Const<Pair>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_Owner__false__ {
    #[offset(0)]
    #[byte_size(24)]
    base_: std___cpp2rust_deque_iterator_Owner__false_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_Owner__false__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_Owner__false__ {
    type DifferenceType = isize;
    type ValueType = Owner;
    type Pointer = Ptr<Owner>;
    type Reference = LvalueRef<Owner>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_Owner__true__ {
    #[offset(0)]
    #[byte_size(24)]
    base_: std___cpp2rust_deque_iterator_Owner__true_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_Owner__true__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_Owner__true__ {
    type DifferenceType = isize;
    type ValueType = Owner;
    type Pointer = Ptr<Owner>;
    type Reference = LvalueRef<Const<Owner>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__ {
    #[offset(0)]
    #[byte_size(24)]
    base_: std___cpp2rust_deque_iterator_int__false_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__ {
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
#[byte_size(24)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_int__true__ {
    #[offset(0)]
    #[byte_size(24)]
    base_: std___cpp2rust_deque_iterator_int__true_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_int__true__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_deque_iterator_int__true__ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
pub fn __cpp2rust_new_node_0(
    allocator: LvalueRef<Const<CxxAllocator<Pair>>>,
    args_1: RvalueRef<i32>,
    args_2: RvalueRef<i32>,
) -> Ptr<Pair> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<Pair as ZeroInitialization>::zero_init());
            Pair::constructor_3(__p.clone(), (args_1.read()), (args_2.read()));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_1(allocator: LvalueRef<Const<CxxAllocator<Pair>>>) -> Ptr<Pair> {
    let allocator = allocator.const_cast();
    {
        return Ptr::alloc(<Pair>::default());
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_2(
    allocator: LvalueRef<Const<CxxAllocator<Pair>>>,
    args: LvalueRef<Pair>,
) -> Ptr<Pair> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return Ptr::alloc((*args.upgrade().deref()));
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_3(
    allocator: LvalueRef<Const<CxxAllocator<Owner>>>,
    args: RvalueRef<Owner>,
) -> Ptr<Owner> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(<Owner as ZeroInitialization>::zero_init());
            Owner::constructor_3(__p.clone(), RvalueRef::bind((args).clone()));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_4(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: RvalueRef<i32>,
) -> Ptr<i32> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return Ptr::alloc((args.read()));
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_element_5(
    allocator: LvalueRef<Const<CxxAllocator<Pair>>>,
    args_1: RvalueRef<i32>,
    args_2: RvalueRef<i32>,
) -> Ptr<Pair> {
    let allocator = allocator.const_cast();
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return ({
            __cpp2rust_new_node_0(
                LvalueRef::bind((allocator).clone()),
                RvalueRef::bind((args_1).clone()),
                RvalueRef::bind((args_2).clone()),
            )
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_element_6(allocator: LvalueRef<Const<CxxAllocator<Pair>>>) -> Ptr<Pair> {
    let allocator = allocator.const_cast();
    {
        return ({ __cpp2rust_new_node_1(LvalueRef::bind((allocator).clone())) });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_element_7(
    allocator: LvalueRef<Const<CxxAllocator<Pair>>>,
    args: LvalueRef<Pair>,
) -> Ptr<Pair> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return ({
            __cpp2rust_new_node_2(
                LvalueRef::bind((allocator).clone()),
                LvalueRef::bind((args).clone()),
            )
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_element_8(
    allocator: LvalueRef<Const<CxxAllocator<Owner>>>,
    args: RvalueRef<Owner>,
) -> Ptr<Owner> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return ({
            __cpp2rust_new_node_3(
                LvalueRef::bind((allocator).clone()),
                RvalueRef::bind((args).clone()),
            )
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_element_9(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: RvalueRef<i32>,
) -> Ptr<i32> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return ({
            __cpp2rust_new_node_4(
                LvalueRef::bind((allocator).clone()),
                RvalueRef::bind((args).clone()),
            )
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_10(
    allocator: LvalueRef<Const<CxxAllocator<Pair>>>,
    mut object: Ptr<Pair>,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_delete_11(
    allocator: LvalueRef<Const<CxxAllocator<Owner>>>,
    mut object: Ptr<Owner>,
) {
    let allocator = allocator.const_cast();
    {
        {
            let __p = object;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
}
pub fn __cpp2rust_delete_12(allocator: LvalueRef<Const<CxxAllocator<i32>>>, mut object: Ptr<i32>) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_deque_iterator_Pair__false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __slots_: Ptr<Ptr<Pair>>,
    #[offset(8)]
    pub __mask_: usize,
    #[offset(16)]
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_Pair__false_ {}
impl IteratorTraits for std___cpp2rust_deque_iterator_Pair__false_ {
    type DifferenceType = isize;
    type ValueType = Pair;
    type Pointer = Ptr<Pair>;
    type Reference = LvalueRef<Pair>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_deque_iterator_Pair__true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __slots_: Ptr<Ptr<Pair>>,
    #[offset(8)]
    pub __mask_: usize,
    #[offset(16)]
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_Pair__true_ {}
impl IteratorTraits for std___cpp2rust_deque_iterator_Pair__true_ {
    type DifferenceType = isize;
    type ValueType = Pair;
    type Pointer = Ptr<Pair>;
    type Reference = LvalueRef<Const<Pair>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_deque_iterator_Owner__false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __slots_: Ptr<Ptr<Owner>>,
    #[offset(8)]
    pub __mask_: usize,
    #[offset(16)]
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_Owner__false_ {}
impl IteratorTraits for std___cpp2rust_deque_iterator_Owner__false_ {
    type DifferenceType = isize;
    type ValueType = Owner;
    type Pointer = Ptr<Owner>;
    type Reference = LvalueRef<Owner>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_deque_iterator_Owner__true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __slots_: Ptr<Ptr<Owner>>,
    #[offset(8)]
    pub __mask_: usize,
    #[offset(16)]
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_Owner__true_ {}
impl IteratorTraits for std___cpp2rust_deque_iterator_Owner__true_ {
    type DifferenceType = isize;
    type ValueType = Owner;
    type Pointer = Ptr<Owner>;
    type Reference = LvalueRef<Const<Owner>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_deque_iterator_int__false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __slots_: Ptr<Ptr<i32>>,
    #[offset(8)]
    pub __mask_: usize,
    #[offset(16)]
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_int__false_ {}
impl IteratorTraits for std___cpp2rust_deque_iterator_int__false_ {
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
#[byte_size(24)]
pub struct std___cpp2rust_deque_iterator_int__true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __slots_: Ptr<Ptr<i32>>,
    #[offset(8)]
    pub __mask_: usize,
    #[offset(16)]
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_int__true_ {}
impl IteratorTraits for std___cpp2rust_deque_iterator_int__true_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(40)]
pub struct std_deque_Pair__std_allocator_Pair__ {
    #[offset(0)]
    #[byte_size(8)]
    slots_: Ptr<Ptr<Pair>>,
    #[offset(8)]
    capacity_: usize,
    #[offset(16)]
    first_: usize,
    #[offset(24)]
    size_: usize,
    #[offset(32)]
    #[byte_size(1)]
    allocator_: CxxAllocator<Pair>,
}
impl std_deque_Pair__std_allocator_Pair__ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, slots_).write(Ptr::<Ptr<Pair>>::null());
        field!(this, capacity_).write(0_usize);
        field!(this, first_).write(0_usize);
        field!(this, size_).write(0_usize);
        field!(this, allocator_).write(CxxAllocator::zero_init());
    }
    pub fn operator_index_37(this: LvalueRef<Self>, mut i: usize) -> LvalueRef<Pair> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            (elem!(
                this.with(|__s| __s.slots_.clone()),
                (((this.with(|__s| __s.first_)).wrapping_add(i))
                    & ((this.with(|__s| __s.capacity_)).wrapping_sub(1_usize)))
            )
            .read()),
        );
    }
    pub fn front_41(this: LvalueRef<Self>) -> LvalueRef<Pair> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            ({
                std_deque_Pair__std_allocator_Pair__::operator_index_37(
                    LvalueRef::bind((this).clone()),
                    0_usize,
                )
            })
            .as_pointer(),
        );
    }
    pub fn back_43(this: LvalueRef<Self>) -> LvalueRef<Pair> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            ({
                std_deque_Pair__std_allocator_Pair__::operator_index_37(
                    LvalueRef::bind((this).clone()),
                    (this.with(|__s| __s.size_)).wrapping_sub(1_usize),
                )
            })
            .as_pointer(),
        );
    }
    pub fn pop_front(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({
            std_deque_Pair__std_allocator_Pair__::__delete(
                LvalueRef::bind(this.clone()),
                (elem!(
                    this.with(|__s| __s.slots_.clone()),
                    (this.with(|__s| __s.first_)
                        & ((this.with(|__s| __s.capacity_)).wrapping_sub(1_usize)))
                )
                .read()),
            )
        });
        field!(this, first_).with_mut(|__v| {
            __v.prefix_inc();
        });
        field!(this, size_).with_mut(|__v| {
            __v.prefix_dec();
        });
    }
    pub fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        'loop_: while (this.with(|__s| __s.size_) > 0_usize) {
            ({ std_deque_Pair__std_allocator_Pair__::pop_front(LvalueRef::bind(this.clone())) });
        }
    }
    fn __delete(this: LvalueRef<Self>, mut value: Ptr<Pair>) {
        let this = this.as_pointer();
        ({
            __cpp2rust_delete_10(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                (value).clone(),
            )
        });
    }
    fn __reserve_one(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if (this.with(|__s| __s.size_) < this.with(|__s| __s.capacity_)) {
            return;
        }
        let mut capacity: usize = if (this.with(|__s| __s.capacity_) == 0_usize) {
            8_usize
        } else {
            (this.with(|__s| __s.capacity_)).wrapping_mul(2_usize)
        };
        let mut slots: Ptr<Ptr<Pair>> = Ptr::alloc_array(
            (0..capacity)
                .map(|_| Ptr::<Pair>::null())
                .collect::<Box<[Ptr<Pair>]>>(),
        );
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < this.with(|__s| __s.size_)) {
                'for_body: {
                    elem!(slots, i).write(
                        (elem!(
                            this.with(|__s| __s.slots_.clone()),
                            (((this.with(|__s| __s.first_)).wrapping_add(i))
                                & ((this.with(|__s| __s.capacity_)).wrapping_sub(1_usize)))
                        )
                        .read()),
                    );
                }
                i.prefix_inc();
            }
        }
        this.with(|__s| __s.slots_.clone()).delete();
        field!(this, slots_).write((slots).clone());
        field!(this, capacity_).write(capacity);
        field!(this, first_).write(0_usize);
    }
    fn __link_back(this: LvalueRef<Self>, mut value: Ptr<Pair>) {
        let this = this.as_pointer();
        ({ std_deque_Pair__std_allocator_Pair__::__reserve_one(LvalueRef::bind(this.clone())) });
        elem!(
            this.with(|__s| __s.slots_.clone()),
            (((this.with(|__s| __s.first_)).wrapping_add(this.with(|__s| __s.size_)))
                & ((this.with(|__s| __s.capacity_)).wrapping_sub(1_usize)))
        )
        .write((value).clone());
        field!(this, size_).with_mut(|__v| {
            __v.prefix_inc();
        });
    }
    pub fn emplace_back_47_int_int(
        this: LvalueRef<Self>,
        args_0: RvalueRef<i32>,
        args_1: RvalueRef<i32>,
    ) -> LvalueRef<Pair> {
        let this = this.as_pointer();
        let args_0 = args_0.as_pointer();
        let args_1 = args_1.as_pointer();
        ({
            std_deque_Pair__std_allocator_Pair__::__link_back(
                LvalueRef::bind(this.clone()),
                ({
                    std_deque_Pair__std_allocator_Pair__::__new_63_int_int(
                        LvalueRef::bind(this.clone()),
                        RvalueRef::bind((args_0).clone()),
                        RvalueRef::bind((args_1).clone()),
                    )
                }),
            )
        });
        return LvalueRef::bind(
            ({ std_deque_Pair__std_allocator_Pair__::back_43(LvalueRef::bind(this.clone())) })
                .as_pointer(),
        );
    }
    pub fn emplace_back_47(this: LvalueRef<Self>) -> LvalueRef<Pair> {
        let this = this.as_pointer();
        ({
            std_deque_Pair__std_allocator_Pair__::__link_back(
                LvalueRef::bind(this.clone()),
                ({ std_deque_Pair__std_allocator_Pair__::__new_63(LvalueRef::bind(this.clone())) }),
            )
        });
        return LvalueRef::bind(
            ({ std_deque_Pair__std_allocator_Pair__::back_43(LvalueRef::bind(this.clone())) })
                .as_pointer(),
        );
    }
    pub fn emplace_back_47_struct_Pair_ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Pair>,
    ) -> LvalueRef<Pair> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        ({
            std_deque_Pair__std_allocator_Pair__::__link_back(
                LvalueRef::bind(this.clone()),
                ({
                    std_deque_Pair__std_allocator_Pair__::__new_63_struct_Pair_ref(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((args).clone()),
                    )
                }),
            )
        });
        return LvalueRef::bind(
            ({ std_deque_Pair__std_allocator_Pair__::back_43(LvalueRef::bind(this.clone())) })
                .as_pointer(),
        );
    }
    fn __new_63_int_int(
        this: LvalueRef<Self>,
        args_0: RvalueRef<i32>,
        args_1: RvalueRef<i32>,
    ) -> Ptr<Pair> {
        let this = this.as_pointer();
        let args_0 = args_0.as_pointer();
        let args_1 = args_1.as_pointer();
        return ({
            __cpp2rust_new_element_5(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                RvalueRef::bind((args_0).clone()),
                RvalueRef::bind((args_1).clone()),
            )
        });
    }
    fn __new_63(this: LvalueRef<Self>) -> Ptr<Pair> {
        let this = this.as_pointer();
        return ({ __cpp2rust_new_element_6(LvalueRef::bind(field_ptr!(this, allocator_))) });
    }
    fn __new_63_struct_Pair_ref(this: LvalueRef<Self>, args: LvalueRef<Pair>) -> Ptr<Pair> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        return ({
            __cpp2rust_new_element_7(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                LvalueRef::bind((args).clone()),
            )
        });
    }
}
impl Destructible for std_deque_Pair__std_allocator_Pair__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ std_deque_Pair__std_allocator_Pair__::clear(LvalueRef::bind(this.clone())) });
        this.with(|__s| __s.slots_.clone()).delete();
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(40)]
pub struct std_deque_Owner__std_allocator_Owner__ {
    #[offset(0)]
    #[byte_size(8)]
    slots_: Ptr<Ptr<Owner>>,
    #[offset(8)]
    capacity_: usize,
    #[offset(16)]
    first_: usize,
    #[offset(24)]
    size_: usize,
    #[offset(32)]
    #[byte_size(1)]
    allocator_: CxxAllocator<Owner>,
}
impl std_deque_Owner__std_allocator_Owner__ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, slots_).write(Ptr::<Ptr<Owner>>::null());
        field!(this, capacity_).write(0_usize);
        field!(this, first_).write(0_usize);
        field!(this, size_).write(0_usize);
        field!(this, allocator_).write(CxxAllocator::zero_init());
    }
    pub fn operator_index_37(this: LvalueRef<Self>, mut i: usize) -> LvalueRef<Owner> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            (elem!(
                this.with(|__s| __s.slots_.clone()),
                (((this.with(|__s| __s.first_)).wrapping_add(i))
                    & ((this.with(|__s| __s.capacity_)).wrapping_sub(1_usize)))
            )
            .read()),
        );
    }
    pub fn front_41(this: LvalueRef<Self>) -> LvalueRef<Owner> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            ({
                std_deque_Owner__std_allocator_Owner__::operator_index_37(
                    LvalueRef::bind((this).clone()),
                    0_usize,
                )
            })
            .as_pointer(),
        );
    }
    pub fn back_43(this: LvalueRef<Self>) -> LvalueRef<Owner> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            ({
                std_deque_Owner__std_allocator_Owner__::operator_index_37(
                    LvalueRef::bind((this).clone()),
                    (this.with(|__s| __s.size_)).wrapping_sub(1_usize),
                )
            })
            .as_pointer(),
        );
    }
    pub fn pop_front(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({
            std_deque_Owner__std_allocator_Owner__::__delete(
                LvalueRef::bind(this.clone()),
                (elem!(
                    this.with(|__s| __s.slots_.clone()),
                    (this.with(|__s| __s.first_)
                        & ((this.with(|__s| __s.capacity_)).wrapping_sub(1_usize)))
                )
                .read()),
            )
        });
        field!(this, first_).with_mut(|__v| {
            __v.prefix_inc();
        });
        field!(this, size_).with_mut(|__v| {
            __v.prefix_dec();
        });
    }
    pub fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        'loop_: while (this.with(|__s| __s.size_) > 0_usize) {
            ({ std_deque_Owner__std_allocator_Owner__::pop_front(LvalueRef::bind(this.clone())) });
        }
    }
    fn __delete(this: LvalueRef<Self>, mut value: Ptr<Owner>) {
        let this = this.as_pointer();
        ({
            __cpp2rust_delete_11(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                (value).clone(),
            )
        });
    }
    fn __reserve_one(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if (this.with(|__s| __s.size_) < this.with(|__s| __s.capacity_)) {
            return;
        }
        let mut capacity: usize = if (this.with(|__s| __s.capacity_) == 0_usize) {
            8_usize
        } else {
            (this.with(|__s| __s.capacity_)).wrapping_mul(2_usize)
        };
        let mut slots: Ptr<Ptr<Owner>> = Ptr::alloc_array(
            (0..capacity)
                .map(|_| Ptr::<Owner>::null())
                .collect::<Box<[Ptr<Owner>]>>(),
        );
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < this.with(|__s| __s.size_)) {
                'for_body: {
                    elem!(slots, i).write(
                        (elem!(
                            this.with(|__s| __s.slots_.clone()),
                            (((this.with(|__s| __s.first_)).wrapping_add(i))
                                & ((this.with(|__s| __s.capacity_)).wrapping_sub(1_usize)))
                        )
                        .read()),
                    );
                }
                i.prefix_inc();
            }
        }
        this.with(|__s| __s.slots_.clone()).delete();
        field!(this, slots_).write((slots).clone());
        field!(this, capacity_).write(capacity);
        field!(this, first_).write(0_usize);
    }
    fn __link_back(this: LvalueRef<Self>, mut value: Ptr<Owner>) {
        let this = this.as_pointer();
        ({ std_deque_Owner__std_allocator_Owner__::__reserve_one(LvalueRef::bind(this.clone())) });
        elem!(
            this.with(|__s| __s.slots_.clone()),
            (((this.with(|__s| __s.first_)).wrapping_add(this.with(|__s| __s.size_)))
                & ((this.with(|__s| __s.capacity_)).wrapping_sub(1_usize)))
        )
        .write((value).clone());
        field!(this, size_).with_mut(|__v| {
            __v.prefix_inc();
        });
    }
    pub fn emplace_back_47_struct_Owner(
        this: LvalueRef<Self>,
        args: RvalueRef<Owner>,
    ) -> LvalueRef<Owner> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        ({
            std_deque_Owner__std_allocator_Owner__::__link_back(
                LvalueRef::bind(this.clone()),
                ({
                    std_deque_Owner__std_allocator_Owner__::__new_63_struct_Owner(
                        LvalueRef::bind(this.clone()),
                        RvalueRef::bind((args).clone()),
                    )
                }),
            )
        });
        return LvalueRef::bind(
            ({ std_deque_Owner__std_allocator_Owner__::back_43(LvalueRef::bind(this.clone())) })
                .as_pointer(),
        );
    }
    fn __new_63_struct_Owner(this: LvalueRef<Self>, args: RvalueRef<Owner>) -> Ptr<Owner> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        return ({
            __cpp2rust_new_element_8(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                RvalueRef::bind((args).clone()),
            )
        });
    }
}
impl Destructible for std_deque_Owner__std_allocator_Owner__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ std_deque_Owner__std_allocator_Owner__::clear(LvalueRef::bind(this.clone())) });
        this.with(|__s| __s.slots_.clone()).delete();
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(40)]
pub struct std_deque_int__std_allocator_int__ {
    #[offset(0)]
    #[byte_size(8)]
    slots_: Ptr<Ptr<i32>>,
    #[offset(8)]
    capacity_: usize,
    #[offset(16)]
    first_: usize,
    #[offset(24)]
    size_: usize,
    #[offset(32)]
    #[byte_size(1)]
    allocator_: CxxAllocator<i32>,
}
impl std_deque_int__std_allocator_int__ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, slots_).write(Ptr::<Ptr<i32>>::null());
        field!(this, capacity_).write(0_usize);
        field!(this, first_).write(0_usize);
        field!(this, size_).write(0_usize);
        field!(this, allocator_).write(CxxAllocator::zero_init());
    }
    pub fn operator_index_37(this: LvalueRef<Self>, mut i: usize) -> LvalueRef<i32> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            (elem!(
                this.with(|__s| __s.slots_.clone()),
                (((this.with(|__s| __s.first_)).wrapping_add(i))
                    & ((this.with(|__s| __s.capacity_)).wrapping_sub(1_usize)))
            )
            .read()),
        );
    }
    pub fn front_41(this: LvalueRef<Self>) -> LvalueRef<i32> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            ({
                std_deque_int__std_allocator_int__::operator_index_37(
                    LvalueRef::bind((this).clone()),
                    0_usize,
                )
            })
            .as_pointer(),
        );
    }
    pub fn back_43(this: LvalueRef<Self>) -> LvalueRef<i32> {
        let this = this.as_pointer();
        return LvalueRef::bind(
            ({
                std_deque_int__std_allocator_int__::operator_index_37(
                    LvalueRef::bind((this).clone()),
                    (this.with(|__s| __s.size_)).wrapping_sub(1_usize),
                )
            })
            .as_pointer(),
        );
    }
    pub fn pop_front(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({
            std_deque_int__std_allocator_int__::__delete(
                LvalueRef::bind(this.clone()),
                (elem!(
                    this.with(|__s| __s.slots_.clone()),
                    (this.with(|__s| __s.first_)
                        & ((this.with(|__s| __s.capacity_)).wrapping_sub(1_usize)))
                )
                .read()),
            )
        });
        field!(this, first_).with_mut(|__v| {
            __v.prefix_inc();
        });
        field!(this, size_).with_mut(|__v| {
            __v.prefix_dec();
        });
    }
    pub fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        'loop_: while (this.with(|__s| __s.size_) > 0_usize) {
            ({ std_deque_int__std_allocator_int__::pop_front(LvalueRef::bind(this.clone())) });
        }
    }
    fn __delete(this: LvalueRef<Self>, mut value: Ptr<i32>) {
        let this = this.as_pointer();
        ({
            __cpp2rust_delete_12(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                (value).clone(),
            )
        });
    }
    fn __reserve_one(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if (this.with(|__s| __s.size_) < this.with(|__s| __s.capacity_)) {
            return;
        }
        let mut capacity: usize = if (this.with(|__s| __s.capacity_) == 0_usize) {
            8_usize
        } else {
            (this.with(|__s| __s.capacity_)).wrapping_mul(2_usize)
        };
        let mut slots: Ptr<Ptr<i32>> = Ptr::alloc_array(
            (0..capacity)
                .map(|_| Ptr::<i32>::null())
                .collect::<Box<[Ptr<i32>]>>(),
        );
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < this.with(|__s| __s.size_)) {
                'for_body: {
                    elem!(slots, i).write(
                        (elem!(
                            this.with(|__s| __s.slots_.clone()),
                            (((this.with(|__s| __s.first_)).wrapping_add(i))
                                & ((this.with(|__s| __s.capacity_)).wrapping_sub(1_usize)))
                        )
                        .read()),
                    );
                }
                i.prefix_inc();
            }
        }
        this.with(|__s| __s.slots_.clone()).delete();
        field!(this, slots_).write((slots).clone());
        field!(this, capacity_).write(capacity);
        field!(this, first_).write(0_usize);
    }
    fn __link_back(this: LvalueRef<Self>, mut value: Ptr<i32>) {
        let this = this.as_pointer();
        ({ std_deque_int__std_allocator_int__::__reserve_one(LvalueRef::bind(this.clone())) });
        elem!(
            this.with(|__s| __s.slots_.clone()),
            (((this.with(|__s| __s.first_)).wrapping_add(this.with(|__s| __s.size_)))
                & ((this.with(|__s| __s.capacity_)).wrapping_sub(1_usize)))
        )
        .write((value).clone());
        field!(this, size_).with_mut(|__v| {
            __v.prefix_inc();
        });
    }
    pub fn emplace_back_47_int(this: LvalueRef<Self>, args: RvalueRef<i32>) -> LvalueRef<i32> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        ({
            std_deque_int__std_allocator_int__::__link_back(
                LvalueRef::bind(this.clone()),
                ({
                    std_deque_int__std_allocator_int__::__new_63_int(
                        LvalueRef::bind(this.clone()),
                        RvalueRef::bind((args).clone()),
                    )
                }),
            )
        });
        return LvalueRef::bind(
            ({ std_deque_int__std_allocator_int__::back_43(LvalueRef::bind(this.clone())) })
                .as_pointer(),
        );
    }
    fn __new_63_int(this: LvalueRef<Self>, args: RvalueRef<i32>) -> Ptr<i32> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        return ({
            __cpp2rust_new_element_9(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                RvalueRef::bind((args).clone()),
            )
        });
    }
}
impl Destructible for std_deque_int__std_allocator_int__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({ std_deque_int__std_allocator_int__::clear(LvalueRef::bind(this.clone())) });
        this.with(|__s| __s.slots_.clone()).delete();
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
    }
}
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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_int_ {}
impl std_default_delete_int_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<i32>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((::std::mem::size_of::<i32>() > 0_usize), "sizeof(T) > 0");;
        p.delete();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_FromArray_ {}
impl std_default_delete_FromArray_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<FromArray>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((4usize > 0_usize), "sizeof(T) > 0");;
        p.delete();
    }
}
impl std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub fn constructor_4_1(
        this: Ptr<Self>,
        mut p: Ptr<i32>,
        _a1: LvalueRef<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>,
        _a2: TrueType,
    ) {
        let _a1 = _a1.as_pointer();
        let _a2: Value<TrueType> = Rc::new(RefCell::new(_a2));
        field!(this, pointer_).write((p).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<i32>,
}
impl std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<i32>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<i32>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_int_> =
            Rc::new(RefCell::new(<std_default_delete_int_>::default()));
        std_default_delete_int_::operator_call(LvalueRef::bind(deleter.as_pointer()), (p).clone());
    }
    pub fn __reset(this: LvalueRef<Self>, mut p: Ptr<i32>) {
        let this = this.as_pointer();
        let mut old: Ptr<i32> = this.with(|__s| __s.pointer_.clone());
        field!(this, pointer_).write((p).clone());
        if !((old).is_null()) {
            ({
                std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__destroy(
                    LvalueRef::bind(this.clone()),
                    (old).clone(),
                )
            });
        }
    }
    pub fn __assign_8_int_ptr_struct_std_default_delete_int__1(
        this: LvalueRef<Self>,
        mut p: Ptr<i32>,
        _a1: LvalueRef<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>,
    ) {
        let this = this.as_pointer();
        let _a1 = _a1.as_pointer();
        ({
            std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__reset(
                LvalueRef::bind(this.clone()),
                (p).clone(),
            )
        });
    }
}
impl Default for std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    fn default() -> Self {
        {
            std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
                pointer_: Ptr::<i32>::null(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_FromArray_ptr__std_default_delete_FromArray___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<FromArray>,
}
impl std___unique_ptr_data_FromArray_ptr__std_default_delete_FromArray___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<FromArray>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<FromArray>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_FromArray_> =
            Rc::new(RefCell::new(<std_default_delete_FromArray_>::default()));
        std_default_delete_FromArray_::operator_call(
            LvalueRef::bind(deleter.as_pointer()),
            (p).clone(),
        );
    }
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub fn constructor_1_1(this: Ptr<Self>) {
        field!(this, data_)
            .write(<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>::default());
    }
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub fn constructor_3_2(this: Ptr<Self>, mut p: Ptr<i32>) {
        std___unique_ptr_data_int_ptr__std_default_delete_int___true_::constructor_2(
            field_ptr!(this, data_),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_int__std_default_delete_int__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_int_ptr__std_default_delete_int___true_,
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub fn constructor_6(
        this: Ptr<Self>,
        other: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let other = other.as_pointer();
        std___unique_ptr_data_int_ptr__std_default_delete_int___true_::constructor_4_1(
            field_ptr!(this, data_),
            ({
                std_unique_ptr_int__std_default_delete_int__::release(LvalueRef::bind(
                    (other).clone(),
                ))
            }),
            LvalueRef::bind(field_ptr!(other, data_)),
            TrueType,
        );
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.const_cast();
        return LvalueRef::bind(this.with(|__s| __s.data_.pointer_.clone()));
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !((this.with(|__s| __s.data_.pointer_.clone())).is_null());
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<i32> {
        let this = this.as_pointer();
        let mut p: Ptr<i32> = this.with(|__s| __s.data_.pointer_.clone());
        field!(field!(this, data_), pointer_).write(Ptr::<i32>::null());
        return p;
    }
}
impl Destructible for std_unique_ptr_int__std_default_delete_int__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((this.with(|__s| __s.data_.pointer_.clone())).is_null()) {
            ({
                std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    this.with(|__s| __s.data_.pointer_.clone()),
                )
            });
        }
        field!(field!(this, data_), pointer_).write(Ptr::<i32>::null());
    }
}
impl MoveAssignable for std_unique_ptr_int__std_default_delete_int__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) -> LvalueRef<std_unique_ptr_int__std_default_delete_int__> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        ({
            std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__assign_8_int_ptr_struct_std_default_delete_int__1 ( LvalueRef::bind(field_ptr!(this , data_) ) , ( { std_unique_ptr_int__std_default_delete_int__::release ( LvalueRef::bind((other ).clone()) , ) } ) , LvalueRef ::bind ( field_ptr!(other , data_) ) , )
        });
        return LvalueRef::bind((this).clone());
    }
}
impl std_unique_ptr_FromArray__std_default_delete_FromArray__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<FromArray>) {
        std___unique_ptr_data_FromArray_ptr__std_default_delete_FromArray___true_::constructor_2(
            field_ptr!(this, data_),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_FromArray__std_default_delete_FromArray__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_FromArray_ptr__std_default_delete_FromArray___true_,
}
impl std_unique_ptr_FromArray__std_default_delete_FromArray__ {
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<FromArray> {
        let this = this.const_cast();
        return this.with(|__s| __s.data_.pointer_.clone());
    }
}
impl Destructible for std_unique_ptr_FromArray__std_default_delete_FromArray__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((this.with(|__s| __s.data_.pointer_.clone())).is_null()) {
            ({
                std___unique_ptr_data_FromArray_ptr__std_default_delete_FromArray___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    this.with(|__s| __s.data_.pointer_.clone()),
                )
            });
        }
        field!(field!(this, data_), pointer_).write(Ptr::<FromArray>::null());
    }
}
pub fn operator_eq_13(
    p: LvalueRef<Const<std_unique_ptr_int__std_default_delete_int__>>,
    mut _a1: AnyPtr,
) -> bool {
    let p = p.const_cast();
    return !({
        std_unique_ptr_int__std_default_delete_int__::to_bool(LvalueRef::bind((p).clone()))
    });
}
pub fn make_unique_14(
    __return: Ptr<std_unique_ptr_FromArray__std_default_delete_FromArray__>,
    args: Ptr<i32>,
) {
    std_unique_ptr_FromArray__std_default_delete_FromArray__::constructor_3_1(__return.clone(), {
        let __p = Ptr::alloc(<FromArray as ZeroInitialization>::zero_init());
        FromArray::constructor_1(__p.clone(), (args).clone());
        __p
    });
    return;
}
pub fn make_unique_15(
    __return: Ptr<std_unique_ptr_int__std_default_delete_int__>,
    args: RvalueRef<i32>,
) {
    let args = args.as_pointer();
    std_unique_ptr_int__std_default_delete_int__::constructor_3_2(
        __return.clone(),
        Ptr::alloc((args.read())),
    );
    return;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Chunk {
    #[offset(0)]
    pub data: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct Writer {
    #[offset(0)]
    #[byte_size(8)]
    pub output: Ptr<CxxVector<Chunk>>,
    #[offset(8)]
    #[byte_size(4)]
    pub chunk: Chunk,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(48)]
pub struct JPEGData {
    #[offset(0)]
    #[byte_size(24)]
    pub com_data: CxxVector<CxxVector<u8>>,
    #[offset(24)]
    #[byte_size(24)]
    pub app_data: CxxVector<CxxVector<u8>>,
}
impl JPEGData {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<JPEGData>) {
        let _a0 = _a0.as_pointer();
        CxxVector::construct(
            (field_ptr!(this, com_data)),
            ((field_ptr!(_a0, com_data)).bind_rvalue(),),
        );
        CxxVector::construct(
            (field_ptr!(this, app_data)),
            ((field_ptr!(_a0, app_data)).bind_rvalue(),),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        CxxVector::construct((field_ptr!(this, com_data)), ());
        CxxVector::construct((field_ptr!(this, app_data)), ());
    }
}
pub fn push_param_16(mut dest: Ptr<CxxVector<CxxVector<u8>>>) {
    {
        temporary!(__tmp_0: Value<CxxVector<u8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back(
            ((dest).clone()).bind_lvalue(),
            (temporary!(__tmp_0, CxxVector::construct((__tmp_0.as_pointer()), ()))).bind_rvalue(),
        )
    };
}
pub fn push_local_from_field_17(mut jpg: Ptr<JPEGData>, mut cond: bool) {
    let head: Value<Box<[u8]>> = Rc::new(RefCell::new(Box::<[_]>::from([1_u8, 2_u8, 3_u8])));
    let mut dest: Ptr<CxxVector<CxxVector<u8>>> = Ptr::<CxxVector<CxxVector<u8>>>::null();
    if cond {
        dest = (field_ptr!(jpg, com_data));
    } else {
        dest = (field_ptr!(jpg, app_data));
    }
    {
        temporary!(__tmp_1: Value<CxxVector<u8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back(
            ((dest).clone()).bind_lvalue(),
            (temporary!(
                __tmp_1,
                CxxVector::construct_range(
                    (__tmp_1.as_pointer()),
                    ((Rc::new(RefCell::new(head.decay()))).as_pointer()).bind_parameter_object(),
                    ((Rc::new(RefCell::new(head.decay().offset((3) as isize)))).as_pointer())
                        .bind_parameter_object(),
                    ()
                )
            ))
            .bind_rvalue(),
        )
    };
}
pub fn shrink_through_ptr_18(mut comps: Ptr<CxxVector<Chunk>>) {
    CxxVector::shrink_to_fit(((comps).clone()).bind_lvalue());
}
pub fn nested_push_move_19(mut bw: Ptr<Writer>) {
    CxxVector::push_back(
        (bw.with(|__s| __s.output.clone())).bind_lvalue(),
        (bw.with(|__s| __s.chunk)),
    );
}
pub fn emplace_local_from_field_20(mut jpg: Ptr<JPEGData>, mut cond: bool) {
    let head: Value<Box<[u8]>> = Rc::new(RefCell::new(Box::<[_]>::from([1_u8, 2_u8, 3_u8])));
    let mut dest: Ptr<CxxVector<CxxVector<u8>>> = Ptr::<CxxVector<CxxVector<u8>>>::null();
    if cond {
        dest = (field_ptr!(jpg, com_data));
    } else {
        dest = (field_ptr!(jpg, app_data));
    }
    CxxVector::emplace_back(
        ((dest).clone()).bind_lvalue(),
        (
            head.decay(),
            <RvalueRef<Ptr<u8>>>::bind(
                (Rc::new(RefCell::new(head.decay().offset((3) as isize)))).as_pointer(),
            ),
        ),
    );
}
pub fn nested_emplace_move_21(mut bw: Ptr<Writer>) {
    CxxVector::emplace_back(
        (bw.with(|__s| __s.output.clone())).bind_lvalue(),
        bw.with(|__s| __s.chunk),
    );
}
pub fn self_ref_push_22(mut comps: Ptr<CxxVector<Chunk>>) {
    CxxVector::push_back(
        ((comps).clone()).bind_lvalue(),
        ({ (*({ (*comps.upgrade().deref()).front() }).upgrade().deref()) }),
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct Pair {
    #[offset(0)]
    pub first: i32,
    #[offset(4)]
    pub second: i32,
}
impl Pair {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut a: i32) {
        field!(this, first).write(a);
        field!(this, second).write(0);
    }
    pub fn constructor_3(this: Ptr<Self>, mut a: i32, mut b: i32) {
        field!(this, first).write(a);
        field!(this, second).write((b * 2));
    }
}
impl Default for Pair {
    fn default() -> Self {
        {
            Pair {
                first: -1_i32,
                second: -1_i32,
            }
        }
    }
}
pub fn emplace_ctor_args_23(mut pairs: Ptr<CxxVector<Pair>>) {
    CxxVector::emplace_back(((pairs).clone()).bind_lvalue(), <Pair>::default());
    CxxVector::emplace_back(((pairs).clone()).bind_lvalue(), {
        let __v: Value<Pair> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        Pair::constructor_2(__v.as_pointer(), 3);
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    });
    CxxVector::emplace_back(
        ((pairs).clone()).bind_lvalue(),
        (
            <RvalueRef<i32>>::bind((Rc::new(RefCell::new(4))).as_pointer()),
            <RvalueRef<i32>>::bind((Rc::new(RefCell::new(5))).as_pointer()),
        ),
    );
}
pub fn emplace_reads_last_24(mut pairs: Ptr<CxxVector<Pair>>) {
    let k: Value<i32> = Rc::new(RefCell::new(5));
    CxxVector::emplace_back(
        ((pairs).clone()).bind_lvalue(),
        (
            <LvalueRef<i32>>::bind(k.as_pointer()),
            <RvalueRef<i32>>::bind(
                ({ Rc::new(RefCell::new((*k.borrow_mut()).postfix_inc())) }).as_pointer(),
            ),
        ),
    );
}
pub fn emplace_deque_25(mut queue: Ptr<std_deque_Pair__std_allocator_Pair__>) {
    {
        temporary!(__tmp_2: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_2 = Rc::new(RefCell::new(6)));
            temporary!(__tmp_3 = Rc::new(RefCell::new(7)));
            std_deque_Pair__std_allocator_Pair__::emplace_back_47_int_int(
                LvalueRef::bind((queue).clone()),
                RvalueRef::bind(__tmp_2.as_pointer()),
                RvalueRef::bind(__tmp_3.as_pointer()),
            )
        })
    };
    ({ std_deque_Pair__std_allocator_Pair__::emplace_back_47(LvalueRef::bind((queue).clone())) });
}
pub fn emplace_deque_self_read_26(queue: LvalueRef<std_deque_Pair__std_allocator_Pair__>) {
    let queue = queue.as_pointer();
    ({
        std_deque_Pair__std_allocator_Pair__::emplace_back_47_struct_Pair_ref(
            LvalueRef::bind((queue).clone()),
            LvalueRef::bind(
                ({
                    std_deque_Pair__std_allocator_Pair__::front_41(LvalueRef::bind((queue).clone()))
                })
                .as_pointer(),
            ),
        )
    });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(8)]
pub struct Owner {
    #[offset(0)]
    #[byte_size(8)]
    pub value: std_unique_ptr_int__std_default_delete_int__,
}
impl Owner {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Owner>) {
        let _a0 = _a0.as_pointer();
        std_unique_ptr_int__std_default_delete_int__::constructor_6(
            field_ptr!(this, value),
            RvalueRef::bind(field_ptr!(_a0, value)),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_unique_ptr_int__std_default_delete_int__::constructor_1_1(field_ptr!(this, value));
    }
}
pub fn emplace_deque_self_move_27(queue: LvalueRef<std_deque_Owner__std_allocator_Owner__>) {
    let queue = queue.as_pointer();
    ({
        std_deque_Owner__std_allocator_Owner__::emplace_back_47_struct_Owner(
            LvalueRef::bind((queue).clone()),
            RvalueRef::bind(
                ({
                    std_deque_Owner__std_allocator_Owner__::front_41(LvalueRef::bind(
                        (queue).clone(),
                    ))
                })
                .as_pointer(),
            ),
        )
    });
}
pub fn emplace_scalar_28(mut values: Ptr<CxxVector<i64>>, mut x: i32) {
    CxxVector::emplace_back(((values).clone()).bind_lvalue(), 0_i64);
    CxxVector::emplace_back(((values).clone()).bind_lvalue(), (x as i64));
}
pub fn emplace_ref_through_ptr_29(mut pairs: Ptr<CxxVector<Pair>>) {
    let p: Ptr<Pair> = CxxVector::emplace_back(
        ((pairs).clone()).bind_lvalue(),
        (
            <RvalueRef<i32>>::bind((Rc::new(RefCell::new(1))).as_pointer()),
            <RvalueRef<i32>>::bind((Rc::new(RefCell::new(2))).as_pointer()),
        ),
    );
    field!(p, second).write(3);
    {
        field!(
            CxxVector::emplace_back(((pairs).clone()).bind_lvalue(), {
                let __v: Value<Pair> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                Pair::constructor_2(__v.as_pointer(), 4);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }),
            second
        )
        .with_mut(|__v| *__v = *__v + 1)
    };
}
pub fn emplace_addr_30(values: LvalueRef<CxxVector<i32>>) -> Ptr<i32> {
    let values = values.as_pointer();
    return (CxxVector::emplace_back(((values).clone()).bind_lvalue(), 9));
}
pub fn emplace_self_reads_31(mut values: Ptr<CxxVector<i64>>, mut pairs: Ptr<CxxVector<Pair>>) {
    CxxVector::emplace_back(((values).clone()).bind_lvalue(), {
        (((*values.upgrade().deref()).size()) as i64)
    });
    CxxVector::emplace_back(((pairs).clone()).bind_lvalue(), {
        (*({ (*pairs.upgrade().deref()).element((0_usize)) })
            .upgrade()
            .deref())
    });
    CxxVector::emplace_back(
        ((pairs).clone()).bind_lvalue(),
        (
            <LvalueRef<i32>>::bind(field_ptr!(({ (*pairs.upgrade().deref()).back() }), first)),
            <RvalueRef<i32>>::bind(
                ({ Rc::new(RefCell::new((((*pairs.upgrade().deref()).size()) as i32))) })
                    .as_pointer(),
            ),
        ),
    );
}
pub fn emplace_ref_self_read_32(values: LvalueRef<CxxVector<i64>>) -> LvalueRef<i64> {
    let values = values.as_pointer();
    return LvalueRef::bind(CxxVector::emplace_back(
        ((values).clone()).bind_lvalue(),
        (({ (*values.upgrade().deref()).front() }).read()),
    ));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct Bytes {
    #[offset(0)]
    #[byte_size(24)]
    pub v: CxxVector<CxxVector<u8>>,
    #[offset(24)]
    #[byte_size(3)]
    #[array_len(3)]
    pub b: Box<[u8]>,
}
impl Bytes {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Bytes>) {
        let _a0 = _a0.as_pointer();
        CxxVector::construct((field_ptr!(this, v)), ((field_ptr!(_a0, v)).bind_rvalue(),));
        field!(this, b).write(Box::<[_]>::from(std::array::from_fn::<_, 3, _>(
            |__i: usize| (*_a0.upgrade().deref()).b[(__i) as usize],
        )));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        CxxVector::construct((field_ptr!(this, v)), ());
        field!(this, b).write((0..3).map(|_| 0_u8).collect::<Box<[u8]>>());
    }
}
pub fn emplace_from_element_33(mut v: Ptr<CxxVector<CxxVector<u8>>>) {
    let p: Value<Ptr<u8>> = Rc::new(RefCell::new(
        ({
            (*({ (*v.upgrade().deref()).element((0_usize)) })
                .upgrade()
                .deref())
            .data()
        }),
    ));
    CxxVector::emplace_back(
        ((v).clone()).bind_lvalue(),
        (
            <LvalueRef<Ptr<u8>>>::bind(p.as_pointer()),
            <RvalueRef<Ptr<u8>>>::bind(
                (Rc::new(RefCell::new((*p.borrow()).offset((3) as isize)))).as_pointer(),
            ),
        ),
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(24)]
pub struct Plain {
    #[offset(0)]
    pub a: i32,
    #[offset(8)]
    #[byte_size(16)]
    #[array_len(2)]
    pub b: Box<[f64]>,
}
pub fn emplace_plain_34(mut v: Ptr<CxxVector<Plain>>) {
    let mut p: Plain = Plain {
        a: 1,
        b: Box::<[_]>::from([2_f64, 3_f64]),
    };
    CxxVector::emplace_back(((v).clone()).bind_lvalue(), (p).clone());
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct FromArray {
    #[offset(0)]
    pub n: i32,
}
impl FromArray {
    pub fn constructor_1(this: Ptr<Self>, a: Ptr<i32>) {
        field!(this, n).write(0);
        {
            let __begin1: Value<Ptr<i32>> = Rc::new(RefCell::new((a).clone()));
            let __end1: Value<Ptr<i32>> = Rc::new(RefCell::new(a.offset((3_i64) as isize)));
            'loop_: for _ in Iterator::new(
                (__begin1.as_pointer()).bind_lvalue(),
                (__end1.as_pointer()).bind_lvalue_const(),
            ) {
                let mut x: i32 = ((*__begin1.borrow()).read());
                {
                    field!(this, n).with_mut(|__v| *__v = *__v + x)
                };
            }
        }
    }
    pub fn constructor_2(this: Ptr<Self>, a: Ptr<i32>) {
        field!(this, n).write((elem!(a, 0).read()));
        elem!(a, 0).write(0);
    }
}
pub fn emplace_from_arrays_35() {
    let constant: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([4, 5, 6])));
    let array: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([7, 8])));
    object!(mut v, (CxxVector<FromArray>), |v| CxxVector::construct(
        (v),
        ()
    ));
    CxxVector::emplace_back((&mut v), (constant.decay(),));
    CxxVector::emplace_back((&mut v), (array.decay(), OverloadMarker::<1>));
    assert!(
        ({
            ((v).element((0_usize)).with(|__s| __s.n) == 15)
                && ((v).element((1_usize)).with(|__s| __s.n) == 7)
                && ((*array.borrow())[(0) as usize] == 0)
        })
    );
    {
        temporary!(__tmp_4: Value<std_unique_ptr_FromArray__std_default_delete_FromArray__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (({
                std_unique_ptr_FromArray__std_default_delete_FromArray__::operator_arrow(
                    LvalueRef::bind(temporary!(
                        __tmp_4,
                        ({ make_unique_14(__tmp_4.as_pointer(), constant.decay(),) })
                    )),
                )
            })
            .with(|__s| __s.n)
                == 15)
        )
    };
    object!(mut strings, (CxxVector<Vec<i8>>), |strings| {
        CxxVector::construct((strings), ())
    });
    CxxVector::emplace_back((&mut strings), (Ptr::<i8>::from_string_literal(b"abc"),));
    assert!(
        ({
            match ((strings).element((0_usize)),) {
                (__tmp_5,) => (Ptr::<i8>::from_string_literal(b"abc")).with_c_str(|__s| {
                    (*__tmp_5.upgrade().deref())
                        [..(*__tmp_5.upgrade().deref()).len().saturating_sub(1)]
                        == *__s
                }),
            }
        })
    );
}
libcc2rs::shared_static!(
    pub static all_counted_36: Value<Ptr<CxxVector<Counted>>> =
        Rc::new(RefCell::new(Ptr::<CxxVector<Counted>>::null()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct Counted {
    #[offset(0)]
    pub seen: usize,
}
impl Counted {
    pub fn constructor_1(this: Ptr<Self>, mut _a0: i32) {
        field!(this, seen).write(
            (*(*all_counted_36.with(Value::clone).borrow())
                .upgrade()
                .deref())
            .size(),
        );
    }
}
impl Counted {}
pub fn emplace_counted_37(mut v: Ptr<CxxVector<Counted>>) {
    CxxVector::emplace_back(
        ((v).clone()).bind_lvalue(),
        (<RvalueRef<i32>>::bind(
            (Rc::new(RefCell::new(1))).as_pointer(),
        ),),
    );
}
pub fn emplace_from_sibling_38(mut s: Ptr<Bytes>) {
    let p: Value<Ptr<u8>> = Rc::new(RefCell::new(array_field_ptr!(s, b)));
    let mut v: Ptr<CxxVector<CxxVector<u8>>> = (field_ptr!(s, v));
    CxxVector::emplace_back(
        ((v).clone()).bind_lvalue(),
        (
            <LvalueRef<Ptr<u8>>>::bind(p.as_pointer()),
            <RvalueRef<Ptr<u8>>>::bind(
                (Rc::new(RefCell::new((*p.borrow()).offset((3) as isize)))).as_pointer(),
            ),
        ),
    );
}
pub fn push_addresses_39(
    mut dest: Ptr<CxxVector<Ptr<Chunk>>>,
    chunks: LvalueRef<CxxVector<Chunk>>,
) {
    let chunks = chunks.as_pointer();
    {
        let __begin1: Value<RandomAccessIterator<Chunk>> =
            Rc::new(RefCell::new((*chunks.upgrade().deref()).begin()));
        let __end1: Value<RandomAccessIterator<Chunk>> =
            Rc::new(RefCell::new((*chunks.upgrade().deref()).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let chunk: Ptr<Chunk> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            CxxVector::push_back(((dest).clone()).bind_lvalue(), ((chunk).clone()));
        }
    }
}
pub fn push_values_40(v: LvalueRef<CxxVector<i32>>) {
    let v = v.as_pointer();
    let mut x: i32 = 3;
    CxxVector::push_back(((v).clone()).bind_lvalue(), (x));
    CxxVector::emplace_back(((v).clone()).bind_lvalue(), x);
    CxxVector::push_back(((v).clone()).bind_lvalue(), (5));
    {
        temporary!(__tmp_6: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::insert(
            ((v).clone()).bind_lvalue(),
            (temporary!(
                __tmp_6,
                Constructor::construct(
                    (__tmp_6.as_pointer()),
                    (
                        (({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer())
                            .bind_lvalue_const(),
                    )
                )
            ))
            .bind_parameter_object(),
            (x),
        )
    };
    {
        temporary!(__tmp_9: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_8: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_7: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::insert(
            ((v).clone()).bind_lvalue(),
            (temporary!(
                __tmp_7,
                Constructor::construct(
                    (__tmp_7.as_pointer()),
                    ((temporary!(__tmp_8, {
                        let __n: Value<isize> = Rc::new(RefCell::new((1_isize)));
                        Addition::addition(
                            (__tmp_8.as_pointer()),
                            (temporary!(
                                __tmp_9 = Rc::new(RefCell::new((*v.upgrade().deref()).begin()))
                            ))
                            .bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                    }))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (9),
        )
    };
    let mut chunk: Chunk = Chunk { data: x };
    object!(mut chunks, (CxxVector<Chunk>), |chunks| {
        CxxVector::construct((chunks), ())
    });
    CxxVector::push_back((&mut chunks), (chunk));
    CxxVector::push_back((&mut chunks), (Chunk { data: 4 }));
    assert!(
        (((chunks).element((0_usize)).with(|__s| __s.data) == 3)
            && ((chunks).element((1_usize)).with(|__s| __s.data) == 4))
    );
}
pub fn push_self_reads_41(mut v: Ptr<CxxVector<i32>>) {
    CxxVector::push_back(
        ((v).clone()).bind_lvalue(),
        ({ (((*v.upgrade().deref()).size()) as i32) }),
    );
    CxxVector::push_back(
        ((v).clone()).bind_lvalue(),
        (if (*v.upgrade().deref()).empty() { 1 } else { 2 }),
    );
    CxxVector::push_back(
        ((v).clone()).bind_lvalue(),
        (({ (*v.upgrade().deref()).back() }).read()),
    );
    {
        temporary!(__tmp_10: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::insert(
            ((v).clone()).bind_lvalue(),
            (temporary!(
                __tmp_10,
                Constructor::construct(
                    (__tmp_10.as_pointer()),
                    (
                        (({ Rc::new(RefCell::new((*v.upgrade().deref()).begin())) }).as_pointer())
                            .bind_lvalue_const(),
                    )
                )
            ))
            .bind_parameter_object(),
            ({ (({ (*v.upgrade().deref()).front() }).read()) } + {
                (({ (*v.upgrade().deref()).element((1_usize)) }).read())
            }),
        )
    };
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(4)]
pub struct Copied {
    #[offset(0)]
    pub n: i32,
}
impl Copied {
    pub fn constructor_1(this: Ptr<Self>, mut x: i32) {
        field!(this, n).write(x);
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<Copied>>) {
        let o = o.const_cast();
        field!(this, n).write((o.with(|__s| __s.n) + 1));
    }
    pub fn constructor_3(this: Ptr<Self>, o: RvalueRef<Copied>) {
        let o = o.as_pointer();
        field!(this, n).write((o.with(|__s| __s.n) + 10));
    }
}
pub fn push_copied_42() {
    object!(mut v, (CxxVector<Copied>), |v| CxxVector::construct(
        (v),
        ()
    ));
    CxxVector::reserve((&mut v), (3_usize));
    object!(c, Copied::constructor_1(1));
    CxxVector::push_back((&mut v), (c.as_pointer()).bind_lvalue_const());
    {
        temporary!(__tmp_11: Value<Copied > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back(
            (&mut v),
            (temporary!(__tmp_11, Copied::constructor_1(__tmp_11.as_pointer(), 2))).bind_rvalue(),
        )
    };
    CxxVector::push_back((&mut v), (c.as_pointer()).bind_rvalue());
    assert!(
        (((v).element((0_usize)).with(|__s| __s.n) == 2)
            && ((v).element((1_usize)).with(|__s| __s.n) == 12)
            && ((v).element((2_usize)).with(|__s| __s.n) == 11))
    );
}
pub fn fill_scalars_43() {
    let mut x: i32 = 4;
    object!(v, (CxxVector<i32>), |v| CxxVector::construct(
        (v.clone()),
        ((3_usize), (x))
    ));
    CxxVector::resize_value((v.as_pointer()).bind_lvalue(), (5_usize), (x));
    x = 8;
    {
        temporary!(__tmp_14: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_13: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_12: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::insert_fill(
            (v.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_12,
                Constructor::construct(
                    (__tmp_12.as_pointer()),
                    ((temporary!(__tmp_13, {
                        let __n: Value<isize> = Rc::new(RefCell::new((1_isize)));
                        Addition::addition(
                            (__tmp_13.as_pointer()),
                            (temporary!(__tmp_14 = Rc::new(RefCell::new((*v.borrow()).begin()))))
                                .bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                    }))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (2_usize),
            (x),
        )
    };
    assert!(
        ({
            ((*v.borrow()).size() == 7_usize)
                && ((({ (*v.borrow()).element((0_usize)) }).read()) == 4)
                && ((({ (*v.borrow()).element((1_usize)) }).read()) == 8)
                && ((({ (*v.borrow()).element((2_usize)) }).read()) == 8)
                && ((({ (*v.borrow()).element((6_usize)) }).read()) == 4)
        })
    );
    CxxVector::assign_fill((v.as_pointer()).bind_lvalue(), (2_usize), (x));
    CxxVector::resize_value(
        (v.as_pointer()).bind_lvalue(),
        (4_usize),
        (({ (*v.borrow()).element((1_usize)) }).read()),
    );
    assert!(
        ({
            ((*v.borrow()).size() == 4_usize)
                && ((({ (*v.borrow()).element((0_usize)) }).read()) == 8)
                && ((({ (*v.borrow()).element((3_usize)) }).read()) == 8)
        })
    );
}
pub fn sum_const_parameter_44(v: ParameterObject<CxxVector<i32>>) -> i32 {
    let v = v.const_cast();
    let mut sum: i32 = 0;
    {
        let mut i: usize = 0_usize;
        'loop_: while (i < (*v.upgrade().deref()).size()) {
            'for_body: {
                sum += (({ (*v.upgrade().deref()).element((i)) }).read());
            }
            i.prefix_inc();
        }
    }
    return sum;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(vecs, (CxxVector<CxxVector<u8>>), |vecs| {
        CxxVector::construct((vecs.clone()), ())
    });
    ({ push_param_16((vecs.as_pointer())) });
    assert!(({ ((*vecs.borrow()).size() == 1_usize) }));
    assert!(({ (*({ (*vecs.borrow()).element((0_usize)) }).upgrade().deref()).empty() }));
    object!(jpg, JPEGData::constructor_1());
    ({ push_local_from_field_17((jpg.as_pointer()), true) });
    assert!(({ (((*jpg.borrow()).com_data).size() == 1_usize) }));
    assert!(
        ({
            ((*({ ((*jpg.borrow()).com_data).element((0_usize)) })
                .upgrade()
                .deref())
            .size()
                == 3_usize)
        })
    );
    assert!(
        (((({
            (*({ ((*jpg.borrow()).com_data).element((0_usize)) })
                .upgrade()
                .deref())
            .element((0_usize))
        })
        .read()) as i32)
            == 1)
    );
    assert!(
        (((({
            (*({ ((*jpg.borrow()).com_data).element((0_usize)) })
                .upgrade()
                .deref())
            .element((1_usize))
        })
        .read()) as i32)
            == 2)
    );
    assert!(
        (((({
            (*({ ((*jpg.borrow()).com_data).element((0_usize)) })
                .upgrade()
                .deref())
            .element((2_usize))
        })
        .read()) as i32)
            == 3)
    );
    assert!(({ ((*jpg.borrow()).app_data).empty() }));
    object!(chunks, (CxxVector<Chunk>), |chunks| CxxVector::construct(
        (chunks.clone()),
        ()
    ));
    ({ shrink_through_ptr_18((chunks.as_pointer())) });
    assert!(({ (*chunks.borrow()).empty() }));
    let w: Value<Writer> = Rc::new(RefCell::new(<Writer>::default()));
    (*w.borrow_mut()).chunk.data = 42;
    (*w.borrow_mut()).output = (chunks.as_pointer());
    ({ nested_push_move_19((w.as_pointer())) });
    assert!(({ ((*chunks.borrow()).size() == 1_usize) }));
    assert!((({ (*chunks.borrow()).element((0_usize)) }).with(|__s| __s.data) == 42));
    ({ emplace_local_from_field_20((jpg.as_pointer()), false) });
    assert!(({ (((*jpg.borrow()).app_data).size() == 1_usize) }));
    assert!(
        ({
            ((*({ ((*jpg.borrow()).app_data).element((0_usize)) })
                .upgrade()
                .deref())
            .size()
                == 3_usize)
        })
    );
    assert!(
        (((({
            (*({ ((*jpg.borrow()).app_data).element((0_usize)) })
                .upgrade()
                .deref())
            .element((0_usize))
        })
        .read()) as i32)
            == 1)
    );
    assert!(
        (((({
            (*({ ((*jpg.borrow()).app_data).element((0_usize)) })
                .upgrade()
                .deref())
            .element((2_usize))
        })
        .read()) as i32)
            == 3)
    );
    assert!(({ (((*jpg.borrow()).com_data).size() == 1_usize) }));
    (*w.borrow_mut()).chunk.data = 99;
    (*w.borrow_mut()).output = (chunks.as_pointer());
    ({ nested_emplace_move_21((w.as_pointer())) });
    assert!(({ ((*chunks.borrow()).size() == 2_usize) }));
    assert!((({ (*chunks.borrow()).element((1_usize)) }).with(|__s| __s.data) == 99));
    ({ self_ref_push_22((chunks.as_pointer())) });
    assert!(({ ((*chunks.borrow()).size() == 3_usize) }));
    assert!((({ (*chunks.borrow()).element((2_usize)) }).with(|__s| __s.data) == 42));
    object!(reserved, (CxxVector<Chunk>), |reserved| {
        CxxVector::construct((reserved.clone()), ())
    });
    CxxVector::reserve((reserved.as_pointer()).bind_lvalue(), (2_usize));
    CxxVector::push_back(
        (reserved.as_pointer()).bind_lvalue(),
        ({
            (*({ (*chunks.borrow()).element((1_usize)) })
                .upgrade()
                .deref())
        }),
    );
    ({ self_ref_push_22((reserved.as_pointer())) });
    assert!(({ ((*reserved.borrow()).size() == 2_usize) }));
    assert!(
        ((({ (*reserved.borrow()).element((0_usize)) }).with(|__s| __s.data) == 99)
            && (({ (*reserved.borrow()).element((1_usize)) }).with(|__s| __s.data) == 99))
    );
    object!(pairs, (CxxVector<Pair>), |pairs| CxxVector::construct(
        (pairs.clone()),
        ()
    ));
    ({ emplace_ctor_args_23((pairs.as_pointer())) });
    assert!(({ ((*pairs.borrow()).size() == 3_usize) }));
    assert!(
        ((({ (*pairs.borrow()).element((0_usize)) }).with(|__s| __s.first) == -1_i32)
            && (({ (*pairs.borrow()).element((0_usize)) }).with(|__s| __s.second) == -1_i32))
    );
    assert!(
        ((({ (*pairs.borrow()).element((1_usize)) }).with(|__s| __s.first) == 3)
            && (({ (*pairs.borrow()).element((1_usize)) }).with(|__s| __s.second) == 0))
    );
    assert!(
        ((({ (*pairs.borrow()).element((2_usize)) }).with(|__s| __s.first) == 4)
            && (({ (*pairs.borrow()).element((2_usize)) }).with(|__s| __s.second) == 10))
    );
    ({ emplace_reads_last_24((pairs.as_pointer())) });
    assert!(
        ((({ (*pairs.borrow()).element((3_usize)) }).with(|__s| __s.first) == 6)
            && (({ (*pairs.borrow()).element((3_usize)) }).with(|__s| __s.second) == 10))
    );
    object!(queue, std_deque_Pair__std_allocator_Pair__::constructor_1());
    ({ emplace_deque_25((queue.as_pointer())) });
    assert!(
        ((({
            std_deque_Pair__std_allocator_Pair__::front_41(LvalueRef::bind(queue.as_pointer()))
        })
        .as_pointer()
        .with(|__s| __s.first)
            == 6)
            && (({
                std_deque_Pair__std_allocator_Pair__::front_41(LvalueRef::bind(queue.as_pointer()))
            })
            .as_pointer()
            .with(|__s| __s.second)
                == 14))
    );
    assert!(
        ((({
            std_deque_Pair__std_allocator_Pair__::back_43(LvalueRef::bind(queue.as_pointer()))
        })
        .as_pointer()
        .with(|__s| __s.first)
            == -1_i32)
            && (({
                std_deque_Pair__std_allocator_Pair__::back_43(LvalueRef::bind(queue.as_pointer()))
            })
            .as_pointer()
            .with(|__s| __s.second)
                == -1_i32))
    );
    ({ emplace_deque_self_read_26(LvalueRef::bind(queue.as_pointer())) });
    assert!(
        ((({
            std_deque_Pair__std_allocator_Pair__::back_43(LvalueRef::bind(queue.as_pointer()))
        })
        .as_pointer()
        .with(|__s| __s.first)
            == 6)
            && (({
                std_deque_Pair__std_allocator_Pair__::back_43(LvalueRef::bind(queue.as_pointer()))
            })
            .as_pointer()
            .with(|__s| __s.second)
                == 14))
    );
    object!(
        owners,
        std_deque_Owner__std_allocator_Owner__::constructor_1()
    );
    {
        temporary!(__tmp_16: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_15: Value<Owner > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_15, {
                ({
                    temporary!(__tmp_16 = Rc::new(RefCell::new(3)));
                    make_unique_15(
                        field_ptr!(__tmp_15.as_pointer(), value),
                        RvalueRef::bind(__tmp_16.as_pointer()),
                    )
                });
            });
            std_deque_Owner__std_allocator_Owner__::emplace_back_47_struct_Owner(
                LvalueRef::bind(owners.as_pointer()),
                RvalueRef::bind(__tmp_15.as_pointer()),
            )
        })
    };
    ({ emplace_deque_self_move_27(LvalueRef::bind(owners.as_pointer())) });
    assert!(
        (({
            operator_eq_13(
                LvalueRef::bind(field_ptr!(
                    ({
                        std_deque_Owner__std_allocator_Owner__::front_41(LvalueRef::bind(
                            owners.as_pointer(),
                        ))
                    })
                    .as_pointer(),
                    value
                )),
                Ptr::<()>::null().to_any(),
            )
        }) && ((({
            std_unique_ptr_int__std_default_delete_int__::operator_deref(LvalueRef::bind(
                field_ptr!(
                    ({
                        std_deque_Owner__std_allocator_Owner__::back_43(LvalueRef::bind(
                            owners.as_pointer(),
                        ))
                    })
                    .as_pointer(),
                    value
                ),
            ))
        })
        .as_pointer()
        .read())
            == 3))
    );
    object!(values, (CxxVector<i64>), |values| CxxVector::construct(
        (values.clone()),
        ()
    ));
    ({ emplace_scalar_28((values.as_pointer()), 7) });
    assert!(({ ((*values.borrow()).size() == 2_usize) }));
    assert!(((({ (*values.borrow()).element((0_usize)) }).read()) == 0_i64));
    assert!(((({ (*values.borrow()).element((1_usize)) }).read()) == 7_i64));
    object!(ints, (CxxVector<i32>), |ints| CxxVector::construct(
        (ints.clone()),
        ()
    ));
    CxxVector::emplace_back((ints.as_pointer()).bind_lvalue(), 0);
    let r: Ptr<i32> = CxxVector::emplace_back((ints.as_pointer()).bind_lvalue(), 1);
    r.write(5);
    let mut q: Ptr<i32> = ({ emplace_addr_30(LvalueRef::bind(ints.as_pointer())) });
    {
        q.with_mut(|__v| *__v = *__v + 1)
    };
    assert!(
        ({
            ((*ints.borrow()).size() == 3_usize)
                && ((({ (*ints.borrow()).element((1_usize)) }).read()) == 5)
                && ((({ (*ints.borrow()).element((2_usize)) }).read()) == 10)
        })
    );
    object!(
        ints_queue,
        std_deque_int__std_allocator_int__::constructor_1()
    );
    {
        temporary!(__tmp_17: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            ({
                temporary!(__tmp_17 = Rc::new(RefCell::new(2)));
                std_deque_int__std_allocator_int__::emplace_back_47_int(
                    LvalueRef::bind(ints_queue.as_pointer()),
                    RvalueRef::bind(__tmp_17.as_pointer()),
                )
            })
            .as_pointer()
            .with_mut(|__v| *__v = *__v + 3)
        }
    };
    assert!(
        ((({
            std_deque_int__std_allocator_int__::front_41(LvalueRef::bind(ints_queue.as_pointer()))
        })
        .as_pointer()
        .read())
            == 5)
    );
    object!(more_pairs, (CxxVector<Pair>), |more_pairs| {
        CxxVector::construct((more_pairs.clone()), ())
    });
    ({ emplace_ref_through_ptr_29((more_pairs.as_pointer())) });
    assert!(
        ((({ (*more_pairs.borrow()).element((0_usize)) }).with(|__s| __s.first) == 1)
            && (({ (*more_pairs.borrow()).element((0_usize)) }).with(|__s| __s.second) == 3))
    );
    assert!(
        ((({ (*more_pairs.borrow()).element((1_usize)) }).with(|__s| __s.first) == 4)
            && (({ (*more_pairs.borrow()).element((1_usize)) }).with(|__s| __s.second) == 1))
    );
    object!(self_values, (CxxVector<i64>), |self_values| {
        CxxVector::construct(
            (self_values.clone()),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                ((Rc::new(RefCell::new(Box::<[_]>::from([7_i64])))).decay()),
                1,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        )
    });
    object!(self_pairs, (CxxVector<Pair>), |self_pairs| {
        CxxVector::construct((self_pairs.clone()), ())
    });
    CxxVector::emplace_back(
        (self_pairs.as_pointer()).bind_lvalue(),
        (
            <RvalueRef<i32>>::bind((Rc::new(RefCell::new(1))).as_pointer()),
            <RvalueRef<i32>>::bind((Rc::new(RefCell::new(2))).as_pointer()),
        ),
    );
    ({ emplace_self_reads_31((self_values.as_pointer()), (self_pairs.as_pointer())) });
    {
        ({ emplace_ref_self_read_32(LvalueRef::bind(self_values.as_pointer())) })
            .as_pointer()
            .with_mut(|__v| *__v = *__v + 1_i64)
    };
    assert!(
        ({
            ((*self_values.borrow()).size() == 3_usize)
                && ((({ (*self_values.borrow()).element((1_usize)) }).read()) == 1_i64)
                && ((({ (*self_values.borrow()).element((2_usize)) }).read()) == 8_i64)
        })
    );
    assert!(
        ((({ (*self_pairs.borrow()).element((1_usize)) }).with(|__s| __s.first) == 1)
            && (({ (*self_pairs.borrow()).element((1_usize)) }).with(|__s| __s.second) == 4))
    );
    assert!(
        ((({ (*self_pairs.borrow()).element((2_usize)) }).with(|__s| __s.first) == 1)
            && (({ (*self_pairs.borrow()).element((2_usize)) }).with(|__s| __s.second) == 4))
    );
    object!(rows, (CxxVector<CxxVector<u8>>), |rows| {
        temporary!(__tmp_18: Value<Box<[ CxxVector<u8> ]> > = Rc::new(RefCell::new((0..1).map(|_| ZeroInitialization::zero_init()).collect())));
        CxxVector::construct(
            (rows.clone()),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                (temporary!(__tmp_18, {
                    CxxVector::construct(
                        (__tmp_18.as_pointer().decay().offset(0)),
                        (((Rc::new(RefCell::new(CxxInitializerList::new(
                            ((Rc::new(RefCell::new(Box::<[_]>::from([1_u8, 2_u8, 3_u8])))).decay()),
                            3,
                        ))))
                        .as_pointer())
                        .bind_parameter_object(),),
                    );
                })
                .decay()),
                1,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        )
    });
    ({ emplace_from_element_33((rows.as_pointer())) });
    assert!(
        ({
            ((*rows.borrow()).size() == 2_usize)
                && (((({
                    (*({ (*rows.borrow()).element((1_usize)) }).upgrade().deref())
                        .element((2_usize))
                })
                .read()) as i32)
                    == 3)
        })
    );
    object!(bytes, (Bytes), |bytes| {
        CxxVector::construct((field_ptr!(bytes.clone(), v)), ());
        (field_ptr!(bytes.clone(), b)).write(Box::<[_]>::from([4_u8, 5_u8, 6_u8]));
    });
    ({ emplace_from_sibling_38((bytes.as_pointer())) });
    assert!(
        ({
            (((*bytes.borrow()).v).size() == 1_usize)
                && (((({
                    (*({ ((*bytes.borrow()).v).element((0_usize)) })
                        .upgrade()
                        .deref())
                    .element((2_usize))
                })
                .read()) as i32)
                    == 6)
        })
    );
    object!(plains, (CxxVector<Plain>), |plains| CxxVector::construct(
        (plains.clone()),
        ()
    ));
    ({ emplace_plain_34((plains.as_pointer())) });
    assert!(
        ((({ (*plains.borrow()).element((0_usize)) }).with(|__s| __s.a) == 1)
            && ((array_elem!(({ (*plains.borrow()).element((0_usize)) }), b, 1).read()) == 3_f64))
    );
    ({ emplace_from_arrays_35() });
    object!(counted, (CxxVector<Counted>), |counted| {
        CxxVector::construct((counted.clone()), ())
    });
    all_counted_36.with(|rc| *rc.borrow_mut() = (counted.as_pointer()));
    ({ emplace_counted_37((counted.as_pointer())) });
    ({ emplace_counted_37((counted.as_pointer())) });
    assert!(
        ((({ (*counted.borrow()).element((0_usize)) }).with(|__s| __s.seen) == 0_usize)
            && (({ (*counted.borrow()).element((1_usize)) }).with(|__s| __s.seen) == 1_usize))
    );
    object!(pointers, (CxxVector<Ptr<Chunk>>), |pointers| {
        CxxVector::construct((pointers.clone()), ())
    });
    ({
        push_addresses_39(
            (pointers.as_pointer()),
            LvalueRef::bind(chunks.as_pointer()),
        )
    });
    assert!(
        ({
            ((*pointers.borrow()).size() == 3_usize)
                && ((({ (*pointers.borrow()).element((0_usize)) }).read())
                    == ({ (*chunks.borrow()).element((0_usize)) }))
                && ((({ (*pointers.borrow()).element((2_usize)) }).read())
                    == ({ (*chunks.borrow()).element((2_usize)) }))
        })
    );
    object!(pushed, (CxxVector<i32>), |pushed| CxxVector::construct(
        (pushed.clone()),
        ()
    ));
    ({ push_values_40(LvalueRef::bind(pushed.as_pointer())) });
    assert!(
        ({
            ((*pushed.borrow()).size() == 5_usize)
                && ((({ (*pushed.borrow()).element((0_usize)) }).read()) == 3)
                && ((({ (*pushed.borrow()).element((1_usize)) }).read()) == 9)
        })
    );
    assert!(
        (((({ (*pushed.borrow()).element((2_usize)) }).read()) == 3)
            && ((({ (*pushed.borrow()).element((3_usize)) }).read()) == 3)
            && ((({ (*pushed.borrow()).element((4_usize)) }).read()) == 5))
    );
    ({ push_self_reads_41((pushed.as_pointer())) });
    assert!(
        ({
            ((*pushed.borrow()).size() == 9_usize)
                && ((({ (*pushed.borrow()).element((0_usize)) }).read()) == 12)
        })
    );
    assert!(
        (((({ (*pushed.borrow()).element((6_usize)) }).read()) == 5)
            && ((({ (*pushed.borrow()).element((7_usize)) }).read()) == 2)
            && ((({ (*pushed.borrow()).element((8_usize)) }).read()) == 2))
    );
    ({ push_copied_42() });
    ({ fill_scalars_43() });
    {
        temporary!(__tmp_19: Value<CxxVector<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        assert!(
            (({
                temporary!(
                    __tmp_19,
                    CxxVector::construct(
                        (__tmp_19.as_pointer()),
                        (((Rc::new(RefCell::new(CxxInitializerList::new(
                            ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3,])))).decay()),
                            3
                        ))))
                        .as_pointer())
                        .bind_parameter_object(),)
                    )
                );
                sum_const_parameter_44(ParameterObject::bind(__tmp_19.as_pointer()))
            }) == 6)
        )
    };
    return 0;
}
pub struct OrphanRuleMarker;
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<CxxVector<u8>>,
        (Ptr<u8>, RvalueRef<Ptr<u8>>),
        OrphanRuleMarker,
    > for CxxVector<u8>
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<CxxVector<u8>>>,
        p: Ptr<CxxVector<u8>>,
        __args: (Ptr<u8>, RvalueRef<Ptr<u8>>),
    ) {
        let (args_2, args_3) = __args;
        let a = a.as_pointer();
        let args_3 = args_3.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<CxxVector<u8>>();
            CxxVector::construct_range(
                (__p.clone()),
                ((Rc::new(RefCell::new((args_2).clone()))).as_pointer()).bind_parameter_object(),
                ((Rc::new(RefCell::new((args_3.read())))).as_pointer()).bind_parameter_object(),
                (),
            );
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<Self>,
        (RvalueRef<i32>, RvalueRef<i32>),
        OrphanRuleMarker,
    > for Pair
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<Self>>,
        p: Ptr<Self>,
        __args: (RvalueRef<i32>, RvalueRef<i32>),
    ) {
        let (args_2, args_3) = __args;
        let a = a.as_pointer();
        let args_2 = args_2.as_pointer();
        let args_3 = args_3.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            Pair::constructor_3(__p.clone(), (args_2.read()), (args_3.read()));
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
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<Self>>,
        p: Ptr<Self>,
        __args: (LvalueRef<i32>, RvalueRef<i32>),
    ) {
        let (args_2, args_3) = __args;
        let a = a.as_pointer();
        let args_2 = args_2.as_pointer();
        let args_3 = args_3.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            Pair::constructor_3(__p.clone(), (args_2.read()), (args_3.read()));
            __p
        });
    }
}
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<CxxVector<u8>>,
        (LvalueRef<Ptr<u8>>, RvalueRef<Ptr<u8>>),
        OrphanRuleMarker,
    > for CxxVector<u8>
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<CxxVector<u8>>>,
        p: Ptr<CxxVector<u8>>,
        __args: (LvalueRef<Ptr<u8>>, RvalueRef<Ptr<u8>>),
    ) {
        let (args_2, args_3) = __args;
        let a = a.as_pointer();
        let args_2 = args_2.as_pointer();
        let args_3 = args_3.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<CxxVector<u8>>();
            CxxVector::construct_range(
                (__p.clone()),
                ((Rc::new(RefCell::new((args_2.read())))).as_pointer()).bind_parameter_object(),
                ((Rc::new(RefCell::new((args_3.read())))).as_pointer()).bind_parameter_object(),
                (),
            );
            __p
        });
    }
}
impl Cpp17EmplaceConstructible<CxxAllocator<Self>, (Ptr<i32>,), OrphanRuleMarker> for FromArray {
    fn emplace_construct(a: LvalueRef<CxxAllocator<Self>>, p: Ptr<Self>, __args: (Ptr<i32>,)) {
        let (args,) = __args;
        let a = a.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            FromArray::constructor_1(__p.clone(), (args).clone());
            __p
        });
    }
}
impl Cpp17EmplaceConstructible<CxxAllocator<Self>, (Ptr<i32>, OverloadMarker<1>), OrphanRuleMarker>
    for FromArray
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<Self>>,
        p: Ptr<Self>,
        __args: (Ptr<i32>, OverloadMarker<1>),
    ) {
        let (args, _) = __args;
        let a = a.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            FromArray::constructor_2(__p.clone(), (args).clone());
            __p
        });
    }
}
impl Cpp17EmplaceConstructible<CxxAllocator<Vec<i8>>, (Ptr<i8>,), OrphanRuleMarker> for Vec<i8> {
    fn emplace_construct(a: LvalueRef<CxxAllocator<Vec<i8>>>, p: Ptr<Vec<i8>>, __args: (Ptr<i8>,)) {
        let (args,) = __args;
        let a = a.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Vec<i8>>();
            (__p.clone()).write({
                let mut __bytes = (args).to_c_bytes();
                __bytes.push(0);
                __bytes
            });
            __p
        });
    }
}
impl Cpp17EmplaceConstructible<CxxAllocator<Self>, (RvalueRef<i32>,), OrphanRuleMarker>
    for Counted
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<Self>>,
        p: Ptr<Self>,
        __args: (RvalueRef<i32>,),
    ) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            Counted::constructor_1(__p.clone(), (args.read()));
            __p
        });
    }
}
impl Constructor<(RvalueRef<Self>,)> for Chunk {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Chunk {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for Pair {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for Plain {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for FromArray {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for Counted {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for Copied {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        Copied::constructor_3(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Copied {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        Copied::constructor_2(__return.clone(), LvalueRef::bind((args).clone()));
    }
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
impl CopyAssignable for std_deque_Owner__std_allocator_Owner__ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_deque_Owner__std_allocator_Owner__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_deque_Owner__std_allocator_Owner__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_deque_Owner__std_allocator_Owner__::move_assign is never defined")
    }
}
impl CopyAssignable for std_deque_Pair__std_allocator_Pair__ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_deque_Pair__std_allocator_Pair__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_deque_Pair__std_allocator_Pair__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_deque_Pair__std_allocator_Pair__::move_assign is never defined")
    }
}
impl CopyAssignable for std_deque_int__std_allocator_int__ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_deque_int__std_allocator_int__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_deque_int__std_allocator_int__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_deque_int__std_allocator_int__::move_assign is never defined")
    }
}
impl MoveAssignable for std_unique_ptr_FromArray__std_default_delete_FromArray__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_FromArray__std_default_delete_FromArray__::move_assign is never defined"
        )
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = all_counted_36.with(|_| ());
}
