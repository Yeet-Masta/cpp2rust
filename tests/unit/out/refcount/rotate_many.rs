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
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_int__false__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_list_iterator_int__false_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_int__false__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_list_iterator_int__false__ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_int__true__ {
    #[offset(0)]
    #[byte_size(8)]
    base_: std___cpp2rust_list_iterator_int__true_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_int__true__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_list_iterator_int__true__ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_allocator_arg_t {}
pub fn __cpp2rust_new_node_0(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: LvalueRef<Const<i32>>,
) -> Ptr<std___cpp2rust_forward_node_int_> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p =
                Ptr::alloc(<std___cpp2rust_forward_node_int_ as ZeroInitialization>::zero_init());
            std___cpp2rust_forward_node_int_::constructor_1_1(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_1(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: LvalueRef<Const<i32>>,
) -> Ptr<std___cpp2rust_list_node_int_> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return {
            let __p =
                Ptr::alloc(<std___cpp2rust_list_node_int_ as ZeroInitialization>::zero_init());
            std___cpp2rust_list_node_int_::constructor_1_1(
                __p.clone(),
                LvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_2(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    mut object: Ptr<std___cpp2rust_forward_node_int_>,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_delete_3(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    mut object: Ptr<std___cpp2rust_list_node_int_>,
) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_forward_link {
    #[offset(0)]
    #[byte_size(8)]
    pub next: Ptr<std___cpp2rust_forward_link>,
}
impl std___cpp2rust_forward_link {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_forward_link {
    fn default() -> Self {
        {
            std___cpp2rust_forward_link {
                next: Ptr::<std___cpp2rust_forward_link>::null(),
            }
        }
    }
}
impl std___cpp2rust_forward_node_int_ {
    pub fn constructor_1_1(this: Ptr<Self>, args: LvalueRef<Const<i32>>) {
        let args = args.const_cast();
        field!(this, __base).write(<std___cpp2rust_forward_link>::default());
        field!(this, value).write(args.read());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std___cpp2rust_forward_node_int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: std___cpp2rust_forward_link,
    #[offset(8)]
    pub value: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_forward_iterator_int__false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_forward_link>,
}
impl std___cpp2rust_forward_iterator_int__false_ {
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_forward_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (field!(this, __link_).cloned())
                .map_non_null(|__p| __p.derived_ptr::<std___cpp2rust_forward_node_int_>(
                    offset_of_field!(std___cpp2rust_forward_node_int_, __base)
                )),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_forward_iterator_int__false_> {
        let this = this.as_pointer();
        field!(this, __link_).write(field!(field!(this, __link_).cloned(), next).cloned());
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_forward_iterator_int__false_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_forward_iterator_int__false_ =
            (*this.upgrade().deref()).clone();
        field!(this, __link_).write(field!(field!(this, __link_).cloned(), next).cloned());
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_forward_iterator_int__false_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = ForwardIteratorTag;
}
impl std___cpp2rust_forward_iterator_int__true_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        other: LvalueRef<Const<std___cpp2rust_forward_iterator_int__false_>>,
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
pub struct std___cpp2rust_forward_iterator_int__true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_forward_link>,
}
impl std___cpp2rust_forward_iterator_int__true_ {}
impl IteratorTraits for std___cpp2rust_forward_iterator_int__true_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = ForwardIteratorTag;
}
pub fn operator_eq_4(
    a: LvalueRef<Const<std___cpp2rust_forward_iterator_int__false_>>,
    b: LvalueRef<Const<std___cpp2rust_forward_iterator_int__false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } == { field!(b, __link_).cloned() };
}
pub fn operator_ne_5(
    a: LvalueRef<Const<std___cpp2rust_forward_iterator_int__false_>>,
    b: LvalueRef<Const<std___cpp2rust_forward_iterator_int__false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } != { field!(b, __link_).cloned() };
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(16)]
pub struct std_forward_list_int__std_allocator_int__ {
    #[offset(0)]
    #[byte_size(8)]
    head_: Ptr<std___cpp2rust_forward_link>,
    #[offset(8)]
    #[byte_size(1)]
    allocator_: CxxAllocator<i32>,
}
impl std_forward_list_int__std_allocator_int__ {
    pub fn constructor_6(
        this: Ptr<Self>,
        values: ParameterObject<CxxInitializerList<i32>>,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let values = values.as_pointer();
        let allocator = allocator.const_cast();
        field!(this, head_).write(Ptr::alloc(<std___cpp2rust_forward_link>::default()));
        field!(this, allocator_).write(Default::default());
        {
            temporary!(__tmp_0: Value<std___cpp2rust_forward_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_forward_list_int__std_allocator_int__::insert_after_40_const_int_ptr_0(
                    LvalueRef::bind(this.clone()),
                    {
                        let __v: Value<std___cpp2rust_forward_iterator_int__true_> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std___cpp2rust_forward_iterator_int__true_::constructor_3_1(
                            __v.as_pointer(),
                            LvalueRef::bind(temporary!(
                                __tmp_0 = Rc::new(RefCell::new({
                                    std_forward_list_int__std_allocator_int__::before_begin_19(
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
    pub fn before_begin_19(this: LvalueRef<Self>) -> std___cpp2rust_forward_iterator_int__false_ {
        let this = this.as_pointer();
        return {
            let __v: Value<std___cpp2rust_forward_iterator_int__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_forward_iterator_int__false_::constructor_2(
                __v.as_pointer(),
                field!(this, head_).cloned(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn begin_22(this: LvalueRef<Self>) -> std___cpp2rust_forward_iterator_int__false_ {
        let this = this.as_pointer();
        return {
            let __v: Value<std___cpp2rust_forward_iterator_int__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_forward_iterator_int__false_::constructor_2(
                __v.as_pointer(),
                field!(field!(this, head_).cloned(), next).cloned(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn end_25(this: LvalueRef<Self>) -> std___cpp2rust_forward_iterator_int__false_ {
        let this = this.as_pointer();
        return {
            let __v: Value<std___cpp2rust_forward_iterator_int__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_forward_iterator_int__false_::constructor_2(
                __v.as_pointer(),
                Ptr::<std___cpp2rust_forward_link>::null(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn erase_after_43(
        this: LvalueRef<Self>,
        mut first: std___cpp2rust_forward_iterator_int__true_,
        mut last: std___cpp2rust_forward_iterator_int__true_,
    ) -> std___cpp2rust_forward_iterator_int__false_ {
        let this = this.as_pointer();
        'loop_: while { field!(first.__link_, next).cloned() } != { (last.__link_).clone() } {
            {
                std_forward_list_int__std_allocator_int__::__delete(
                    LvalueRef::bind(this.clone()),
                    {
                        std_forward_list_int__std_allocator_int__::__unlink_after(
                            (first.__link_).clone(),
                        )
                    },
                )
            };
        }
        return {
            let __v: Value<std___cpp2rust_forward_iterator_int__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_forward_iterator_int__false_::constructor_2(
                __v.as_pointer(),
                (last.__link_).clone(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn clear(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            temporary!(__tmp_1: Value<std___cpp2rust_forward_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_2: Value<std___cpp2rust_forward_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_forward_list_int__std_allocator_int__::erase_after_43(
                    LvalueRef::bind(this.clone()),
                    {
                        let __v: Value<std___cpp2rust_forward_iterator_int__true_> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std___cpp2rust_forward_iterator_int__true_::constructor_3_1(
                            __v.as_pointer(),
                            LvalueRef::bind(temporary!(
                                __tmp_1 = Rc::new(RefCell::new({
                                    std_forward_list_int__std_allocator_int__::before_begin_19(
                                        LvalueRef::bind(this.clone()),
                                    )
                                }))
                            )),
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                    {
                        let __v: Value<std___cpp2rust_forward_iterator_int__true_> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std___cpp2rust_forward_iterator_int__true_::constructor_3_1(
                            __v.as_pointer(),
                            LvalueRef::bind(temporary!(
                                __tmp_2 = Rc::new(RefCell::new({
                                    std_forward_list_int__std_allocator_int__::end_25(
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
    }
    fn __delete(this: LvalueRef<Self>, mut node: Ptr<std___cpp2rust_forward_node_int_>) {
        let this = this.as_pointer();
        {
            __cpp2rust_delete_2(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                (node).clone(),
            )
        };
    }
    fn __link(
        mut before: Ptr<std___cpp2rust_forward_link>,
        mut link: Ptr<std___cpp2rust_forward_link>,
    ) -> std___cpp2rust_forward_iterator_int__false_ {
        field!(link, next).write(field!(before, next).cloned());
        field!(before, next).write((link).clone());
        return {
            let __v: Value<std___cpp2rust_forward_iterator_int__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_forward_iterator_int__false_::constructor_2(
                __v.as_pointer(),
                (link).clone(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn __unlink_after(
        mut before: Ptr<std___cpp2rust_forward_link>,
    ) -> Ptr<std___cpp2rust_forward_node_int_> {
        let mut link: Ptr<std___cpp2rust_forward_link> = field!(before, next).cloned();
        field!(before, next).write(field!(link, next).cloned());
        return (link).map_non_null(|__p| {
            __p.derived_ptr::<std___cpp2rust_forward_node_int_>(offset_of_field!(
                std___cpp2rust_forward_node_int_,
                __base
            ))
        });
    }
    pub fn insert_after_40_const_int_ptr_0(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_forward_iterator_int__true_,
        mut first: Ptr<i32>,
        mut last: Ptr<i32>,
    ) -> std___cpp2rust_forward_iterator_int__false_ {
        let this = this.as_pointer();
        object!(
            inserted,
            std___cpp2rust_forward_iterator_int__false_::constructor_2((position.__link_).clone())
        );
        'loop_: while { (first).clone() } != { (last).clone() } {
            MoveAssignable::move_assign(
                (inserted.as_pointer()).bind_lvalue(),
                ((Rc::new(RefCell::new({
                    std_forward_list_int__std_allocator_int__::__link(
                        { (*inserted.borrow()).__link_.clone() },
                        ({
                            std_forward_list_int__std_allocator_int__::__new_65_const_int_ref(
                                LvalueRef::bind(this.clone()),
                                LvalueRef::bind((first).clone()),
                            )
                        })
                        .map_non_null(|__p| field_ptr!(__p, __base)),
                    )
                })))
                .as_pointer())
                .bind_rvalue(),
            )
            .as_pointer();
            first.prefix_inc();
        }
        return (*inserted.borrow()).clone();
    }
    fn __new_65_const_int_ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<i32>>,
    ) -> Ptr<std___cpp2rust_forward_node_int_> {
        let this = this.as_pointer();
        let args = args.const_cast();
        return {
            __cpp2rust_new_node_0(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                LvalueRef::bind((args).clone()),
            )
        };
    }
}
impl Destructible for std_forward_list_int__std_allocator_int__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_forward_list_int__std_allocator_int__::clear(LvalueRef::bind(this.clone()))
        };
        field!(this, head_).cloned().delete();
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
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
impl std___cpp2rust_list_node_int_ {
    pub fn constructor_1_1(this: Ptr<Self>, args: LvalueRef<Const<i32>>) {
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
pub struct std___cpp2rust_list_node_int_ {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: std___cpp2rust_list_link,
    #[offset(16)]
    pub value: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_list_iterator_int__false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_list_link>,
}
impl std___cpp2rust_list_iterator_int__false_ {
    pub fn constructor_2(this: Ptr<Self>, mut link: Ptr<std___cpp2rust_list_link>) {
        field!(this, __link_).write((link).clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(
            (field!(this, __link_).cloned()).map_non_null(|__p| __p
                .derived_ptr::<std___cpp2rust_list_node_int_>(offset_of_field!(
                    std___cpp2rust_list_node_int_,
                    __base
                ))),
            value
        ));
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_list_iterator_int__false_> {
        let this = this.as_pointer();
        field!(this, __link_).write(field!(field!(this, __link_).cloned(), next).cloned());
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_list_iterator_int__false_ = (*this.upgrade().deref()).clone();
        field!(this, __link_).write(field!(field!(this, __link_).cloned(), next).cloned());
        return old;
    }
    pub fn operator_dec_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_list_iterator_int__false_> {
        let this = this.as_pointer();
        field!(this, __link_).write(field!(field!(this, __link_).cloned(), previous).cloned());
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits for std___cpp2rust_list_iterator_int__false_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl std___cpp2rust_list_iterator_int__true_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        other: LvalueRef<Const<std___cpp2rust_list_iterator_int__false_>>,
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
pub struct std___cpp2rust_list_iterator_int__true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __link_: Ptr<std___cpp2rust_list_link>,
}
impl std___cpp2rust_list_iterator_int__true_ {}
impl IteratorTraits for std___cpp2rust_list_iterator_int__true_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub fn operator_eq_6(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_int__false_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_int__false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } == { field!(b, __link_).cloned() };
}
pub fn operator_ne_7(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_int__false_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_int__false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, __link_).cloned() } != { field!(b, __link_).cloned() };
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(24)]
pub struct std_list_int__std_allocator_int__ {
    #[offset(0)]
    #[byte_size(8)]
    end_: Ptr<std___cpp2rust_list_link>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    #[byte_size(1)]
    allocator_: CxxAllocator<i32>,
}
impl std_list_int__std_allocator_int__ {
    pub fn constructor_6(
        this: Ptr<Self>,
        values: ParameterObject<CxxInitializerList<i32>>,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let values = values.as_pointer();
        let allocator = allocator.const_cast();
        field!(this, end_).write(Ptr::alloc(<std___cpp2rust_list_link>::default()));
        field!(this, size_).write(0_usize);
        field!(this, allocator_).write(Default::default());
        {
            std_list_int__std_allocator_int__::__reset(LvalueRef::bind(this.clone()))
        };
        {
            temporary!(__tmp_3: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_list_int__std_allocator_int__::insert_52_const_int_ptr_0(
                    LvalueRef::bind(this.clone()),
                    {
                        let __v: Value<std___cpp2rust_list_iterator_int__true_> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                            __v.as_pointer(),
                            LvalueRef::bind(temporary!(
                                __tmp_3 = Rc::new(RefCell::new({
                                    std_list_int__std_allocator_int__::end_22(LvalueRef::bind(
                                        this.clone(),
                                    ))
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
    pub fn begin_19(this: LvalueRef<Self>) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_pointer();
        return {
            let __v: Value<std___cpp2rust_list_iterator_int__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_int__false_::constructor_2(
                __v.as_pointer(),
                field!(field!(this, end_).cloned(), next).cloned(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn end_22(this: LvalueRef<Self>) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_pointer();
        return {
            let __v: Value<std___cpp2rust_list_iterator_int__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_int__false_::constructor_2(
                __v.as_pointer(),
                field!(this, end_).cloned(),
            );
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
                std_list_int__std_allocator_int__::__delete(
                    LvalueRef::bind(this.clone()),
                    (link).map_non_null(|__p| {
                        __p.derived_ptr::<std___cpp2rust_list_node_int_>(offset_of_field!(
                            std___cpp2rust_list_node_int_,
                            __base
                        ))
                    }),
                )
            };
            link = (next).clone();
        }
        ({ std_list_int__std_allocator_int__::__reset(LvalueRef::bind(this.clone())) });
    }
    fn __delete(this: LvalueRef<Self>, mut node: Ptr<std___cpp2rust_list_node_int_>) {
        let this = this.as_pointer();
        {
            __cpp2rust_delete_3(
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
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_pointer();
        field!(link, next).write((next).clone());
        field!(link, previous).write(field!(next, previous).cloned());
        field!(field!(next, previous).cloned(), next).write((link).clone());
        field!(next, previous).write((link).clone());
        field!(this, size_).with_mut(|__v| {
            __v.prefix_inc();
        });
        return {
            let __v: Value<std___cpp2rust_list_iterator_int__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_int__false_::constructor_2(
                __v.as_pointer(),
                (link).clone(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn insert_52_const_int_ptr_0(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_int__true_,
        mut first: Ptr<i32>,
        mut last: Ptr<i32>,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_pointer();
        let mut before: Ptr<std___cpp2rust_list_link> = field!(position.__link_, previous).cloned();
        'loop_: while { (first).clone() } != { (last).clone() } {
            {
                std_list_int__std_allocator_int__::__link(
                    LvalueRef::bind(this.clone()),
                    (position.__link_).clone(),
                    ({
                        std_list_int__std_allocator_int__::__new_75_const_int_ref(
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
            let __v: Value<std___cpp2rust_list_iterator_int__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_list_iterator_int__false_::constructor_2(
                __v.as_pointer(),
                field!(before, next).cloned(),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn __new_75_const_int_ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<i32>>,
    ) -> Ptr<std___cpp2rust_list_node_int_> {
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
impl Destructible for std_list_int__std_allocator_int__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            std_list_int__std_allocator_int__::clear(LvalueRef::bind(this.clone()))
        };
        field!(this, end_).cloned().delete();
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(mut v, CxxVector<i32>, |v| CxxVector::construct(
        v,
        (100000_usize,)
    ));
    {
        temporary!(__tmp_4: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_5: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_4 = Rc::new(RefCell::new((v).begin())));
            temporary!(__tmp_5 = Rc::new(RefCell::new((v).end())));
            iota_8(
                ParameterObject::bind(__tmp_4.as_pointer()),
                ParameterObject::bind(__tmp_5.as_pointer()),
                0,
            )
        }
    };
    object!(it, RandomAccessIterator<i32>, |it| {
        temporary!(__tmp_6: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_8: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_7: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_9: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_6 = Rc::new(RefCell::new((v).begin())));
            temporary!(__tmp_7, {
                let __n: Value<isize> = Rc::new(RefCell::new(1_isize));
                Addition::addition(
                    __tmp_7.as_pointer(),
                    (temporary!(__tmp_8 = Rc::new(RefCell::new((v).begin())))).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
            });
            temporary!(__tmp_9 = Rc::new(RefCell::new((v).end())));
            rotate_9(
                it.clone(),
                ParameterObject::bind(__tmp_6.as_pointer()),
                ParameterObject::bind(__tmp_7.as_pointer()),
                ParameterObject::bind(__tmp_9.as_pointer()),
            )
        }
    });
    {
        temporary!(__tmp_11: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d %d %d\n",
            (match (temporary!(__tmp_11 = Rc::new(RefCell::new((v).begin()))),) {
                (__tmp_10,) => {
                    {
                        let __r: Value<isize> = Rc::new(RefCell::new(0));
                        Subtraction::subtraction(
                            __r.as_pointer(),
                            (it.as_pointer()).bind_lvalue_const(),
                            ((__tmp_10).clone()).bind_lvalue_const(),
                        );
                        __r.as_pointer().read()
                    }
                }
            }) as i32,
            (v).element(0_usize).read(),
            (v).back().read()
        )
    };
    {
        temporary!(__tmp_13: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_15: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_14: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_16: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_12: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        MoveAssignable::move_assign(
            (it.as_pointer()).bind_lvalue(),
            (temporary!(__tmp_12, {
                temporary!(__tmp_13 = Rc::new(RefCell::new((v).begin())));
                temporary!(__tmp_14, {
                    let __n: Value<isize> = Rc::new(RefCell::new(3_isize));
                    Subtraction::subtraction(
                        __tmp_14.as_pointer(),
                        (temporary!(__tmp_15 = Rc::new(RefCell::new((v).end()))))
                            .bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                });
                temporary!(__tmp_16 = Rc::new(RefCell::new((v).end())));
                rotate_9(
                    __tmp_12.as_pointer(),
                    ParameterObject::bind(__tmp_13.as_pointer()),
                    ParameterObject::bind(__tmp_14.as_pointer()),
                    ParameterObject::bind(__tmp_16.as_pointer()),
                )
            }))
            .bind_rvalue(),
        )
        .as_pointer()
    };
    {
        temporary!(__tmp_18: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d %d %d\n",
            (match (temporary!(__tmp_18 = Rc::new(RefCell::new((v).begin()))),) {
                (__tmp_17,) => {
                    {
                        let __r: Value<isize> = Rc::new(RefCell::new(0));
                        Subtraction::subtraction(
                            __r.as_pointer(),
                            (it.as_pointer()).bind_lvalue_const(),
                            ((__tmp_17).clone()).bind_lvalue_const(),
                        );
                        __r.as_pointer().read()
                    }
                }
            }) as i32,
            (v).element(0_usize).read(),
            (v).back().read()
        )
    };
    {
        temporary!(__tmp_20: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_21: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_19: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        MoveAssignable::move_assign(
            (it.as_pointer()).bind_lvalue(),
            (temporary!(__tmp_19, {
                temporary!(__tmp_20 = Rc::new(RefCell::new((v).begin())));
                temporary!(__tmp_21 = Rc::new(RefCell::new((v).end())));
                stable_partition_10(
                    __tmp_19.as_pointer(),
                    ParameterObject::bind(__tmp_20.as_pointer()),
                    ParameterObject::bind(__tmp_21.as_pointer()),
                    FnPtr::<fn(i32) -> bool>::new(|mut x: i32| -> bool {
                        {
                            return (x % 3) == 0;
                        }
                    }),
                )
            }))
            .bind_rvalue(),
        )
        .as_pointer()
    };
    {
        temporary!(__tmp_23: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d %d %d\n",
            (match (temporary!(__tmp_23 = Rc::new(RefCell::new((v).begin()))),) {
                (__tmp_22,) => {
                    {
                        let __r: Value<isize> = Rc::new(RefCell::new(0));
                        Subtraction::subtraction(
                            __r.as_pointer(),
                            (it.as_pointer()).bind_lvalue_const(),
                            ((__tmp_22).clone()).bind_lvalue_const(),
                        );
                        __r.as_pointer().read()
                    }
                }
            }) as i32,
            (v).element(1_usize).read(),
            (v).back().read()
        )
    };
    {
        let mut k: i32 = 0;
        'loop_: while k <= 7 {
            'for_body: {
                object!(f, std_forward_list_int__std_allocator_int__, |f| {
                    temporary!(__tmp_25: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..7).map(|_| ZeroInitialization::zero_init()).collect())));
                    temporary!(__tmp_24: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_26: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    std_forward_list_int__std_allocator_int__::constructor_6(
                        f.clone(),
                        ParameterObject::bind(temporary!(
                            __tmp_24 = Rc::new(RefCell::new(CxxInitializerList::new(
                                temporary!(
                                    __tmp_25 = Rc::new(RefCell::new(Box::<[_]>::from([
                                        1, 2, 3, 4, 5, 6, 7,
                                    ])))
                                )
                                .decay(),
                                7
                            )))
                        )),
                        LvalueRef::bind(temporary!(
                            __tmp_26 = Rc::new(RefCell::new(CxxAllocator::zero_init()))
                        )),
                    )
                });
                let mut m: std___cpp2rust_forward_iterator_int__false_ = {
                    rotate_11(
                        {
                            std_forward_list_int__std_allocator_int__::begin_22(LvalueRef::bind(
                                f.as_pointer(),
                            ))
                        },
                        {
                            next_12(
                                {
                                    std_forward_list_int__std_allocator_int__::begin_22(
                                        LvalueRef::bind(f.as_pointer()),
                                    )
                                },
                                k as isize,
                            )
                        },
                        {
                            std_forward_list_int__std_allocator_int__::end_25(LvalueRef::bind(
                                f.as_pointer(),
                            ))
                        },
                    )
                };
                {
                    let __begin2: Value<std___cpp2rust_forward_iterator_int__false_> =
                        Rc::new(RefCell::new({
                            std_forward_list_int__std_allocator_int__::begin_22(LvalueRef::bind(
                                f.as_pointer(),
                            ))
                        }));
                    let __end2: Value<std___cpp2rust_forward_iterator_int__false_> =
                        Rc::new(RefCell::new({
                            std_forward_list_int__std_allocator_int__::end_25(LvalueRef::bind(
                                f.as_pointer(),
                            ))
                        }));
                    'loop_: while {
                        operator_ne_5(
                            LvalueRef::bind(__begin2.as_pointer()),
                            LvalueRef::bind(__end2.as_pointer()),
                        )
                    } {
                        'for_body: {
                            let mut x: i32 = ({
                                std___cpp2rust_forward_iterator_int__false_::operator_deref(
                                    LvalueRef::bind(__begin2.as_pointer()),
                                )
                            })
                            .as_pointer()
                            .read();
                            printf!(b"%d", x);
                        }
                        std___cpp2rust_forward_iterator_int__false_::operator_inc_6(
                            LvalueRef::bind(__begin2.as_pointer()),
                        );
                    }
                }
                printf!(
                    b" %d\n",
                    ({
                        distance_13(
                            {
                                std_forward_list_int__std_allocator_int__::begin_22(
                                    LvalueRef::bind(f.as_pointer()),
                                )
                            },
                            (m).clone(),
                        )
                    }) as i32
                );
            }
            k.prefix_inc();
        }
    }
    object!(l, std_list_int__std_allocator_int__, |l| {
        temporary!(__tmp_28: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..6).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_27: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_29: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_list_int__std_allocator_int__::constructor_6(
            l.clone(),
            ParameterObject::bind(temporary!(
                __tmp_27 = Rc::new(RefCell::new(CxxInitializerList::new(
                    temporary!(
                        __tmp_28 = Rc::new(RefCell::new(Box::<[_]>::from([5, 1, 4, 2, 3, 6,])))
                    )
                    .decay(),
                    6
                )))
            )),
            LvalueRef::bind(temporary!(
                __tmp_29 = Rc::new(RefCell::new(CxxAllocator::zero_init()))
            )),
        )
    });
    let calls: Value<i32> = Rc::new(RefCell::new(0));
    let p: Value<std___cpp2rust_list_iterator_int__false_> = Rc::new(RefCell::new({
        stable_partition_14(
            { std_list_int__std_allocator_int__::begin_19(LvalueRef::bind(l.as_pointer())) },
            { std_list_int__std_allocator_int__::end_22(LvalueRef::bind(l.as_pointer())) },
            lambda!(
                {
                    let calls: Ptr<i32> = calls.as_pointer();
                },
                |mut x: i32| -> bool {
                    calls.with_mut(|__v| {
                        __v.prefix_inc();
                    });
                    return (x % 2) == 0;
                }
            ),
        )
    }));
    {
        let __begin1: Value<std___cpp2rust_list_iterator_int__false_> = Rc::new(RefCell::new({
            std_list_int__std_allocator_int__::begin_19(LvalueRef::bind(l.as_pointer()))
        }));
        let __end1: Value<std___cpp2rust_list_iterator_int__false_> = Rc::new(RefCell::new({
            std_list_int__std_allocator_int__::end_22(LvalueRef::bind(l.as_pointer()))
        }));
        'loop_: while {
            operator_ne_7(
                LvalueRef::bind(__begin1.as_pointer()),
                LvalueRef::bind(__end1.as_pointer()),
            )
        } {
            'for_body: {
                let mut x: i32 = ({
                    std___cpp2rust_list_iterator_int__false_::operator_deref(LvalueRef::bind(
                        __begin1.as_pointer(),
                    ))
                })
                .as_pointer()
                .read();
                printf!(b"%d", x);
            }
            std___cpp2rust_list_iterator_int__false_::operator_inc_6(LvalueRef::bind(
                __begin1.as_pointer(),
            ));
        }
    }
    printf!(
        b" %d %d\n",
        ({
            std___cpp2rust_list_iterator_int__false_::operator_deref(LvalueRef::bind(
                p.as_pointer(),
            ))
        })
        .as_pointer()
        .read(),
        *calls.borrow()
    );
    object!(mut w, CxxVector<i32>, |w| CxxVector::construct(
        w,
        (20000_usize,)
    ));
    {
        let mut i: i32 = 0;
        'loop_: while i < 10000 {
            'for_body: {
                let __rhs = 2 * i;
                (w).element(i as usize).write(__rhs);
                let __rhs = (2 * i) + 1;
                (w).element((i + 10000) as usize).write(__rhs);
            }
            i.prefix_inc();
        }
    }
    {
        temporary!(__tmp_30: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_32: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_31: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_33: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_30 = Rc::new(RefCell::new((w).begin())));
            temporary!(__tmp_31, {
                let __n: Value<isize> = Rc::new(RefCell::new(10000_isize));
                Addition::addition(
                    __tmp_31.as_pointer(),
                    (temporary!(__tmp_32 = Rc::new(RefCell::new((w).begin())))).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
            });
            temporary!(__tmp_33 = Rc::new(RefCell::new((w).end())));
            inplace_merge_15(
                ParameterObject::bind(__tmp_30.as_pointer()),
                ParameterObject::bind(__tmp_31.as_pointer()),
                ParameterObject::bind(__tmp_33.as_pointer()),
            )
        }
    };
    {
        temporary!(__tmp_34: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_35: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d\n",
            ({
                temporary!(__tmp_34 = Rc::new(RefCell::new((w).begin())));
                temporary!(__tmp_35 = Rc::new(RefCell::new((w).end())));
                is_sorted_16(
                    ParameterObject::bind(__tmp_34.as_pointer()),
                    ParameterObject::bind(__tmp_35.as_pointer()),
                )
            }) as i32
        )
    };
    0
}
pub fn advance_by_17(
    it: LvalueRef<std___cpp2rust_forward_iterator_int__false_>,
    mut n: i64,
    _a2: InputIteratorTag,
) {
    let it = it.as_pointer();
    let _a2: Value<InputIteratorTag> = Rc::new(RefCell::new(_a2));
    'loop_: while n > 0_i64 {
        'for_body: {
            std___cpp2rust_forward_iterator_int__false_::operator_inc_6(LvalueRef::bind(
                (it).clone(),
            ));
        }
        n.prefix_dec();
    }
}
pub fn advance_by_18(
    it: LvalueRef<std___cpp2rust_list_iterator_int__false_>,
    mut n: i64,
    _a2: BidirectionalIteratorTag,
) {
    let it = it.as_pointer();
    let _a2: Value<BidirectionalIteratorTag> = Rc::new(RefCell::new(_a2));
    'loop_: while n > 0_i64 {
        'for_body: {
            std___cpp2rust_list_iterator_int__false_::operator_inc_6(LvalueRef::bind((it).clone()));
        }
        n.prefix_dec();
    }
    'loop_: while n < 0_i64 {
        'for_body: {
            std___cpp2rust_list_iterator_int__false_::operator_dec_8(LvalueRef::bind((it).clone()));
        }
        n.prefix_inc();
    }
}
pub fn advance_by_19(
    it: LvalueRef<RandomAccessIterator<i32>>,
    mut n: i64,
    _a2: RandomAccessIteratorTag,
) {
    let it = it.as_pointer();
    let _a2: Value<RandomAccessIteratorTag> = Rc::new(RefCell::new(_a2));
    {
        let __n: Value<isize> = Rc::new(RefCell::new(n as isize));
        AdditionAssignment::addition_assignment(
            ((it).clone()).bind_lvalue(),
            __n.as_pointer().bind_lvalue_const(),
        )
        .as_pointer()
    };
}
pub fn advance_20(it: LvalueRef<std___cpp2rust_forward_iterator_int__false_>, mut n: i64) {
    let it = it.as_pointer();
    {
        advance_by_17(LvalueRef::bind((it).clone()), n, InputIteratorTag)
    };
}
pub fn advance_21(it: LvalueRef<RandomAccessIterator<i32>>, mut n: i64) {
    let it = it.as_pointer();
    {
        advance_by_19(LvalueRef::bind((it).clone()), n, RandomAccessIteratorTag)
    };
}
pub fn advance_22(it: LvalueRef<std___cpp2rust_list_iterator_int__false_>, mut n: i64) {
    let it = it.as_pointer();
    {
        advance_by_18(LvalueRef::bind((it).clone()), n, BidirectionalIteratorTag)
    };
}
pub fn distance_between_23(
    first: std___cpp2rust_forward_iterator_int__false_,
    last: std___cpp2rust_forward_iterator_int__false_,
    _a2: InputIteratorTag,
) -> isize {
    let first: Value<std___cpp2rust_forward_iterator_int__false_> = Rc::new(RefCell::new(first));
    let last: Value<std___cpp2rust_forward_iterator_int__false_> = Rc::new(RefCell::new(last));
    let _a2: Value<InputIteratorTag> = Rc::new(RefCell::new(_a2));
    let mut n: isize = 0_isize;
    'loop_: while {
        operator_ne_5(
            LvalueRef::bind(first.as_pointer()),
            LvalueRef::bind(last.as_pointer()),
        )
    } {
        'for_body: {
            n.prefix_inc();
        }
        std___cpp2rust_forward_iterator_int__false_::operator_inc_6(LvalueRef::bind(
            first.as_pointer(),
        ));
    }
    return n;
}
pub fn distance_between_24(
    first: std___cpp2rust_list_iterator_int__false_,
    last: std___cpp2rust_list_iterator_int__false_,
    _a2: InputIteratorTag,
) -> isize {
    let first: Value<std___cpp2rust_list_iterator_int__false_> = Rc::new(RefCell::new(first));
    let last: Value<std___cpp2rust_list_iterator_int__false_> = Rc::new(RefCell::new(last));
    let _a2: Value<InputIteratorTag> = Rc::new(RefCell::new(_a2));
    let mut n: isize = 0_isize;
    'loop_: while {
        operator_ne_7(
            LvalueRef::bind(first.as_pointer()),
            LvalueRef::bind(last.as_pointer()),
        )
    } {
        'for_body: {
            n.prefix_inc();
        }
        std___cpp2rust_list_iterator_int__false_::operator_inc_6(LvalueRef::bind(
            first.as_pointer(),
        ));
    }
    return n;
}
pub fn distance_between_25(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    _a2: RandomAccessIteratorTag,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let _a2: Value<RandomAccessIteratorTag> = Rc::new(RefCell::new(_a2));
    return {
        let __r: Value<isize> = Rc::new(RefCell::new(0));
        Subtraction::subtraction(
            __r.as_pointer(),
            ((last).clone()).bind_lvalue_const(),
            ((first).clone()).bind_lvalue_const(),
        );
        __r.as_pointer().read()
    };
}
pub fn distance_26(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    {
        temporary!(__tmp_36: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_37: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return {
            temporary!(
                __tmp_36,
                Constructor::construct(
                    __tmp_36.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_37,
                Constructor::construct(
                    __tmp_37.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            distance_between_25(
                ParameterObject::bind(__tmp_36.as_pointer()),
                ParameterObject::bind(__tmp_37.as_pointer()),
                RandomAccessIteratorTag,
            )
        };
    };
}
pub fn distance_13(
    mut first: std___cpp2rust_forward_iterator_int__false_,
    mut last: std___cpp2rust_forward_iterator_int__false_,
) -> isize {
    return { distance_between_23(first, last, InputIteratorTag) };
}
pub fn distance_27(
    mut first: std___cpp2rust_list_iterator_int__false_,
    mut last: std___cpp2rust_list_iterator_int__false_,
) -> isize {
    return { distance_between_24(first, last, InputIteratorTag) };
}
pub fn next_12(
    it: std___cpp2rust_forward_iterator_int__false_,
    mut n: isize,
) -> std___cpp2rust_forward_iterator_int__false_ {
    let it: Value<std___cpp2rust_forward_iterator_int__false_> = Rc::new(RefCell::new(it));
    {
        advance_20(LvalueRef::bind(it.as_pointer()), n as i64)
    };
    return (*it.borrow()).clone();
}
pub fn iter_swap_28(
    a: ParameterObject<RandomAccessIterator<i32>>,
    b: ParameterObject<RandomAccessIterator<i32>>,
) {
    let a = a.as_pointer();
    let b = b.as_pointer();
    swap(
        ((Indirection::indirection(((a).clone()).bind_lvalue_const())).as_pointer()).bind_lvalue(),
        ((Indirection::indirection(((b).clone()).bind_lvalue_const())).as_pointer()).bind_lvalue(),
    );
}
pub fn iter_swap_29(
    a: std___cpp2rust_forward_iterator_int__false_,
    b: std___cpp2rust_forward_iterator_int__false_,
) {
    let a: Value<std___cpp2rust_forward_iterator_int__false_> = Rc::new(RefCell::new(a));
    let b: Value<std___cpp2rust_forward_iterator_int__false_> = Rc::new(RefCell::new(b));
    swap(
        (({
            std___cpp2rust_forward_iterator_int__false_::operator_deref(LvalueRef::bind(
                a.as_pointer(),
            ))
        })
        .as_pointer())
        .bind_lvalue(),
        (({
            std___cpp2rust_forward_iterator_int__false_::operator_deref(LvalueRef::bind(
                b.as_pointer(),
            ))
        })
        .as_pointer())
        .bind_lvalue(),
    );
}
pub fn iter_swap_30(
    a: std___cpp2rust_list_iterator_int__false_,
    b: std___cpp2rust_list_iterator_int__false_,
) {
    let a: Value<std___cpp2rust_list_iterator_int__false_> = Rc::new(RefCell::new(a));
    let b: Value<std___cpp2rust_list_iterator_int__false_> = Rc::new(RefCell::new(b));
    swap(
        (({
            std___cpp2rust_list_iterator_int__false_::operator_deref(LvalueRef::bind(
                a.as_pointer(),
            ))
        })
        .as_pointer())
        .bind_lvalue(),
        (({
            std___cpp2rust_list_iterator_int__false_::operator_deref(LvalueRef::bind(
                b.as_pointer(),
            ))
        })
        .as_pointer())
        .bind_lvalue(),
    );
}
pub fn rotate_9(
    __return: Ptr<RandomAccessIterator<i32>>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    middle: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first = first.as_pointer();
    let middle = middle.as_pointer();
    let last = last.as_pointer();
    if Cpp17EqualityComparable::is_equal(
        ((first).clone()).bind_lvalue_const(),
        ((middle).clone()).bind_lvalue_const(),
    ) {
        Constructor::construct(__return.clone(), (((last).clone()).bind_rvalue(),));
        return;
    }
    if Cpp17EqualityComparable::is_equal(
        ((middle).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        Constructor::construct(__return.clone(), (((first).clone()).bind_rvalue(),));
        return;
    }
    object!(write, RandomAccessIterator<i32>, |write| {
        Constructor::construct(write.clone(), (((first).clone()).bind_lvalue_const(),))
    });
    object!(next_read, RandomAccessIterator<i32>, |next_read| {
        Constructor::construct(next_read.clone(), (((first).clone()).bind_lvalue_const(),))
    });
    {
        object!(read, RandomAccessIterator<i32>, |read| {
            Constructor::construct(read.clone(), (((middle).clone()).bind_lvalue_const(),))
        });
        'loop_: while NotEqualComparable::is_not_equal(
            (read.as_pointer()).bind_lvalue_const(),
            ((last).clone()).bind_lvalue_const(),
        ) {
            'for_body: {
                if Cpp17EqualityComparable::is_equal(
                    (write.as_pointer()).bind_lvalue_const(),
                    (next_read.as_pointer()).bind_lvalue_const(),
                ) {
                    CopyAssignable::copy_assign(
                        (next_read.as_pointer()).bind_lvalue(),
                        (read.as_pointer()).bind_lvalue_const(),
                    )
                    .as_pointer();
                }
                {
                    temporary!(__tmp_38: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_39: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        temporary!(
                            __tmp_38,
                            Constructor::construct(
                                __tmp_38.as_pointer(),
                                ((write.as_pointer()).bind_lvalue_const(),)
                            )
                        );
                        temporary!(
                            __tmp_39,
                            Constructor::construct(
                                __tmp_39.as_pointer(),
                                ((read.as_pointer()).bind_lvalue_const(),)
                            )
                        );
                        iter_swap_28(
                            ParameterObject::bind(__tmp_38.as_pointer()),
                            ParameterObject::bind(__tmp_39.as_pointer()),
                        )
                    }
                };
                PrefixIncrement::prefix_increment((write.as_pointer()).bind_lvalue()).as_pointer();
            }
            PrefixIncrement::prefix_increment((read.as_pointer()).bind_lvalue()).as_pointer();
        }
    }
    object!(result, RandomAccessIterator<i32>, |result| {
        Constructor::construct(result.clone(), ((write.as_pointer()).bind_lvalue_const(),))
    });
    'loop_: while NotEqualComparable::is_not_equal(
        (write.as_pointer()).bind_lvalue_const(),
        (next_read.as_pointer()).bind_lvalue_const(),
    ) {
        object!(next_middle, RandomAccessIterator<i32>, |next_middle| {
            Constructor::construct(
                next_middle.clone(),
                ((next_read.as_pointer()).bind_lvalue_const(),),
            )
        });
        CopyAssignable::copy_assign(
            (next_read.as_pointer()).bind_lvalue(),
            (write.as_pointer()).bind_lvalue_const(),
        )
        .as_pointer();
        {
            object!(read, RandomAccessIterator<i32>, |read| {
                Constructor::construct(
                    read.clone(),
                    ((next_middle.as_pointer()).bind_lvalue_const(),),
                )
            });
            'loop_: while NotEqualComparable::is_not_equal(
                (read.as_pointer()).bind_lvalue_const(),
                ((last).clone()).bind_lvalue_const(),
            ) {
                'for_body: {
                    if Cpp17EqualityComparable::is_equal(
                        (write.as_pointer()).bind_lvalue_const(),
                        (next_read.as_pointer()).bind_lvalue_const(),
                    ) {
                        CopyAssignable::copy_assign(
                            (next_read.as_pointer()).bind_lvalue(),
                            (read.as_pointer()).bind_lvalue_const(),
                        )
                        .as_pointer();
                    }
                    {
                        temporary!(__tmp_40: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        temporary!(__tmp_41: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        {
                            temporary!(
                                __tmp_40,
                                Constructor::construct(
                                    __tmp_40.as_pointer(),
                                    ((write.as_pointer()).bind_lvalue_const(),)
                                )
                            );
                            temporary!(
                                __tmp_41,
                                Constructor::construct(
                                    __tmp_41.as_pointer(),
                                    ((read.as_pointer()).bind_lvalue_const(),)
                                )
                            );
                            iter_swap_28(
                                ParameterObject::bind(__tmp_40.as_pointer()),
                                ParameterObject::bind(__tmp_41.as_pointer()),
                            )
                        }
                    };
                    PrefixIncrement::prefix_increment((write.as_pointer()).bind_lvalue())
                        .as_pointer();
                }
                PrefixIncrement::prefix_increment((read.as_pointer()).bind_lvalue()).as_pointer();
            }
        }
    }
    Constructor::construct(
        __return.clone(),
        ((result.as_pointer()).bind_lvalue_const(),),
    );
    return;
}
pub fn rotate_11(
    first: std___cpp2rust_forward_iterator_int__false_,
    middle: std___cpp2rust_forward_iterator_int__false_,
    last: std___cpp2rust_forward_iterator_int__false_,
) -> std___cpp2rust_forward_iterator_int__false_ {
    let first: Value<std___cpp2rust_forward_iterator_int__false_> = Rc::new(RefCell::new(first));
    let middle: Value<std___cpp2rust_forward_iterator_int__false_> = Rc::new(RefCell::new(middle));
    let last: Value<std___cpp2rust_forward_iterator_int__false_> = Rc::new(RefCell::new(last));
    if {
        operator_eq_4(
            LvalueRef::bind(first.as_pointer()),
            LvalueRef::bind(middle.as_pointer()),
        )
    } {
        return (*last.borrow()).clone();
    }
    if {
        operator_eq_4(
            LvalueRef::bind(middle.as_pointer()),
            LvalueRef::bind(last.as_pointer()),
        )
    } {
        return (*first.borrow()).clone();
    }
    let write: Value<std___cpp2rust_forward_iterator_int__false_> =
        Rc::new(RefCell::new((*first.borrow()).clone()));
    let next_read: Value<std___cpp2rust_forward_iterator_int__false_> =
        Rc::new(RefCell::new((*first.borrow()).clone()));
    {
        let read: Value<std___cpp2rust_forward_iterator_int__false_> =
            Rc::new(RefCell::new((*middle.borrow()).clone()));
        'loop_: while {
            operator_ne_5(
                LvalueRef::bind(read.as_pointer()),
                LvalueRef::bind(last.as_pointer()),
            )
        } {
            'for_body: {
                if {
                    operator_eq_4(
                        LvalueRef::bind(write.as_pointer()),
                        LvalueRef::bind(next_read.as_pointer()),
                    )
                } {
                    CopyAssignable::copy_assign(
                        (next_read.as_pointer()).bind_lvalue(),
                        (read.as_pointer()).bind_lvalue_const(),
                    )
                    .as_pointer();
                }
                ({ iter_swap_29({ (*write.borrow()).clone() }, { (*read.borrow()).clone() }) });
                std___cpp2rust_forward_iterator_int__false_::operator_inc_6(LvalueRef::bind(
                    write.as_pointer(),
                ));
            }
            std___cpp2rust_forward_iterator_int__false_::operator_inc_6(LvalueRef::bind(
                read.as_pointer(),
            ));
        }
    }
    let mut result: std___cpp2rust_forward_iterator_int__false_ = (*write.borrow()).clone();
    'loop_: while {
        operator_ne_5(
            LvalueRef::bind(write.as_pointer()),
            LvalueRef::bind(next_read.as_pointer()),
        )
    } {
        let mut next_middle: std___cpp2rust_forward_iterator_int__false_ =
            (*next_read.borrow()).clone();
        CopyAssignable::copy_assign(
            (next_read.as_pointer()).bind_lvalue(),
            (write.as_pointer()).bind_lvalue_const(),
        )
        .as_pointer();
        {
            let read: Value<std___cpp2rust_forward_iterator_int__false_> =
                Rc::new(RefCell::new((next_middle).clone()));
            'loop_: while {
                operator_ne_5(
                    LvalueRef::bind(read.as_pointer()),
                    LvalueRef::bind(last.as_pointer()),
                )
            } {
                'for_body: {
                    if {
                        operator_eq_4(
                            LvalueRef::bind(write.as_pointer()),
                            LvalueRef::bind(next_read.as_pointer()),
                        )
                    } {
                        CopyAssignable::copy_assign(
                            (next_read.as_pointer()).bind_lvalue(),
                            (read.as_pointer()).bind_lvalue_const(),
                        )
                        .as_pointer();
                    }
                    ({ iter_swap_29({ (*write.borrow()).clone() }, { (*read.borrow()).clone() }) });
                    std___cpp2rust_forward_iterator_int__false_::operator_inc_6(LvalueRef::bind(
                        write.as_pointer(),
                    ));
                }
                std___cpp2rust_forward_iterator_int__false_::operator_inc_6(LvalueRef::bind(
                    read.as_pointer(),
                ));
            }
        }
    }
    return result;
}
pub fn rotate_31(
    first: std___cpp2rust_list_iterator_int__false_,
    middle: std___cpp2rust_list_iterator_int__false_,
    last: std___cpp2rust_list_iterator_int__false_,
) -> std___cpp2rust_list_iterator_int__false_ {
    let first: Value<std___cpp2rust_list_iterator_int__false_> = Rc::new(RefCell::new(first));
    let middle: Value<std___cpp2rust_list_iterator_int__false_> = Rc::new(RefCell::new(middle));
    let last: Value<std___cpp2rust_list_iterator_int__false_> = Rc::new(RefCell::new(last));
    if {
        operator_eq_6(
            LvalueRef::bind(first.as_pointer()),
            LvalueRef::bind(middle.as_pointer()),
        )
    } {
        return (*last.borrow()).clone();
    }
    if {
        operator_eq_6(
            LvalueRef::bind(middle.as_pointer()),
            LvalueRef::bind(last.as_pointer()),
        )
    } {
        return (*first.borrow()).clone();
    }
    let write: Value<std___cpp2rust_list_iterator_int__false_> =
        Rc::new(RefCell::new((*first.borrow()).clone()));
    let next_read: Value<std___cpp2rust_list_iterator_int__false_> =
        Rc::new(RefCell::new((*first.borrow()).clone()));
    {
        let read: Value<std___cpp2rust_list_iterator_int__false_> =
            Rc::new(RefCell::new((*middle.borrow()).clone()));
        'loop_: while {
            operator_ne_7(
                LvalueRef::bind(read.as_pointer()),
                LvalueRef::bind(last.as_pointer()),
            )
        } {
            'for_body: {
                if {
                    operator_eq_6(
                        LvalueRef::bind(write.as_pointer()),
                        LvalueRef::bind(next_read.as_pointer()),
                    )
                } {
                    CopyAssignable::copy_assign(
                        (next_read.as_pointer()).bind_lvalue(),
                        (read.as_pointer()).bind_lvalue_const(),
                    )
                    .as_pointer();
                }
                ({ iter_swap_30({ (*write.borrow()).clone() }, { (*read.borrow()).clone() }) });
                std___cpp2rust_list_iterator_int__false_::operator_inc_6(LvalueRef::bind(
                    write.as_pointer(),
                ));
            }
            std___cpp2rust_list_iterator_int__false_::operator_inc_6(LvalueRef::bind(
                read.as_pointer(),
            ));
        }
    }
    let mut result: std___cpp2rust_list_iterator_int__false_ = (*write.borrow()).clone();
    'loop_: while {
        operator_ne_7(
            LvalueRef::bind(write.as_pointer()),
            LvalueRef::bind(next_read.as_pointer()),
        )
    } {
        let mut next_middle: std___cpp2rust_list_iterator_int__false_ =
            (*next_read.borrow()).clone();
        CopyAssignable::copy_assign(
            (next_read.as_pointer()).bind_lvalue(),
            (write.as_pointer()).bind_lvalue_const(),
        )
        .as_pointer();
        {
            let read: Value<std___cpp2rust_list_iterator_int__false_> =
                Rc::new(RefCell::new((next_middle).clone()));
            'loop_: while {
                operator_ne_7(
                    LvalueRef::bind(read.as_pointer()),
                    LvalueRef::bind(last.as_pointer()),
                )
            } {
                'for_body: {
                    if {
                        operator_eq_6(
                            LvalueRef::bind(write.as_pointer()),
                            LvalueRef::bind(next_read.as_pointer()),
                        )
                    } {
                        CopyAssignable::copy_assign(
                            (next_read.as_pointer()).bind_lvalue(),
                            (read.as_pointer()).bind_lvalue_const(),
                        )
                        .as_pointer();
                    }
                    ({ iter_swap_30({ (*write.borrow()).clone() }, { (*read.borrow()).clone() }) });
                    std___cpp2rust_list_iterator_int__false_::operator_inc_6(LvalueRef::bind(
                        write.as_pointer(),
                    ));
                }
                std___cpp2rust_list_iterator_int__false_::operator_inc_6(LvalueRef::bind(
                    read.as_pointer(),
                ));
            }
        }
    }
    return result;
}
pub fn partition_halves_32(
    __return: Ptr<RandomAccessIterator<i32>>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    pred: LvalueRef<FnPtr<fn(i32) -> bool>>,
    mut n: i64,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let pred = pred.as_pointer();
    if n == 1_i64 {
        Constructor::construct(
            __return.clone(),
            ((if {
                ({ (*pred.upgrade().deref()).clone() }).call(
                    (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                        .as_pointer()
                        .read(),
                )
            } {
                (last).clone()
            } else {
                (first).clone()
            })
            .bind_lvalue_const(),),
        );
        return;
    }
    object!(middle, RandomAccessIterator<i32>, |middle| {
        Constructor::construct(middle.clone(), (((first).clone()).bind_lvalue_const(),))
    });
    {
        advance_21(LvalueRef::bind(middle.as_pointer()), n / 2_i64)
    };
    object!(begin, RandomAccessIterator<i32>, |begin| {
        temporary!(__tmp_42: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_43: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_42,
                Constructor::construct(
                    __tmp_42.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_43,
                Constructor::construct(
                    __tmp_43.as_pointer(),
                    ((middle.as_pointer()).bind_lvalue_const(),)
                )
            );
            partition_halves_32(
                begin.clone(),
                ParameterObject::bind(__tmp_42.as_pointer()),
                ParameterObject::bind(__tmp_43.as_pointer()),
                LvalueRef::bind((pred).clone()),
                n / 2_i64,
            )
        }
    });
    object!(end, RandomAccessIterator<i32>, |end| {
        temporary!(__tmp_44: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_45: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_44,
                Constructor::construct(
                    __tmp_44.as_pointer(),
                    ((middle.as_pointer()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_45,
                Constructor::construct(
                    __tmp_45.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            partition_halves_32(
                end.clone(),
                ParameterObject::bind(__tmp_44.as_pointer()),
                ParameterObject::bind(__tmp_45.as_pointer()),
                LvalueRef::bind((pred).clone()),
                n - (n / 2_i64),
            )
        }
    });
    {
        temporary!(__tmp_46: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_47: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_48: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_46,
                Constructor::construct(
                    __tmp_46.as_pointer(),
                    ((begin.as_pointer()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_47,
                Constructor::construct(
                    __tmp_47.as_pointer(),
                    ((middle.as_pointer()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_48,
                Constructor::construct(
                    __tmp_48.as_pointer(),
                    ((end.as_pointer()).bind_lvalue_const(),)
                )
            );
            rotate_9(
                __return.clone(),
                ParameterObject::bind(__tmp_46.as_pointer()),
                ParameterObject::bind(__tmp_47.as_pointer()),
                ParameterObject::bind(__tmp_48.as_pointer()),
            )
        }
    };
    return;
}
pub fn partition_halves_33(
    first: std___cpp2rust_list_iterator_int__false_,
    mut last: std___cpp2rust_list_iterator_int__false_,
    pred: LvalueRef<FnPtr<fn(i32) -> bool>>,
    mut n: i64,
) -> std___cpp2rust_list_iterator_int__false_ {
    let pred = pred.as_pointer();
    let first: Value<std___cpp2rust_list_iterator_int__false_> = Rc::new(RefCell::new(first));
    if n == 1_i64 {
        return if {
            ({ (*pred.upgrade().deref()).clone() }).call(
                ({
                    std___cpp2rust_list_iterator_int__false_::operator_deref(LvalueRef::bind(
                        first.as_pointer(),
                    ))
                })
                .as_pointer()
                .read(),
            )
        } {
            (last).clone()
        } else {
            (*first.borrow()).clone()
        };
    }
    let middle: Value<std___cpp2rust_list_iterator_int__false_> =
        Rc::new(RefCell::new((*first.borrow()).clone()));
    {
        advance_22(LvalueRef::bind(middle.as_pointer()), n / 2_i64)
    };
    let mut begin: std___cpp2rust_list_iterator_int__false_ = {
        partition_halves_33(
            { (*first.borrow()).clone() },
            { (*middle.borrow()).clone() },
            LvalueRef::bind((pred).clone()),
            n / 2_i64,
        )
    };
    let mut end: std___cpp2rust_list_iterator_int__false_ = {
        partition_halves_33(
            { (*middle.borrow()).clone() },
            (last).clone(),
            LvalueRef::bind((pred).clone()),
            n - (n / 2_i64),
        )
    };
    return { rotate_31(begin, { (*middle.borrow()).clone() }, end) };
}
pub fn stable_partition_10(
    __return: Ptr<RandomAccessIterator<i32>>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    pred: FnPtr<fn(i32) -> bool>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let pred: Value<FnPtr<fn(i32) -> bool>> = Rc::new(RefCell::new(pred));
    if Cpp17EqualityComparable::is_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        Constructor::construct(__return.clone(), (((first).clone()).bind_rvalue(),));
        return;
    }
    {
        temporary!(__tmp_49: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_50: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_51: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_52: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_49,
                Constructor::construct(
                    __tmp_49.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_50,
                Constructor::construct(
                    __tmp_50.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            partition_halves_32(
                __return.clone(),
                ParameterObject::bind(__tmp_49.as_pointer()),
                ParameterObject::bind(__tmp_50.as_pointer()),
                LvalueRef::bind(pred.as_pointer()),
                ({
                    temporary!(
                        __tmp_51,
                        Constructor::construct(
                            __tmp_51.as_pointer(),
                            (((first).clone()).bind_lvalue_const(),)
                        )
                    );
                    temporary!(
                        __tmp_52,
                        Constructor::construct(
                            __tmp_52.as_pointer(),
                            (((last).clone()).bind_lvalue_const(),)
                        )
                    );
                    distance_26(
                        ParameterObject::bind(__tmp_51.as_pointer()),
                        ParameterObject::bind(__tmp_52.as_pointer()),
                    )
                }) as i64,
            )
        }
    };
    return;
}
pub fn stable_partition_14(
    first: std___cpp2rust_list_iterator_int__false_,
    last: std___cpp2rust_list_iterator_int__false_,
    pred: FnPtr<fn(i32) -> bool>,
) -> std___cpp2rust_list_iterator_int__false_ {
    let first: Value<std___cpp2rust_list_iterator_int__false_> = Rc::new(RefCell::new(first));
    let last: Value<std___cpp2rust_list_iterator_int__false_> = Rc::new(RefCell::new(last));
    let pred: Value<FnPtr<fn(i32) -> bool>> = Rc::new(RefCell::new(pred));
    if {
        operator_eq_6(
            LvalueRef::bind(first.as_pointer()),
            LvalueRef::bind(last.as_pointer()),
        )
    } {
        return (*first.borrow()).clone();
    }
    return {
        partition_halves_33(
            { (*first.borrow()).clone() },
            { (*last.borrow()).clone() },
            LvalueRef::bind(pred.as_pointer()),
            ({ distance_27({ (*first.borrow()).clone() }, { (*last.borrow()).clone() }) }) as i64,
        )
    };
}
pub fn is_sorted_until_34(
    __return: Ptr<RandomAccessIterator<i32>>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    if Cpp17EqualityComparable::is_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        Constructor::construct(__return.clone(), (((last).clone()).bind_rvalue(),));
        return;
    }
    object!(next, RandomAccessIterator<i32>, |next| {
        Constructor::construct(next.clone(), (((first).clone()).bind_lvalue_const(),))
    });
    PrefixIncrement::prefix_increment((next.as_pointer()).bind_lvalue()).as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        (next.as_pointer()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if ((Indirection::indirection((next.as_pointer()).bind_lvalue_const()))
                .as_pointer()
                .read())
                < ((Indirection::indirection(((first).clone()).bind_lvalue_const()))
                    .as_pointer()
                    .read())
            {
                Constructor::construct(__return.clone(), ((next.as_pointer()).bind_rvalue(),));
                return;
            }
            CopyAssignable::copy_assign(
                ((first).clone()).bind_lvalue(),
                (next.as_pointer()).bind_lvalue_const(),
            )
            .as_pointer();
        }
        PrefixIncrement::prefix_increment((next.as_pointer()).bind_lvalue()).as_pointer();
    }
    Constructor::construct(__return.clone(), (((last).clone()).bind_rvalue(),));
    return;
}
pub fn is_sorted_16(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) -> bool {
    let first = first.as_pointer();
    let last = last.as_pointer();
    return {
        temporary!(__tmp_54: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_55: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_53: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Cpp17EqualityComparable::is_equal(
            (temporary!(__tmp_53, {
                temporary!(
                    __tmp_54,
                    Constructor::construct(
                        __tmp_54.as_pointer(),
                        (((first).clone()).bind_lvalue_const(),)
                    )
                );
                temporary!(
                    __tmp_55,
                    Constructor::construct(
                        __tmp_55.as_pointer(),
                        (((last).clone()).bind_lvalue_const(),)
                    )
                );
                is_sorted_until_34(
                    __tmp_53.as_pointer(),
                    ParameterObject::bind(__tmp_54.as_pointer()),
                    ParameterObject::bind(__tmp_55.as_pointer()),
                )
            }))
            .bind_lvalue_const(),
            ((last).clone()).bind_lvalue_const(),
        )
    };
}
pub fn merge_ranges_35(
    first: ParameterObject<RandomAccessIterator<i32>>,
    middle: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut n1: i64,
    mut n2: i64,
    comp: LvalueRef<cpp2rust_library_LessElements>,
) {
    let first = first.as_pointer();
    let middle = middle.as_pointer();
    let last = last.as_pointer();
    let comp = comp.as_pointer();
    if (n1 == 0_i64) || (n2 == 0_i64) {
        return;
    }
    if (n1 + n2) == 2_i64 {
        if {
            cpp2rust_library_LessElements::operator_call_1_int_int(
                LvalueRef::bind((comp).clone()),
                LvalueRef::bind(
                    (Indirection::indirection(((middle).clone()).bind_lvalue_const())).as_pointer(),
                ),
                LvalueRef::bind(
                    (Indirection::indirection(((first).clone()).bind_lvalue_const())).as_pointer(),
                ),
            )
        } {
            {
                temporary!(__tmp_56: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_57: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_56,
                        Constructor::construct(
                            __tmp_56.as_pointer(),
                            (((first).clone()).bind_lvalue_const(),)
                        )
                    );
                    temporary!(
                        __tmp_57,
                        Constructor::construct(
                            __tmp_57.as_pointer(),
                            (((middle).clone()).bind_lvalue_const(),)
                        )
                    );
                    iter_swap_28(
                        ParameterObject::bind(__tmp_56.as_pointer()),
                        ParameterObject::bind(__tmp_57.as_pointer()),
                    )
                }
            };
        };
        return;
    }
    object!(cut1, RandomAccessIterator<i32>, |cut1| {
        Constructor::construct(cut1.clone(), (((first).clone()).bind_lvalue_const(),))
    });
    object!(cut2, RandomAccessIterator<i32>, |cut2| {
        Constructor::construct(cut2.clone(), (((middle).clone()).bind_lvalue_const(),))
    });
    let mut half1: i64 = 0_i64;
    let mut half2: i64 = 0_i64;
    if n1 > n2 {
        half1 = n1 / 2_i64;
        {
            advance_21(LvalueRef::bind(cut1.as_pointer()), half1)
        };
        {
            let mut n: i64 = n2;
            'loop_: while n > 0_i64 {
                object!(it, RandomAccessIterator<i32>, |it| Constructor::construct(
                    it.clone(),
                    ((cut2.as_pointer()).bind_lvalue_const(),)
                ));
                {
                    advance_21(LvalueRef::bind(it.as_pointer()), n / 2_i64)
                };
                if {
                    cpp2rust_library_LessElements::operator_call_1_int_int(
                        LvalueRef::bind((comp).clone()),
                        LvalueRef::bind(
                            (Indirection::indirection((it.as_pointer()).bind_lvalue_const()))
                                .as_pointer(),
                        ),
                        LvalueRef::bind(
                            (Indirection::indirection((cut1.as_pointer()).bind_lvalue_const()))
                                .as_pointer(),
                        ),
                    )
                } {
                    half2 += (n / 2_i64) + 1_i64;
                    CopyAssignable::copy_assign(
                        (cut2.as_pointer()).bind_lvalue(),
                        (PrefixIncrement::prefix_increment((it.as_pointer()).bind_lvalue())
                            .as_pointer())
                        .bind_lvalue_const(),
                    )
                    .as_pointer();
                    n -= (n / 2_i64) + 1_i64;
                } else {
                    n /= 2_i64;
                };
            }
        }
    } else {
        half2 = n2 / 2_i64;
        {
            advance_21(LvalueRef::bind(cut2.as_pointer()), half2)
        };
        {
            let mut n: i64 = n1;
            'loop_: while n > 0_i64 {
                object!(it, RandomAccessIterator<i32>, |it| Constructor::construct(
                    it.clone(),
                    ((cut1.as_pointer()).bind_lvalue_const(),)
                ));
                {
                    advance_21(LvalueRef::bind(it.as_pointer()), n / 2_i64)
                };
                if !({
                    cpp2rust_library_LessElements::operator_call_1_int_int(
                        LvalueRef::bind((comp).clone()),
                        LvalueRef::bind(
                            (Indirection::indirection((cut2.as_pointer()).bind_lvalue_const()))
                                .as_pointer(),
                        ),
                        LvalueRef::bind(
                            (Indirection::indirection((it.as_pointer()).bind_lvalue_const()))
                                .as_pointer(),
                        ),
                    )
                }) {
                    half1 += (n / 2_i64) + 1_i64;
                    CopyAssignable::copy_assign(
                        (cut1.as_pointer()).bind_lvalue(),
                        (PrefixIncrement::prefix_increment((it.as_pointer()).bind_lvalue())
                            .as_pointer())
                        .bind_lvalue_const(),
                    )
                    .as_pointer();
                    n -= (n / 2_i64) + 1_i64;
                } else {
                    n /= 2_i64;
                };
            }
        }
    }
    object!(next, RandomAccessIterator<i32>, |next| {
        temporary!(__tmp_58: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_59: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_60: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_58,
                Constructor::construct(
                    __tmp_58.as_pointer(),
                    ((cut1.as_pointer()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_59,
                Constructor::construct(
                    __tmp_59.as_pointer(),
                    (((middle).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_60,
                Constructor::construct(
                    __tmp_60.as_pointer(),
                    ((cut2.as_pointer()).bind_lvalue_const(),)
                )
            );
            rotate_9(
                next.clone(),
                ParameterObject::bind(__tmp_58.as_pointer()),
                ParameterObject::bind(__tmp_59.as_pointer()),
                ParameterObject::bind(__tmp_60.as_pointer()),
            )
        }
    });
    {
        temporary!(__tmp_61: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_62: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_63: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_61,
                Constructor::construct(
                    __tmp_61.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_62,
                Constructor::construct(
                    __tmp_62.as_pointer(),
                    ((cut1.as_pointer()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_63,
                Constructor::construct(
                    __tmp_63.as_pointer(),
                    ((next.as_pointer()).bind_lvalue_const(),)
                )
            );
            merge_ranges_35(
                ParameterObject::bind(__tmp_61.as_pointer()),
                ParameterObject::bind(__tmp_62.as_pointer()),
                ParameterObject::bind(__tmp_63.as_pointer()),
                half1,
                half2,
                LvalueRef::bind((comp).clone()),
            )
        }
    };
    {
        temporary!(__tmp_64: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_65: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_66: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_64,
                Constructor::construct(
                    __tmp_64.as_pointer(),
                    ((next.as_pointer()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_65,
                Constructor::construct(
                    __tmp_65.as_pointer(),
                    ((cut2.as_pointer()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_66,
                Constructor::construct(
                    __tmp_66.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            merge_ranges_35(
                ParameterObject::bind(__tmp_64.as_pointer()),
                ParameterObject::bind(__tmp_65.as_pointer()),
                ParameterObject::bind(__tmp_66.as_pointer()),
                n1 - half1,
                n2 - half2,
                LvalueRef::bind((comp).clone()),
            )
        }
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct cpp2rust_library_LessElements {}
impl cpp2rust_library_LessElements {
    pub fn operator_call_1_int_int(
        this: LvalueRef<Self>,
        a: LvalueRef<i32>,
        b: LvalueRef<i32>,
    ) -> bool {
        let this = this.as_pointer();
        let a = a.as_pointer();
        let b = b.as_pointer();
        return { a.read() } < { b.read() };
    }
}
pub fn inplace_merge_15(
    first: ParameterObject<RandomAccessIterator<i32>>,
    middle: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first = first.as_pointer();
    let middle = middle.as_pointer();
    let last = last.as_pointer();
    let comp: Value<cpp2rust_library_LessElements> =
        Rc::new(RefCell::new(<cpp2rust_library_LessElements>::default()));
    {
        temporary!(__tmp_67: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_68: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_69: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_70: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_71: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_72: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_73: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_67,
                Constructor::construct(
                    __tmp_67.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_68,
                Constructor::construct(
                    __tmp_68.as_pointer(),
                    (((middle).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_69,
                Constructor::construct(
                    __tmp_69.as_pointer(),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            merge_ranges_35(
                ParameterObject::bind(__tmp_67.as_pointer()),
                ParameterObject::bind(__tmp_68.as_pointer()),
                ParameterObject::bind(__tmp_69.as_pointer()),
                ({
                    temporary!(
                        __tmp_70,
                        Constructor::construct(
                            __tmp_70.as_pointer(),
                            (((first).clone()).bind_lvalue_const(),)
                        )
                    );
                    temporary!(
                        __tmp_71,
                        Constructor::construct(
                            __tmp_71.as_pointer(),
                            (((middle).clone()).bind_lvalue_const(),)
                        )
                    );
                    distance_26(
                        ParameterObject::bind(__tmp_70.as_pointer()),
                        ParameterObject::bind(__tmp_71.as_pointer()),
                    )
                }) as i64,
                ({
                    temporary!(
                        __tmp_72,
                        Constructor::construct(
                            __tmp_72.as_pointer(),
                            (((middle).clone()).bind_lvalue_const(),)
                        )
                    );
                    temporary!(
                        __tmp_73,
                        Constructor::construct(
                            __tmp_73.as_pointer(),
                            (((last).clone()).bind_lvalue_const(),)
                        )
                    );
                    distance_26(
                        ParameterObject::bind(__tmp_72.as_pointer()),
                        ParameterObject::bind(__tmp_73.as_pointer()),
                    )
                }) as i64,
                LvalueRef::bind(comp.as_pointer()),
            )
        }
    };
}
pub fn iota_8(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut value: i32,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                .as_pointer()
                .write(value);
            value.prefix_inc();
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
}
pub fn allocator_allocate_36(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<i32> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_max_size_37(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub fn allocator_construct_38(_a0: LvalueRef<CxxAllocator<i32>>, mut object: Ptr<i32>) {
    let _a0 = _a0.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<i32>();
        (__p.clone()).write(0_i32);
        __p
    };
}
pub fn allocator_destroy_39(_a0: LvalueRef<CxxAllocator<i32>>, mut object: Ptr<i32>) {
    let _a0 = _a0.as_pointer();
}
impl Swappable for std___cpp2rust_forward_iterator_int__false_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std___cpp2rust_forward_iterator_int__false_ {
    type IndirectionResult = LvalueRef<i32>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_forward_iterator_int__false_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_forward_iterator_int__false_ {
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) });
    }
}
impl Swappable for std___cpp2rust_list_iterator_int__false_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std___cpp2rust_list_iterator_int__false_ {
    type IndirectionResult = LvalueRef<i32>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_list_iterator_int__false_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_list_iterator_int__false_ {
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) });
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std___cpp2rust_forward_iterator_int__false_ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std___cpp2rust_list_iterator_int__false_ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_forward_iterator_int__false_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_list_iterator_int__false_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl CopyAssignable for std_forward_list_int__std_allocator_int__ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_forward_list_int__std_allocator_int__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_forward_list_int__std_allocator_int__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_forward_list_int__std_allocator_int__::move_assign is never defined")
    }
}
impl CopyAssignable for std_list_int__std_allocator_int__ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_list_int__std_allocator_int__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_list_int__std_allocator_int__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_list_int__std_allocator_int__::move_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {}
