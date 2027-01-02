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
impl std_reverse_iterator_std___cpp2rust_list_iterator_long_long__false__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        mut base: std___cpp2rust_list_iterator_long_long__false_,
    ) {
        field!(this, base_).write((base).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i64> {
        let this = this.const_cast();
        let position: Value<std___cpp2rust_list_iterator_long_long__false_> =
            Rc::new(RefCell::new(field!(this, base_).cloned()));
        std___cpp2rust_list_iterator_long_long__false_::operator_dec_8(LvalueRef::bind(
            position.as_pointer(),
        ));
        return LvalueRef::bind(
            ({
                std___cpp2rust_list_iterator_long_long__false_::operator_deref(LvalueRef::bind(
                    position.as_pointer(),
                ))
            })
            .as_pointer(),
        );
    }
    pub fn operator_inc_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_reverse_iterator_std___cpp2rust_list_iterator_long_long__false__> {
        let this = this.as_pointer();
        std___cpp2rust_list_iterator_long_long__false_::operator_dec_8(LvalueRef::bind(
            field_ptr!(this, base_),
        ));
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_9(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std_reverse_iterator_std___cpp2rust_list_iterator_long_long__false__ {
        let this = this.as_pointer();
        let mut old: std_reverse_iterator_std___cpp2rust_list_iterator_long_long__false__ =
            (*this.upgrade().deref()).clone();
        std___cpp2rust_list_iterator_long_long__false_::operator_dec_8(LvalueRef::bind(
            field_ptr!(this, base_),
        ));
        return old;
    }
}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_list_iterator_long_long__false__ {
    type DifferenceType = isize;
    type ValueType = i64;
    type Pointer = Ptr<i64>;
    type Reference = LvalueRef<i64>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl Default for std_reverse_iterator_std___cpp2rust_list_iterator_long_long__false__ {
    fn default() -> Self {
        {
            std_reverse_iterator_std___cpp2rust_list_iterator_long_long__false__ {
                base_: <std___cpp2rust_list_iterator_long_long__false_>::default(),
            }
        }
    }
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
    type DifferenceType = isize;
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
    args: LvalueRef<Const<i64>>,
) -> Ptr<std___cpp2rust_list_node_long_long_> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p = Ptr::alloc(
                <std___cpp2rust_list_node_long_long_ as ZeroInitialization>::zero_init(),
            );
            std___cpp2rust_list_node_long_long_::constructor_1_1(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_2(
    allocator: LvalueRef<Const<CxxAllocator<i64>>>,
    mut object: Ptr<std___cpp2rust_list_node_long_long_>,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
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
    pub fn constructor_1_1(this: Ptr<Self>, args: LvalueRef<Const<i64>>) {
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
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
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
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_list_iterator_long_long__false_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_list_iterator_long_long__false_ =
            (*this.upgrade().deref()).clone();
        field!(this, __link_).write(field!(field!(this, __link_).cloned(), next).cloned());
        return old;
    }
    pub fn operator_dec_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_list_iterator_long_long__false_> {
        let this = this.as_pointer();
        field!(this, __link_).write(field!(field!(this, __link_).cloned(), previous).cloned());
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
impl Default for std___cpp2rust_list_iterator_long_long__false_ {
    fn default() -> Self {
        {
            std___cpp2rust_list_iterator_long_long__false_ {
                __link_: Ptr::<std___cpp2rust_list_link>::null(),
            }
        }
    }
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
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_list_iterator_long_long__true_> {
        let this = this.as_pointer();
        field!(this, __link_).write(field!(field!(this, __link_).cloned(), next).cloned());
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits for std___cpp2rust_list_iterator_long_long__true_ {
    type DifferenceType = isize;
    type ValueType = i64;
    type Pointer = Ptr<i64>;
    type Reference = LvalueRef<Const<i64>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub fn operator_eq_3(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_long_long__true_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_long_long__true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } == { field!(b, __link_).cloned() };
}
pub fn operator_ne_4(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_long_long__true_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_long_long__true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } != { field!(b, __link_).cloned() };
}
pub fn operator_ne_5(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_long_long__false_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_long_long__false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } != { field!(b, __link_).cloned() };
}
#[derive(TypeTraits)]
#[is_copy_constructible]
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
    pub fn constructor_2(this: Ptr<Self>, allocator: LvalueRef<Const<CxxAllocator<i64>>>) {
        let allocator = allocator.const_cast();
        field!(this, end_).write(Ptr::alloc(<std___cpp2rust_list_link>::default()));
        field!(this, size_).write(0_usize);
        field!(this, allocator_).write(Default::default());
        {
            std_list_long_long__std_allocator_long_long__::__reset(LvalueRef::bind(this.clone()))
        };
    }
    pub fn constructor_6(
        this: Ptr<Self>,
        values: ParameterObject<CxxInitializerList<i64>>,
        allocator: LvalueRef<Const<CxxAllocator<i64>>>,
    ) {
        let values = values.as_pointer();
        let allocator = allocator.const_cast();
        field!(this, end_).write(Ptr::alloc(<std___cpp2rust_list_link>::default()));
        field!(this, size_).write(0_usize);
        field!(this, allocator_).write(Default::default());
        {
            std_list_long_long__std_allocator_long_long__::__reset(LvalueRef::bind(this.clone()))
        };
        {
            temporary!(__tmp_0: Value<std___cpp2rust_list_iterator_long_long__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_list_long_long__std_allocator_long_long__::insert_52_const_long_long_ptr_0(
                    LvalueRef::bind(this.clone()),
                    {
                        let __v: Value<std___cpp2rust_list_iterator_long_long__true_> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std___cpp2rust_list_iterator_long_long__true_::constructor_3_1(
                            __v.as_pointer(),
                            LvalueRef::bind(temporary!(
                                __tmp_0 = Rc::new(RefCell::new({
                                    std_list_long_long__std_allocator_long_long__::end_22(
                                        LvalueRef::bind(this.clone()),
                                    )
                                }))
                            )),
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                    { (*values.upgrade().deref()).begin() },
                    { (*values.upgrade().deref()).end() },
                )
            }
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
            operator_eq_3(
                LvalueRef::bind(position.as_pointer()),
                LvalueRef::bind(last.as_pointer()),
            )
        } {
            return;
        }
        'loop_: while {
            operator_ne_4(
                LvalueRef::bind(first.as_pointer()),
                LvalueRef::bind(last.as_pointer()),
            )
        } {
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
    fn __delete(this: LvalueRef<Self>, mut node: Ptr<std___cpp2rust_list_node_long_long_>) {
        let this = this.as_pointer();
        {
            __cpp2rust_delete_2(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                (node).clone(),
            )
        };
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
    pub fn insert_52_const_long_long_ptr_0(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_long_long__true_,
        mut first: Ptr<i64>,
        mut last: Ptr<i64>,
    ) -> std___cpp2rust_list_iterator_long_long__false_ {
        let this = this.as_pointer();
        let mut before: Ptr<std___cpp2rust_list_link> = field!(position.__link_, previous).cloned();
        'loop_: while { (first).clone() } != { (last).clone() } {
            {
                std_list_long_long__std_allocator_long_long__::__link(
                    LvalueRef::bind(this.clone()),
                    (position.__link_).clone(),
                    ({
                        std_list_long_long__std_allocator_long_long__::__new_75_const_long_long_ref(
                            LvalueRef::bind(this.clone()),
                            LvalueRef::bind((first).clone()),
                        )
                    })
                    .map_non_null(|__p| field_ptr!(__p, __base)),
                )
            };
            first.prefix_inc();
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
            ({
                temporary!(
                    __tmp_3 = Rc::new(RefCell::new({
                        std_list_long_long__std_allocator_long_long__::end_22(LvalueRef::bind(
                            this.clone(),
                        ))
                    }))
                );
                operator_ne_5(
                    LvalueRef::bind(position.as_pointer()),
                    LvalueRef::bind(__tmp_3.as_pointer()),
                )
            }) && (!({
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
        let rest: Value<Rest_6> = Rc::new(RefCell::new(Rest_6 {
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
    fn __new_75_const_long_long_ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<i64>>,
    ) -> Ptr<std___cpp2rust_list_node_long_long_> {
        let this = this.as_pointer();
        let args = args.const_cast();
        return {
            __cpp2rust_new_node_1(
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Clone, CppRecord, VaArg, TriviallyDefaultConstructible, CopyAssignable, MoveAssignable,
)]
#[byte_size(16)]
pub struct Rest_6 {
    #[offset(0)]
    #[byte_size(8)]
    pub self_: Ptr<std_list_long_long__std_allocator_long_long__>,
    #[offset(8)]
    #[byte_size(8)]
    pub half: Ptr<std_list_long_long__std_allocator_long_long__>,
}
impl Destructible for Rest_6 {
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Conv {
    #[offset(0)]
    pub base: i32,
}
impl Conv {
    pub fn a(this: LvalueRef<Const<Self>>, mut s: Ptr<i8>, mut n: i32) -> f64 {
        let this = this.const_cast();
        return { Conv::to_1_double(LvalueRef::bind(this.clone()), s, n) };
    }
    pub fn to_1_double(this: LvalueRef<Const<Self>>, mut s: Ptr<i8>, mut n: i32) -> f64 {
        let this = this.const_cast();
        let mut r: f64 = 0_f64;
        {
            let mut i: i32 = 0;
            'loop_: while i < n {
                'for_body: {
                    r = { r * (field!(this, base).read() as f64) } + {
                        (((elem!(s, i).read()) as i32) - (('0' as i8) as i32)) as f64
                    };
                }
                i.prefix_inc();
            }
        }
        return r;
    }
    pub fn to_1_float(this: LvalueRef<Const<Self>>, mut s: Ptr<i8>, mut n: i32) -> f32 {
        let this = this.const_cast();
        let mut r: f32 = 0_f32;
        {
            let mut i: i32 = 0;
            'loop_: while i < n {
                'for_body: {
                    r = { r * (field!(this, base).read() as f32) } + {
                        (((elem!(s, i).read()) as i32) - (('0' as i8) as i32)) as f32
                    };
                }
                i.prefix_inc();
            }
        }
        return r;
    }
}
pub fn pick_7(mut x: i32) -> i32 {
    'switch: {
        match { x } {
            __v if __v == 1 => {
                return 5;
            }
            _ => {
                {
                    std::process::abort();
                };
                return 0;
            }
        }
    };
    panic!("ub: non-void function does not return a value")
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let c: Value<Conv> = Rc::new(RefCell::new(Conv { base: 10 }));
    let mut __do_while = true;
    'loop_: while __do_while || (false) {
        __do_while = false;
        if !(({
            Conv::a(
                LvalueRef::bind(c.as_pointer()),
                Ptr::<i8>::from_string_literal(b"125"),
                3,
            )
        }) == 125_f64)
        {
            {
                std::process::abort();
            };
        }
    }
    printf!(
        b"%g %g %d\n",
        {
            Conv::a(
                LvalueRef::bind(c.as_pointer()),
                Ptr::<i8>::from_string_literal(b"125"),
                3,
            )
        },
        ({
            Conv::to_1_float(
                LvalueRef::bind(c.as_pointer()),
                Ptr::<i8>::from_string_literal(b"40"),
                2,
            )
        }) as f64,
        { pick_7(1,) }
    );
    &({
        if { (*c.borrow()).base } > 3 {
        } else {
            {
                std::process::abort();
            };
        }
    });
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"x")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
    object!(l, std_list_long_long__std_allocator_long_long__, |l| {
        temporary!(__tmp_10: Value<Box<[ i64 ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_9: Value<CxxInitializerList<i64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_11: Value<CxxAllocator<i64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_list_long_long__std_allocator_long_long__::constructor_6(
            l.clone(),
            ParameterObject::bind(temporary!(
                __tmp_9 = Rc::new(RefCell::new(CxxInitializerList::new(
                    temporary!(__tmp_10 = Rc::new(RefCell::new(Box::<[_]>::from([3_i64, 1_i64,]))))
                        .decay(),
                    2
                )))
            )),
            LvalueRef::bind(temporary!(
                __tmp_11 = Rc::new(RefCell::new(CxxAllocator::zero_init()))
            )),
        )
    });
    {
        std_list_long_long__std_allocator_long_long__::sort(LvalueRef::bind(l.as_pointer()))
    };
    let r: Value<std_reverse_iterator_std___cpp2rust_list_iterator_long_long__false__> =
        Rc::new(RefCell::new(
            <std_reverse_iterator_std___cpp2rust_list_iterator_long_long__false__>::default(),
        ));
    let it: Value<std___cpp2rust_list_iterator_long_long__false_> = Rc::new(RefCell::new(
        <std___cpp2rust_list_iterator_long_long__false_>::default(),
    ));
    MoveAssignable::move_assign(
        (it.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new({
            std_list_long_long__std_allocator_long_long__::begin_19(LvalueRef::bind(l.as_pointer()))
        })))
        .as_pointer())
        .bind_rvalue(),
    )
    .as_pointer();
    MoveAssignable::move_assign(
        (r.as_pointer()).bind_lvalue(),
        ((Rc::new(RefCell::new({
            std_list_long_long__std_allocator_long_long__::rbegin_25(LvalueRef::bind(
                l.as_pointer(),
            ))
        })))
        .as_pointer())
        .bind_rvalue(),
    )
    .as_pointer();
    printf!(
        b"%lld %lld\n",
        ({
            std___cpp2rust_list_iterator_long_long__false_::operator_deref(LvalueRef::bind(
                it.as_pointer(),
            ))
        })
        .as_pointer()
        .read(),
        ({
            std_reverse_iterator_std___cpp2rust_list_iterator_long_long__false__::operator_deref(
                LvalueRef::bind(r.as_pointer()),
            )
        })
        .as_pointer()
        .read()
    );
    0
}
impl Swappable for std___cpp2rust_list_iterator_long_long__false_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std___cpp2rust_list_iterator_long_long__false_ {
    type IndirectionResult = LvalueRef<i64>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<i64> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_list_iterator_long_long__false_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_list_iterator_long_long__false_ {
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) });
    }
}
impl Swappable for std_reverse_iterator_std___cpp2rust_list_iterator_long_long__false__ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std_reverse_iterator_std___cpp2rust_list_iterator_long_long__false__
{
    type IndirectionResult = LvalueRef<i64>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<i64> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std_reverse_iterator_std___cpp2rust_list_iterator_long_long__false__
{
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_8(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std_reverse_iterator_std___cpp2rust_list_iterator_long_long__false__
{
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write({ Self::operator_post_inc_9(LvalueRef::bind((a).clone()), 0) });
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std___cpp2rust_list_iterator_long_long__false_ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std_reverse_iterator_std___cpp2rust_list_iterator_long_long__false__
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_list_iterator_long_long__false_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std_reverse_iterator_std___cpp2rust_list_iterator_long_long__false__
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
impl CopyAssignable for std_list_long_long__std_allocator_long_long__ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_list_long_long__std_allocator_long_long__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_list_long_long__std_allocator_long_long__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_list_long_long__std_allocator_long_long__::move_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = in_place_index_0.with(|_| ());
}
