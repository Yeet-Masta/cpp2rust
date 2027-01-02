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
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_long_long__false__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_list_iterator_long_long__false_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_long_long__false__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_list_iterator_long_long__false__ {
    type DifferenceType = i64;
    type ValueType = i64;
    type Pointer = Ptr<i64>;
    type Reference = LvalueRef<i64>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_long_long__true__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_list_iterator_long_long__true_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_long_long__true__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_list_iterator_long_long__true__ {
    type DifferenceType = i64;
    type ValueType = i64;
    type Pointer = Ptr<i64>;
    type Reference = LvalueRef<Const<i64>>;
    type IteratorCategory = BidirectionalIteratorTag;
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
pub struct std_allocator_arg_t {}
pub fn __cpp2rust_new_node_1(
    allocator: LvalueRef<Const<CxxAllocator<i64>>>,
    args: RvalueRef<i64>,
) -> Ptr<std___cpp2rust_list_node_long_long_> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p = Ptr::alloc(
                <std___cpp2rust_list_node_long_long_ as ZeroInitialization>::zero_init(),
            );
            std___cpp2rust_list_node_long_long_::constructor_1_1(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_2(
    allocator: LvalueRef<Const<CxxAllocator<i64>>>,
    args: LvalueRef<Const<i64>>,
) -> Ptr<std___cpp2rust_list_node_long_long_> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(
                <std___cpp2rust_list_node_long_long_ as ZeroInitialization>::zero_init(),
            );
            std___cpp2rust_list_node_long_long_::constructor_1_2(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_3(
    allocator: LvalueRef<Const<CxxAllocator<i64>>>,
    mut object: Ptr<std___cpp2rust_list_node_long_long_>,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_copied_4(
    __return: Ptr<CxxAllocator<i64>>,
    allocator: LvalueRef<Const<CxxAllocator<i64>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_5(
    a: LvalueRef<Const<CxxAllocator<i64>>>,
    b: LvalueRef<Const<CxxAllocator<i64>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_6(
    a: LvalueRef<Const<CxxAllocator<i64>>>,
    b: LvalueRef<Const<CxxAllocator<i64>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_move_allocator_7(
    allocator: LvalueRef<CxxAllocator<i64>>,
    other: LvalueRef<CxxAllocator<i64>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_replaces_allocator_8(
    a: LvalueRef<Const<CxxAllocator<i64>>>,
    b: LvalueRef<Const<CxxAllocator<i64>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return false;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_copy_allocator_9(
    allocator: LvalueRef<CxxAllocator<i64>>,
    other: LvalueRef<Const<CxxAllocator<i64>>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.const_cast();
    {}
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___cpp2rust_list_link {
    #[offset(0)]
    #[byte_size(8)]
    pub next: Ptr<std___cpp2rust_list_link>,
    #[offset(8)]
    #[byte_size(8)]
    pub previous: Ptr<std___cpp2rust_list_link>,
}
impl std___cpp2rust_list_link {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_list_link {
    fn default() -> Self {
        {
            std___cpp2rust_list_link {
                next: Ptr::<std___cpp2rust_list_link>::null(),
                previous: Ptr::<std___cpp2rust_list_link>::null(),
            }
        }
    }
}
impl std___cpp2rust_list_node_long_long_ {
    pub fn constructor_1_1(this: Ptr<Self>, args: RvalueRef<i64>) {
        let args = args.as_pointer();
        field!(this, __base).write(<std___cpp2rust_list_link>::default());
        field!(this, value).write(args.read());
    }
}
impl std___cpp2rust_list_node_long_long_ {
    pub fn constructor_1_2(this: Ptr<Self>, args: LvalueRef<Const<i64>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_list_link>::default());
        field!(this, value).write(args.read());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_list_node_long_long_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std___cpp2rust_list_link,
    #[offset(16)]
    pub value: i64,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_list_iterator_long_long__false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_list_link>,
}
impl std___cpp2rust_list_iterator_long_long__false_ {
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_list_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i64> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (field!(this, __link_).cloned()).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_list_node_long_long_>(offset_of_field!(
                    std___cpp2rust_list_node_long_long_,
                    __base
                ))
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_list_iterator_long_long__false_> {
        let this = this.as_pointer();
        field!(this, __link_).write(field!(field!(this, __link_).cloned(), next).cloned());
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits for std___cpp2rust_list_iterator_long_long__false_ {
    type DifferenceType = isize;
    type ValueType = i64;
    type Pointer = Ptr<i64>;
    type Reference = LvalueRef<i64>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl std___cpp2rust_list_iterator_long_long__true_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        other: LvalueRef<Const<std___cpp2rust_list_iterator_long_long__false_>>,
    ) {
        let other = other.const_cast();
        field!(this, __link_).write(field!(other, __link_).cloned());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_list_iterator_long_long__true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_list_link>,
}
impl std___cpp2rust_list_iterator_long_long__true_ {
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_list_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i64>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (field!(this, __link_).cloned()).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_list_node_long_long_>(offset_of_field!(
                    std___cpp2rust_list_node_long_long_,
                    __base
                ))
            }),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_list_iterator_long_long__true_> {
        let this = this.as_pointer();
        field!(this, __link_).write(field!(field!(this, __link_).cloned(), next).cloned());
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_list_iterator_long_long__true_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_list_iterator_long_long__true_ =
            (*this.upgrade().deref()).clone();
        field!(this, __link_).write(field!(field!(this, __link_).cloned(), next).cloned());
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_list_iterator_long_long__true_ {
    type DifferenceType = isize;
    type ValueType = i64;
    type Pointer = Ptr<i64>;
    type Reference = LvalueRef<Const<i64>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub fn operator_eq_10(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_long_long__false_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_long_long__false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } == { field!(b, __link_).cloned() };
}
pub fn operator_eq_11(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_long_long__true_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_long_long__true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } == { field!(b, __link_).cloned() };
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std_list_long_long__std_allocator_long_long__ {
    #[offset(0)]
    #[byte_size(8)]
    end_: Ptr<std___cpp2rust_list_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    allocator_: CxxAllocator<i64>,
}
impl std_list_long_long__std_allocator_long_long__ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, end_).write(Ptr::alloc(<std___cpp2rust_list_link>::default()));
        field!(this, size_).write(0_usize);
        field!(this, allocator_).write(CxxAllocator::zero_init());
        {
            std_list_long_long__std_allocator_long_long__::__reset(LvalueRef::bind(this.clone()))
        };
    }
    pub fn constructor_7(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_list_long_long__std_allocator_long_long__>>,
    ) {
        let other = other.const_cast();
        field!(this, end_).write(Ptr::alloc(<std___cpp2rust_list_link>::default()));
        field!(this, size_).write(0_usize);
        {
            __cpp2rust_copied_4(
                field_ptr!(this, allocator_),
                LvalueRef::bind(field_ptr!(other, allocator_)),
            )
        };
        {
            std_list_long_long__std_allocator_long_long__::__reset(LvalueRef::bind(this.clone()))
        };
        {
            temporary!(__tmp_0: Value<std___cpp2rust_list_iterator_long_long__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_list_long_long__std_allocator_long_long__::insert_52_class_std___cpp2rust_list_iterator_long_long__true__0 ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_list_iterator_long_long__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_list_iterator_long_long__true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_0 = Rc::new(RefCell::new(  { std_list_long_long__std_allocator_long_long__::end_22 ( LvalueRef::bind(this.clone()) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } ,   { std_list_long_long__std_allocator_long_long__::begin_20 ( LvalueRef::bind((other ).clone()) , ) }   ,   { std_list_long_long__std_allocator_long_long__::end_23 ( LvalueRef::bind((other ).clone()) , ) }   , )
            }
        };
    }
    pub fn constructor_9(
        this: Ptr<Self>,
        other: RvalueRef<std_list_long_long__std_allocator_long_long__>,
    ) {
        let other = other.as_pointer();
        field!(this, end_).write(field!(other, end_).cloned());
        field!(this, size_).write(field!(other, size_).read());
        field!(this, allocator_).write(Default::default());
        let __rhs = Ptr::alloc(<std___cpp2rust_list_link>::default());
        field!(other, end_).write(__rhs);
        {
            std_list_long_long__std_allocator_long_long__::__reset(LvalueRef::bind((other).clone()))
        };
    }
    pub fn begin_19(this: LvalueRef<Self>) -> std___cpp2rust_list_iterator_long_long__false_ {
        let this = this.as_pointer();
        return {
            let __v: Value<std___cpp2rust_list_iterator_long_long__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_long_long__false_::constructor_2(
                __v.as_pointer(),
                field!(field!(this, end_).cloned(), next).cloned(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn begin_20(this: LvalueRef<Const<Self>>) -> std___cpp2rust_list_iterator_long_long__true_ {
        let this = this.const_cast();
        return {
            let __v: Value<std___cpp2rust_list_iterator_long_long__true_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_long_long__true_::constructor_2(
                __v.as_pointer(),
                field!(field!(this, end_).cloned(), next).cloned(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn end_22(this: LvalueRef<Self>) -> std___cpp2rust_list_iterator_long_long__false_ {
        let this = this.as_pointer();
        return {
            let __v: Value<std___cpp2rust_list_iterator_long_long__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_long_long__false_::constructor_2(
                __v.as_pointer(),
                field!(this, end_).cloned(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn end_23(this: LvalueRef<Const<Self>>) -> std___cpp2rust_list_iterator_long_long__true_ {
        let this = this.const_cast();
        return {
            let __v: Value<std___cpp2rust_list_iterator_long_long__true_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_long_long__true_::constructor_2(
                __v.as_pointer(),
                field!(this, end_).cloned(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn push_back_45(this: LvalueRef<Self>, value: RvalueRef<i64>) {
        let this = this.as_pointer();
        let value = value.as_pointer();
        {
            std_list_long_long__std_allocator_long_long__::__link(
                LvalueRef::bind(this.clone()),
                field!(this, end_).cloned(),
                ({
                    std_list_long_long__std_allocator_long_long__::__new_75_long_long(
                        LvalueRef::bind(this.clone()),
                        RvalueRef::bind((value).clone()),
                    )
                })
                .map_non_null(|__p| field_ptr!(__p, __base)),
            )
        };
    }
    pub fn erase_54(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_long_long__true_,
    ) -> std___cpp2rust_list_iterator_long_long__false_ {
        let this = this.as_pointer();
        let mut next: Ptr<std___cpp2rust_list_link> = field!(position.__link_, next).cloned();
        {
            std_list_long_long__std_allocator_long_long__::__delete(
                LvalueRef::bind(this.clone()),
                {
                    std_list_long_long__std_allocator_long_long__::__unlink(
                        LvalueRef::bind(this.clone()),
                        (position.__link_).clone(),
                    )
                },
            )
        };
        return {
            let __v: Value<std___cpp2rust_list_iterator_long_long__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_long_long__false_::constructor_2(
                __v.as_pointer(),
                (next).clone(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn erase_55(
        this: LvalueRef<Self>,
        first: std___cpp2rust_list_iterator_long_long__true_,
        last: std___cpp2rust_list_iterator_long_long__true_,
    ) -> std___cpp2rust_list_iterator_long_long__false_ {
        let this = this.as_pointer();
        let first: Value<std___cpp2rust_list_iterator_long_long__true_> =
            Rc::new(RefCell::new(first));
        let last: Value<std___cpp2rust_list_iterator_long_long__true_> =
            Rc::new(RefCell::new(last));
        'loop_: while !({
            operator_eq_11(
                LvalueRef::bind(first.as_pointer()),
                LvalueRef::bind(last.as_pointer()),
            )
        }) {
            {
                temporary!(__tmp_2: Value<std___cpp2rust_list_iterator_long_long__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_1: Value<std___cpp2rust_list_iterator_long_long__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                MoveAssignable::move_assign(
                    (first.as_pointer()).bind_lvalue(),
                    (temporary!(
                        __tmp_1,
                        std___cpp2rust_list_iterator_long_long__true_::constructor_3_1(
                            __tmp_1.as_pointer(),
                            LvalueRef::bind(temporary!(
                                __tmp_2 = Rc::new(RefCell::new({
                                    std_list_long_long__std_allocator_long_long__::erase_54(
                                        LvalueRef::bind(this.clone()),
                                        { (*first.borrow()).clone() },
                                    )
                                }))
                            ))
                        )
                    ))
                    .bind_rvalue(),
                )
                .as_pointer()
            };
        }
        return {
            let __v: Value<std___cpp2rust_list_iterator_long_long__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_long_long__false_::constructor_2(__v.as_pointer(), {
                (*last.borrow()).__link_.clone()
            });
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        let mut link: Ptr<std___cpp2rust_list_link> =
            field!(field!(this, end_).cloned(), next).cloned();
        'loop_: while { (link).clone() } != { field!(this, end_).cloned() } {
            let mut next: Ptr<std___cpp2rust_list_link> = field!(link, next).cloned();
            {
                std_list_long_long__std_allocator_long_long__::__delete(
                    LvalueRef::bind(this.clone()),
                    (link).map_non_null(|__p| {
                        __p.derived_ptr::<std___cpp2rust_list_node_long_long_>(offset_of_field!(
                            std___cpp2rust_list_node_long_long_,
                            __base
                        ))
                    }),
                )
            };
            link = (next).clone();
        }
        ({ std_list_long_long__std_allocator_long_long__::__reset(LvalueRef::bind(this.clone())) });
    }
    fn __delete(this: LvalueRef<Self>, mut node: Ptr<std___cpp2rust_list_node_long_long_>) {
        let this = this.as_pointer();
        {
            __cpp2rust_delete_3(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                (node).clone(),
            )
        };
    }
    fn __take(
        this: LvalueRef<Self>,
        other: LvalueRef<std_list_long_long__std_allocator_long_long__>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if {
            __cpp2rust_same_allocator_5(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                LvalueRef::bind(field_ptr!(other, allocator_)),
            )
        } {
            swap(
                (field_ptr!(this, end_)).bind_lvalue(),
                (field_ptr!(other, end_)).bind_lvalue(),
            );
            swap(
                ((field_ptr!(this, size_)).reinterpret_cast::<u64>()).bind_lvalue(),
                ((field_ptr!(other, size_)).reinterpret_cast::<u64>()).bind_lvalue(),
            );
            return;
        }
        {
            let position: Value<std___cpp2rust_list_iterator_long_long__false_> =
                Rc::new(RefCell::new({
                    std_list_long_long__std_allocator_long_long__::begin_19(LvalueRef::bind(
                        (other).clone(),
                    ))
                }));
            'loop_: while {
                temporary!(__tmp_3: Value<std___cpp2rust_list_iterator_long_long__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                !({
                    temporary!(
                        __tmp_3 = Rc::new(RefCell::new({
                            std_list_long_long__std_allocator_long_long__::end_22(LvalueRef::bind(
                                (other).clone(),
                            ))
                        }))
                    );
                    operator_eq_10(
                        LvalueRef::bind(position.as_pointer()),
                        LvalueRef::bind(__tmp_3.as_pointer()),
                    )
                })
            } {
                'for_body: {
                    {
                        std_list_long_long__std_allocator_long_long__::push_back_45(
                            LvalueRef::bind(this.clone()),
                            RvalueRef::bind(
                                ({
                                    std___cpp2rust_list_iterator_long_long__false_::operator_deref(
                                        LvalueRef::bind(position.as_pointer()),
                                    )
                                })
                                .as_pointer(),
                            ),
                        )
                    };
                }
                std___cpp2rust_list_iterator_long_long__false_::operator_inc_6(LvalueRef::bind(
                    position.as_pointer(),
                ));
            }
        }
        ({
            std_list_long_long__std_allocator_long_long__::clear(LvalueRef::bind((other).clone()))
        });
    }
    fn __reset(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(field!(this, end_).cloned(), next).write(field!(this, end_).cloned());
        field!(field!(this, end_).cloned(), previous).write(field!(this, end_).cloned());
        field!(this, size_).write(0_usize);
    }
    fn __link(
        this: LvalueRef<Self>,
        mut next: Ptr<std___cpp2rust_list_link>,
        mut link: Ptr<std___cpp2rust_list_link>,
    ) -> std___cpp2rust_list_iterator_long_long__false_ {
        let this = this.as_pointer();
        field!(link, next).write((next).clone());
        field!(link, previous).write(field!(next, previous).cloned());
        field!(field!(next, previous).cloned(), next).write((link).clone());
        field!(next, previous).write((link).clone());
        field!(this, size_).with_mut(|__v| {
            __v.prefix_inc();
        });
        return {
            let __v: Value<std___cpp2rust_list_iterator_long_long__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_long_long__false_::constructor_2(
                __v.as_pointer(),
                (link).clone(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn __unlink(
        this: LvalueRef<Self>,
        mut link: Ptr<std___cpp2rust_list_link>,
    ) -> Ptr<std___cpp2rust_list_node_long_long_> {
        let this = this.as_pointer();
        field!(field!(link, previous).cloned(), next).write(field!(link, next).cloned());
        field!(field!(link, next).cloned(), previous).write(field!(link, previous).cloned());
        field!(this, size_).with_mut(|__v| {
            __v.prefix_dec();
        });
        return (link).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_list_node_long_long_>(offset_of_field!(
                std___cpp2rust_list_node_long_long_,
                __base
            ))
        });
    }
    pub fn assign_15_class_std___cpp2rust_list_iterator_long_long__true__0(
        this: LvalueRef<Self>,
        first: std___cpp2rust_list_iterator_long_long__true_,
        last: std___cpp2rust_list_iterator_long_long__true_,
    ) {
        let this = this.as_pointer();
        let first: Value<std___cpp2rust_list_iterator_long_long__true_> =
            Rc::new(RefCell::new(first));
        let last: Value<std___cpp2rust_list_iterator_long_long__true_> =
            Rc::new(RefCell::new(last));
        let position: Value<std___cpp2rust_list_iterator_long_long__false_> =
            Rc::new(RefCell::new({
                std_list_long_long__std_allocator_long_long__::begin_19(LvalueRef::bind(
                    this.clone(),
                ))
            }));
        'loop_: while {
            temporary!(__tmp_4: Value<std___cpp2rust_list_iterator_long_long__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (!({
                temporary!(
                    __tmp_4 = Rc::new(RefCell::new({
                        std_list_long_long__std_allocator_long_long__::end_22(LvalueRef::bind(
                            this.clone(),
                        ))
                    }))
                );
                operator_eq_10(
                    LvalueRef::bind(position.as_pointer()),
                    LvalueRef::bind(__tmp_4.as_pointer()),
                )
            })) && (!({
                operator_eq_11(
                    LvalueRef::bind(first.as_pointer()),
                    LvalueRef::bind(last.as_pointer()),
                )
            }))
        } {
            let __rhs = ({
                std___cpp2rust_list_iterator_long_long__true_::operator_deref(LvalueRef::bind(
                    first.as_pointer(),
                ))
            })
            .const_cast()
            .read();
            ({
                std___cpp2rust_list_iterator_long_long__false_::operator_deref(LvalueRef::bind(
                    position.as_pointer(),
                ))
            })
            .as_pointer()
            .write(__rhs);
            std___cpp2rust_list_iterator_long_long__false_::operator_inc_6(LvalueRef::bind(
                position.as_pointer(),
            ));
            std___cpp2rust_list_iterator_long_long__true_::operator_inc_6(LvalueRef::bind(
                first.as_pointer(),
            ));
        }
        if {
            operator_eq_11(
                LvalueRef::bind(first.as_pointer()),
                LvalueRef::bind(last.as_pointer()),
            )
        } {
            {
                temporary!(__tmp_5: Value<std___cpp2rust_list_iterator_long_long__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    std_list_long_long__std_allocator_long_long__::erase_55(
                        LvalueRef::bind(this.clone()),
                        {
                            let __v: Value<std___cpp2rust_list_iterator_long_long__true_> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            std___cpp2rust_list_iterator_long_long__true_::constructor_3_1(
                                __v.as_pointer(),
                                LvalueRef::bind(position.as_pointer()),
                            );
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        },
                        {
                            let __v: Value<std___cpp2rust_list_iterator_long_long__true_> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            std___cpp2rust_list_iterator_long_long__true_::constructor_3_1(
                                __v.as_pointer(),
                                LvalueRef::bind(temporary!(
                                    __tmp_5 = Rc::new(RefCell::new({
                                        std_list_long_long__std_allocator_long_long__::end_22(
                                            LvalueRef::bind(this.clone()),
                                        )
                                    }))
                                )),
                            );
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        },
                    )
                }
            };
        } else {
            {
                temporary!(__tmp_6: Value<std___cpp2rust_list_iterator_long_long__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    std_list_long_long__std_allocator_long_long__::insert_52_class_std___cpp2rust_list_iterator_long_long__true__0 ( LvalueRef::bind(this.clone()) , { let __v: Value<std___cpp2rust_list_iterator_long_long__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())); std___cpp2rust_list_iterator_long_long__true_::constructor_3_1(__v.as_pointer(), LvalueRef::bind(temporary!(__tmp_6 = Rc::new(RefCell::new(  { std_list_long_long__std_allocator_long_long__::end_22 ( LvalueRef::bind(this.clone()) , ) }   ))) )) ;
Rc::try_unwrap(__v).ok().unwrap().into_inner() } , { ( *first.borrow()  ).clone()  } , { ( *last.borrow()  ).clone()  } , )
                }
            };
        }
    }
    pub fn insert_52_class_std___cpp2rust_list_iterator_long_long__true__0(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_long_long__true_,
        first: std___cpp2rust_list_iterator_long_long__true_,
        last: std___cpp2rust_list_iterator_long_long__true_,
    ) -> std___cpp2rust_list_iterator_long_long__false_ {
        let this = this.as_pointer();
        let first: Value<std___cpp2rust_list_iterator_long_long__true_> =
            Rc::new(RefCell::new(first));
        let last: Value<std___cpp2rust_list_iterator_long_long__true_> =
            Rc::new(RefCell::new(last));
        let mut before: Ptr<std___cpp2rust_list_link> = field!(position.__link_, previous).cloned();
        'loop_: while !({
            operator_eq_11(
                LvalueRef::bind(first.as_pointer()),
                LvalueRef::bind(last.as_pointer()),
            )
        }) {
            {
                std_list_long_long__std_allocator_long_long__::__link(
                    LvalueRef::bind(this.clone()),
                    (position.__link_).clone(),
                    ({
                        std_list_long_long__std_allocator_long_long__::__new_75_const_long_long_ref(
                            LvalueRef::bind(this.clone()),
                            LvalueRef::bind(
                                ({
                                    std___cpp2rust_list_iterator_long_long__true_::operator_deref(
                                        LvalueRef::bind(first.as_pointer()),
                                    )
                                })
                                .const_cast(),
                            ),
                        )
                    })
                    .map_non_null(|__p| field_ptr!(__p, __base)),
                )
            };
            std___cpp2rust_list_iterator_long_long__true_::operator_inc_6(LvalueRef::bind(
                first.as_pointer(),
            ));
        }
        return {
            let __v: Value<std___cpp2rust_list_iterator_long_long__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_long_long__false_::constructor_2(
                __v.as_pointer(),
                field!(before, next).cloned(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn __new_75_long_long(
        this: LvalueRef<Self>,
        args: RvalueRef<i64>,
    ) -> Ptr<std___cpp2rust_list_node_long_long_> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        return {
            __cpp2rust_new_node_1(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                RvalueRef::bind((args).clone()),
            )
        };
    }
    fn __new_75_const_long_long_ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<i64>>,
    ) -> Ptr<std___cpp2rust_list_node_long_long_> {
        let this = this.as_pointer();
        let args = args.const_cast();
        return {
            __cpp2rust_new_node_2(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                LvalueRef::bind((args).clone()),
            )
        };
    }
}
impl Destructible for std_list_long_long__std_allocator_long_long__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_list_long_long__std_allocator_long_long__::clear(LvalueRef::bind(this.clone()))
        };
        field!(this, end_).cloned().delete();
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
    }
}
impl CopyAssignable for std_list_long_long__std_allocator_long_long__ {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_list_long_long__std_allocator_long_long__>>,
    ) -> LvalueRef<std_list_long_long__std_allocator_long_long__> {
        let this = this.as_pointer();
        let other = other.const_cast();
        if this != (other) {
            if {
                __cpp2rust_replaces_allocator_8(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            } {
                {
                    std_list_long_long__std_allocator_long_long__::clear(LvalueRef::bind(
                        this.clone(),
                    ))
                };
            }
            ({
                __cpp2rust_copy_allocator_9(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            });
            {
                std_list_long_long__std_allocator_long_long__::assign_15_class_std___cpp2rust_list_iterator_long_long__true__0 ( LvalueRef::bind(this.clone()) ,   { std_list_long_long__std_allocator_long_long__::begin_20 ( LvalueRef::bind((other ).clone()) , ) }   ,   { std_list_long_long__std_allocator_long_long__::end_23 ( LvalueRef::bind((other ).clone()) , ) }   , )
            };
        }
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for std_list_long_long__std_allocator_long_long__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_list_long_long__std_allocator_long_long__>,
    ) -> LvalueRef<std_list_long_long__std_allocator_long_long__> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if this != (other) {
            {
                std_list_long_long__std_allocator_long_long__::clear(LvalueRef::bind(this.clone()))
            };
            if {
                __cpp2rust_takes_memory_6(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            } {
                {
                    __cpp2rust_move_allocator_7(
                        LvalueRef::bind(field_ptr!(this, allocator_)),
                        LvalueRef::bind(field_ptr!(other, allocator_)),
                    )
                };
                swap(
                    (field_ptr!(this, end_)).bind_lvalue(),
                    (field_ptr!(other, end_)).bind_lvalue(),
                );
                swap(
                    ((field_ptr!(this, size_)).reinterpret_cast::<u64>()).bind_lvalue(),
                    ((field_ptr!(other, size_)).reinterpret_cast::<u64>()).bind_lvalue(),
                );
            } else {
                {
                    std_list_long_long__std_allocator_long_long__::__take(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                };
            }
        }
        return LvalueRef::bind((this).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Conv {
    #[offset(0)]
    pub base: i32,
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct Sweep {
    #[offset(0)]
    #[byte_size(24)]
    pub maxima: std_list_long_long__std_allocator_long_long__,
}
impl Sweep {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Sweep>>) {
        let _a0 = _a0.const_cast();
        std_list_long_long__std_allocator_long_long__::constructor_7(
            field_ptr!(this, maxima),
            LvalueRef::bind(field_ptr!(_a0, maxima)),
        );
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Sweep>) {
        let _a0 = _a0.as_pointer();
        std_list_long_long__std_allocator_long_long__::constructor_9(
            field_ptr!(this, maxima),
            RvalueRef::bind(field_ptr!(_a0, maxima)),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_list_long_long__std_allocator_long_long__::constructor_1(field_ptr!(this, maxima));
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let c: Value<Conv> = Rc::new(RefCell::new(Conv { base: 10 }));
    printf!(
        b"%g %g %g\n",
        {
            Conv::to_1_double(
                LvalueRef::bind(c.as_pointer()),
                Ptr::<i8>::from_string_literal(b"3"),
            )
        },
        ({
            Conv::to_1_float(
                LvalueRef::bind(c.as_pointer()),
                Ptr::<i8>::from_string_literal(b"4"),
            )
        }) as f64,
        { Conv::a(LvalueRef::bind(c.as_pointer()),) }
    );
    object!(s, Sweep::constructor_1());
    {
        temporary!(__tmp_7: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_7 = Rc::new(RefCell::new(4_i64)));
            std_list_long_long__std_allocator_long_long__::push_back_45(
                LvalueRef::bind(field_ptr!(s.as_pointer(), maxima)),
                RvalueRef::bind(__tmp_7.as_pointer()),
            )
        }
    };
    {
        temporary!(__tmp_8: Value<i64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_8 = Rc::new(RefCell::new(2_i64)));
            std_list_long_long__std_allocator_long_long__::push_back_45(
                LvalueRef::bind(field_ptr!(s.as_pointer(), maxima)),
                RvalueRef::bind(__tmp_8.as_pointer()),
            )
        }
    };
    printf!(b"%d\n", { Sweep::run(LvalueRef::bind(s.as_pointer()),) });
    0
}
impl Swappable for std___cpp2rust_list_iterator_long_long__true_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std___cpp2rust_list_iterator_long_long__true_ {
    type IndirectionResult = LvalueRef<Const<i64>>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<i64>> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).const_cast())
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_list_iterator_long_long__true_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_list_iterator_long_long__true_ {
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) });
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std___cpp2rust_list_iterator_long_long__true_ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_list_iterator_long_long__true_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_long_long__false__ {
    pub fn constructor_2(
        this: Ptr<Self>,
        mut base: std___cpp2rust_list_iterator_long_long__false_,
    ) {
        field!(this, base_).write((base).clone());
    }
    pub fn base(this: LvalueRef<Const<Self>>) -> std___cpp2rust_list_iterator_long_long__false_ {
        let this = this.const_cast();
        return field!(this, base_).cloned();
    }
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_long_long__true__ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        other: LvalueRef<
            Const<std_reverse_iterator_std___cpp2rust_list_iterator_long_long__false__>,
        >,
    ) {
        let other = other.const_cast();
        {
            temporary!(__tmp_0: Value<std___cpp2rust_list_iterator_long_long__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std___cpp2rust_list_iterator_long_long__true_::constructor_3_1(
                field_ptr!(this, base_),
                LvalueRef::bind(temporary!(
                    __tmp_0 = Rc::new(RefCell::new({
                        std_reverse_iterator_std___cpp2rust_list_iterator_long_long__false__::base(
                            LvalueRef::bind((other).clone()),
                        )
                    }))
                )),
            )
        };
    }
}
impl Default for std_reverse_iterator_std___cpp2rust_list_iterator_long_long__true__ {
    fn default() -> Self {
        {
            std_reverse_iterator_std___cpp2rust_list_iterator_long_long__true__ {
                base_: <std___cpp2rust_list_iterator_long_long__true_>::default(),
            }
        }
    }
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_long_long__true__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i64>> {
        let this = this.const_cast();
        let position: Value<std___cpp2rust_list_iterator_long_long__true_> =
            Rc::new(RefCell::new(field!(this, base_).cloned()));
        std___cpp2rust_list_iterator_long_long__true_::operator_dec_8(LvalueRef::bind(
            position.as_pointer(),
        ));
        return LvalueRef::bind(
            ({
                std___cpp2rust_list_iterator_long_long__true_::operator_deref(LvalueRef::bind(
                    position.as_pointer(),
                ))
            })
            .const_cast(),
        );
    }
    pub fn operator_inc_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_reverse_iterator_std___cpp2rust_list_iterator_long_long__true__> {
        let this = this.as_pointer();
        std___cpp2rust_list_iterator_long_long__true_::operator_dec_8(LvalueRef::bind(field_ptr!(
            this, base_
        )));
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_9(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std_reverse_iterator_std___cpp2rust_list_iterator_long_long__true__ {
        let this = this.as_pointer();
        let mut old: std_reverse_iterator_std___cpp2rust_list_iterator_long_long__true__ =
            (*this.upgrade().deref()).clone();
        std___cpp2rust_list_iterator_long_long__true_::operator_dec_8(LvalueRef::bind(field_ptr!(
            this, base_
        )));
        return old;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_less_long_long_ {}
impl std_less_long_long_ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i64>>,
        b: LvalueRef<Const<i64>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return { a.read() } < { b.read() };
    }
}
impl std___cpp2rust_list_node_long_long_ {}
impl std___cpp2rust_list_node_long_long_ {}
impl std___cpp2rust_list_iterator_long_long__true_ {}
impl Default for std___cpp2rust_list_iterator_long_long__true_ {
    fn default() -> Self {
        {
            std___cpp2rust_list_iterator_long_long__true_ {
                __link_: Ptr::<std___cpp2rust_list_link>::null(),
            }
        }
    }
}
impl std___cpp2rust_list_iterator_long_long__true_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn operator_dec_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_list_iterator_long_long__true_> {
        let this = this.as_pointer();
        field!(this, __link_).write(field!(field!(this, __link_).cloned(), previous).cloned());
        return LvalueRef::bind((this).clone());
    }
}
impl std_list_long_long__std_allocator_long_long__ {
    pub fn constructor_2(this: Ptr<Self>, allocator: LvalueRef<Const<CxxAllocator<i64>>>) {
        let allocator = allocator.const_cast();
        field!(this, end_).write(Ptr::alloc(<std___cpp2rust_list_link>::default()));
        field!(this, size_).write(0_usize);
        field!(this, allocator_).write(Default::default());
        {
            std_list_long_long__std_allocator_long_long__::__reset(LvalueRef::bind(this.clone()))
        };
    }
    pub fn rbegin_25(
        this: LvalueRef<Self>,
    ) -> std_reverse_iterator_std___cpp2rust_list_iterator_long_long__false__ {
        let this = this.as_pointer();
        return {
            let __v: Value<std_reverse_iterator_std___cpp2rust_list_iterator_long_long__false__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_reverse_iterator_std___cpp2rust_list_iterator_long_long__false__::constructor_2(
                __v.as_pointer(),
                {
                    std_list_long_long__std_allocator_long_long__::end_22(LvalueRef::bind(
                        this.clone(),
                    ))
                },
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn empty(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return field!(this, size_).read() == 0_usize;
    }
    pub fn front_36(this: LvalueRef<Self>) -> LvalueRef<i64> {
        let this = this.as_pointer();
        return LvalueRef::bind(field_ptr!(
            (field!(field!(this, end_).cloned(), next).cloned()).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_list_node_long_long_>(offset_of_field!(
                    std___cpp2rust_list_node_long_long_,
                    __base
                ))
            }),
            value
        ));
    }
    pub fn splice_58(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_long_long__true_,
        other: LvalueRef<std_list_long_long__std_allocator_long_long__>,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if this != (other) {
            {
                temporary!(__tmp_1: Value<std___cpp2rust_list_iterator_long_long__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_2: Value<std___cpp2rust_list_iterator_long_long__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    std_list_long_long__std_allocator_long_long__::splice_62(
                        LvalueRef::bind(this.clone()),
                        (position).clone(),
                        LvalueRef::bind((other).clone()),
                        {
                            let __v: Value<std___cpp2rust_list_iterator_long_long__true_> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            std___cpp2rust_list_iterator_long_long__true_::constructor_3_1(
                                __v.as_pointer(),
                                LvalueRef::bind(temporary!(
                                    __tmp_1 = Rc::new(RefCell::new({
                                        std_list_long_long__std_allocator_long_long__::begin_19(
                                            LvalueRef::bind((other).clone()),
                                        )
                                    }))
                                )),
                            );
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        },
                        {
                            let __v: Value<std___cpp2rust_list_iterator_long_long__true_> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            std___cpp2rust_list_iterator_long_long__true_::constructor_3_1(
                                __v.as_pointer(),
                                LvalueRef::bind(temporary!(
                                    __tmp_2 = Rc::new(RefCell::new({
                                        std_list_long_long__std_allocator_long_long__::end_22(
                                            LvalueRef::bind((other).clone()),
                                        )
                                    }))
                                )),
                            );
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        },
                    )
                }
            };
        }
    }
    pub fn splice_60(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_long_long__true_,
        other: LvalueRef<std_list_long_long__std_allocator_long_long__>,
        mut element: std___cpp2rust_list_iterator_long_long__true_,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if ({ (position.__link_).clone() } != { (element.__link_).clone() })
            && ({ (position.__link_).clone() } != { field!(element.__link_, next).cloned() })
        {
            {
                std_list_long_long__std_allocator_long_long__::__link(
                    LvalueRef::bind(this.clone()),
                    (position.__link_).clone(),
                    ({
                        std_list_long_long__std_allocator_long_long__::__unlink(
                            LvalueRef::bind((other).clone()),
                            (element.__link_).clone(),
                        )
                    })
                    .map_non_null(|__p| field_ptr!(__p, __base)),
                )
            };
        }
    }
    pub fn splice_62(
        this: LvalueRef<Self>,
        position: std___cpp2rust_list_iterator_long_long__true_,
        other: LvalueRef<std_list_long_long__std_allocator_long_long__>,
        first: std___cpp2rust_list_iterator_long_long__true_,
        last: std___cpp2rust_list_iterator_long_long__true_,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        let position: Value<std___cpp2rust_list_iterator_long_long__true_> =
            Rc::new(RefCell::new(position));
        let first: Value<std___cpp2rust_list_iterator_long_long__true_> =
            Rc::new(RefCell::new(first));
        let last: Value<std___cpp2rust_list_iterator_long_long__true_> =
            Rc::new(RefCell::new(last));
        if {
            operator_eq_11(
                LvalueRef::bind(position.as_pointer()),
                LvalueRef::bind(last.as_pointer()),
            )
        } {
            return;
        }
        'loop_: while !({
            operator_eq_11(
                LvalueRef::bind(first.as_pointer()),
                LvalueRef::bind(last.as_pointer()),
            )
        }) {
            let mut link: Ptr<std___cpp2rust_list_link> = { (*first.borrow()).__link_.clone() };
            std___cpp2rust_list_iterator_long_long__true_::operator_inc_6(LvalueRef::bind(
                first.as_pointer(),
            ));
            {
                std_list_long_long__std_allocator_long_long__::__link(
                    LvalueRef::bind(this.clone()),
                    { (*position.borrow()).__link_.clone() },
                    ({
                        std_list_long_long__std_allocator_long_long__::__unlink(
                            LvalueRef::bind((other).clone()),
                            (link).clone(),
                        )
                    })
                    .map_non_null(|__p| field_ptr!(__p, __base)),
                )
            };
        }
    }
    pub fn sort(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_list_long_long__std_allocator_long_long__::sort_73_struct_std_less_long_long_(
                LvalueRef::bind(this.clone()),
                <std_less_long_long_>::default(),
            )
        };
    }
    pub fn merge_70_struct_std_less_long_long_(
        this: LvalueRef<Self>,
        other: LvalueRef<std_list_long_long__std_allocator_long_long__>,
        compare: std_less_long_long_,
    ) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        let compare: Value<std_less_long_long_> = Rc::new(RefCell::new(compare));
        if this == (other) {
            return;
        }
        let position: Value<std___cpp2rust_list_iterator_long_long__false_> =
            Rc::new(RefCell::new({
                std_list_long_long__std_allocator_long_long__::begin_19(LvalueRef::bind(
                    this.clone(),
                ))
            }));
        'loop_: while {
            temporary!(__tmp_3: Value<std___cpp2rust_list_iterator_long_long__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            (!({
                temporary!(
                    __tmp_3 = Rc::new(RefCell::new({
                        std_list_long_long__std_allocator_long_long__::end_22(LvalueRef::bind(
                            this.clone(),
                        ))
                    }))
                );
                operator_eq_10(
                    LvalueRef::bind(position.as_pointer()),
                    LvalueRef::bind(__tmp_3.as_pointer()),
                )
            })) && (!({
                std_list_long_long__std_allocator_long_long__::empty(LvalueRef::bind(
                    (other).clone(),
                ))
            }))
        } {
            if {
                std_less_long_long_::operator_call(
                    LvalueRef::bind(compare.as_pointer()),
                    LvalueRef::bind(
                        ({
                            std_list_long_long__std_allocator_long_long__::front_36(
                                LvalueRef::bind((other).clone()),
                            )
                        })
                        .as_pointer(),
                    ),
                    LvalueRef::bind(
                        ({
                            std___cpp2rust_list_iterator_long_long__false_::operator_deref(
                                LvalueRef::bind(position.as_pointer()),
                            )
                        })
                        .as_pointer(),
                    ),
                )
            } {
                {
                    temporary!(__tmp_4: Value<std___cpp2rust_list_iterator_long_long__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        std_list_long_long__std_allocator_long_long__::splice_60(
                            LvalueRef::bind(this.clone()),
                            {
                                let __v: Value<std___cpp2rust_list_iterator_long_long__true_> =
                                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                std___cpp2rust_list_iterator_long_long__true_::constructor_3_1(
                                    __v.as_pointer(),
                                    LvalueRef::bind(position.as_pointer()),
                                );
                                Rc::try_unwrap(__v).ok().unwrap().into_inner()
                            },
                            LvalueRef::bind((other).clone()),
                            {
                                let __v: Value<std___cpp2rust_list_iterator_long_long__true_> =
                                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                                std___cpp2rust_list_iterator_long_long__true_::constructor_3_1(
                                    __v.as_pointer(),
                                    LvalueRef::bind(temporary!(
                                        __tmp_4 = Rc::new(RefCell::new({
                                            std_list_long_long__std_allocator_long_long__::begin_19(
                                                LvalueRef::bind((other).clone()),
                                            )
                                        }))
                                    )),
                                );
                                Rc::try_unwrap(__v).ok().unwrap().into_inner()
                            },
                        )
                    }
                };
            } else {
                std___cpp2rust_list_iterator_long_long__false_::operator_inc_6(LvalueRef::bind(
                    position.as_pointer(),
                ));
            }
        }
        {
            temporary!(__tmp_5: Value<std___cpp2rust_list_iterator_long_long__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_list_long_long__std_allocator_long_long__::splice_58(
                    LvalueRef::bind(this.clone()),
                    {
                        let __v: Value<std___cpp2rust_list_iterator_long_long__true_> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std___cpp2rust_list_iterator_long_long__true_::constructor_3_1(
                            __v.as_pointer(),
                            LvalueRef::bind(temporary!(
                                __tmp_5 = Rc::new(RefCell::new({
                                    std_list_long_long__std_allocator_long_long__::end_22(
                                        LvalueRef::bind(this.clone()),
                                    )
                                }))
                            )),
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                    LvalueRef::bind((other).clone()),
                )
            }
        };
    }
    pub fn sort_73_struct_std_less_long_long_(
        this: LvalueRef<Self>,
        mut compare: std_less_long_long_,
    ) {
        let this = this.as_pointer();
        if field!(this, size_).read() < 2_usize {
            return;
        }
        object!(
            half,
            std_list_long_long__std_allocator_long_long__::constructor_2(LvalueRef::bind(
                field_ptr!(this, allocator_)
            ))
        );
        let middle: Value<std___cpp2rust_list_iterator_long_long__false_> =
            Rc::new(RefCell::new({
                std_list_long_long__std_allocator_long_long__::begin_19(LvalueRef::bind(
                    this.clone(),
                ))
            }));
        {
            let mut i: usize = (field!(this, size_).read()).wrapping_div(2_usize);
            'loop_: while i > 0_usize {
                'for_body: {
                    std___cpp2rust_list_iterator_long_long__false_::operator_inc_6(
                        LvalueRef::bind(middle.as_pointer()),
                    );
                }
                i.prefix_dec();
            }
        }
        {
            temporary!(__tmp_6: Value<std___cpp2rust_list_iterator_long_long__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_7: Value<std___cpp2rust_list_iterator_long_long__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_list_long_long__std_allocator_long_long__::splice_62(
                    LvalueRef::bind(half.as_pointer()),
                    {
                        let __v: Value<std___cpp2rust_list_iterator_long_long__true_> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std___cpp2rust_list_iterator_long_long__true_::constructor_3_1(
                            __v.as_pointer(),
                            LvalueRef::bind(temporary!(
                                __tmp_6 = Rc::new(RefCell::new({
                                    std_list_long_long__std_allocator_long_long__::end_22(
                                        LvalueRef::bind(half.as_pointer()),
                                    )
                                }))
                            )),
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                    LvalueRef::bind((this).clone()),
                    {
                        let __v: Value<std___cpp2rust_list_iterator_long_long__true_> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std___cpp2rust_list_iterator_long_long__true_::constructor_3_1(
                            __v.as_pointer(),
                            LvalueRef::bind(middle.as_pointer()),
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                    {
                        let __v: Value<std___cpp2rust_list_iterator_long_long__true_> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std___cpp2rust_list_iterator_long_long__true_::constructor_3_1(
                            __v.as_pointer(),
                            LvalueRef::bind(temporary!(
                                __tmp_7 = Rc::new(RefCell::new({
                                    std_list_long_long__std_allocator_long_long__::end_22(
                                        LvalueRef::bind(this.clone()),
                                    )
                                }))
                            )),
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                )
            }
        };
        let rest: Value<Rest_12> = Rc::new(RefCell::new(Rest_12 {
            self_: (this).clone(),
            half: half.as_pointer(),
        }));
        let _dtor_rest = DestroyGuard::new(&rest);
        {
            std_list_long_long__std_allocator_long_long__::sort_73_struct_std_less_long_long_(
                LvalueRef::bind(this.clone()),
                compare,
            )
        };
        {
            std_list_long_long__std_allocator_long_long__::sort_73_struct_std_less_long_long_(
                LvalueRef::bind(half.as_pointer()),
                compare,
            )
        };
        {
            std_list_long_long__std_allocator_long_long__::merge_70_struct_std_less_long_long_(
                LvalueRef::bind(this.clone()),
                LvalueRef::bind(half.as_pointer()),
                compare,
            )
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Clone, CppRecord, VaArg, TriviallyDefaultConstructible, CopyAssignable, MoveAssignable,
)]
#[byte_size(16)]
pub struct Rest_12 {
    #[offset(0)]
    #[byte_size(8)]
    pub self_: Ptr<std_list_long_long__std_allocator_long_long__>,
    #[offset(8)]
    #[byte_size(8)]
    pub half: Ptr<std_list_long_long__std_allocator_long_long__>,
}
impl Destructible for Rest_12 {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            temporary!(__tmp_8: Value<std___cpp2rust_list_iterator_long_long__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_list_long_long__std_allocator_long_long__::splice_58(
                    LvalueRef::bind((field!(this, self_).cloned()).clone()),
                    {
                        let __v: Value<std___cpp2rust_list_iterator_long_long__true_> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std___cpp2rust_list_iterator_long_long__true_::constructor_3_1(
                            __v.as_pointer(),
                            LvalueRef::bind(temporary!(
                                __tmp_8 = Rc::new(RefCell::new({
                                    std_list_long_long__std_allocator_long_long__::end_22(
                                        LvalueRef::bind((field!(this, self_).cloned()).clone()),
                                    )
                                }))
                            )),
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                    LvalueRef::bind((field!(this, half).cloned()).clone()),
                )
            }
        };
    }
}
impl Conv {
    pub fn half_2_double(this: LvalueRef<Const<Self>>, mut x: f64) -> f64 {
        let this = this.const_cast();
        return x / 2_f64;
    }
    pub fn half_2_int(this: LvalueRef<Const<Self>>, mut x: i32) -> i32 {
        let this = this.const_cast();
        return x / 2;
    }
}
impl Conv {
    pub fn to_1_double(this: LvalueRef<Const<Self>>, mut s: Ptr<i8>) -> f64 {
        let this = this.const_cast();
        return {
            {
                Conv::half_2_double(
                    LvalueRef::bind(this.clone()),
                    (((elem!(s, 0).read()) as i32) - (('0' as i8) as i32)) as f64,
                )
            }
        } * { field!(this, base).read() as f64 };
    }
}
impl Conv {
    pub fn to_1_float(this: LvalueRef<Const<Self>>, mut s: Ptr<i8>) -> f32 {
        let this = this.const_cast();
        return ((((elem!(s, 0).read()) as i32) - (('0' as i8) as i32)) as f32) * 2_f32;
    }
}
impl Conv {
    pub fn a(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.const_cast();
        return ({ Conv::half_2_int(LvalueRef::bind(this.clone()), 9) }) as f64;
    }
}
impl Sweep {
    pub fn run(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        let it: Value<std___cpp2rust_list_iterator_long_long__true_> = Rc::new(RefCell::new(
            <std___cpp2rust_list_iterator_long_long__true_>::default(),
        ));
        let r: Value<std_reverse_iterator_std___cpp2rust_list_iterator_long_long__true__> =
            Rc::new(RefCell::new(
                <std_reverse_iterator_std___cpp2rust_list_iterator_long_long__true__>::default(),
            ));
        {
            std_list_long_long__std_allocator_long_long__::sort(LvalueRef::bind(field_ptr!(
                this, maxima
            )))
        };
        {
            temporary!(__tmp_10: Value<std___cpp2rust_list_iterator_long_long__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_9: Value<std___cpp2rust_list_iterator_long_long__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            MoveAssignable::move_assign(
                (it.as_pointer()).bind_lvalue(),
                (temporary!(
                    __tmp_9,
                    std___cpp2rust_list_iterator_long_long__true_::constructor_3_1(
                        __tmp_9.as_pointer(),
                        LvalueRef::bind(temporary!(
                            __tmp_10 = Rc::new(RefCell::new({
                                std_list_long_long__std_allocator_long_long__::begin_19(
                                    LvalueRef::bind(field_ptr!(this, maxima)),
                                )
                            }))
                        ))
                    )
                ))
                .bind_rvalue(),
            )
            .as_pointer()
        };
        {
            temporary!(__tmp_12: Value<std_reverse_iterator_std___cpp2rust_list_iterator_long_long__false__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_11: Value<std_reverse_iterator_std___cpp2rust_list_iterator_long_long__true__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            MoveAssignable::move_assign((r .as_pointer() ).bind_lvalue(), (temporary!(__tmp_11, std_reverse_iterator_std___cpp2rust_list_iterator_long_long__true__::constructor_3_1(__tmp_11.as_pointer(), LvalueRef::bind(temporary!(__tmp_12 = Rc::new(RefCell::new(  { std_list_long_long__std_allocator_long_long__::rbegin_25 ( LvalueRef::bind(field_ptr!(this , maxima) ) , ) }   ))) )) )).bind_rvalue()).as_pointer()
        };
        return (((({
            std___cpp2rust_list_iterator_long_long__true_::operator_deref(LvalueRef::bind(
                it.as_pointer(),
            ))
        })
        .const_cast()
        .read())
            * 10_i64)
            + (({
                std_reverse_iterator_std___cpp2rust_list_iterator_long_long__true__::operator_deref(
                    LvalueRef::bind(r.as_pointer()),
                )
            })
            .const_cast()
            .read())) as i32;
    }
}
impl Swappable for std_reverse_iterator_std___cpp2rust_list_iterator_long_long__true__ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std_reverse_iterator_std___cpp2rust_list_iterator_long_long__true__
{
    type IndirectionResult = LvalueRef<Const<i64>>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<i64>> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).const_cast())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std_reverse_iterator_std___cpp2rust_list_iterator_long_long__true__
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_8(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std_reverse_iterator_std___cpp2rust_list_iterator_long_long__true__
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write({ Self::operator_post_inc_9(LvalueRef::bind((a).clone()), 0) });
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std_reverse_iterator_std___cpp2rust_list_iterator_long_long__true__
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std_reverse_iterator_std___cpp2rust_list_iterator_long_long__true__
{
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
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
}
