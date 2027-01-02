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
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_long_long__false__ {
    base_: std___cpp2rust_list_iterator_long_long__false_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_long_long__false__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_list_iterator_long_long__false__ {
    type DifferenceType = i64;
    type ValueType = i64;
    type Pointer = *mut i64;
    type Reference = LvalueRef<i64>;
    type IteratorCategory = BidirectionalIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_reverse_iterator_std___cpp2rust_list_iterator_long_long__true__ {
    base_: std___cpp2rust_list_iterator_long_long__true_,
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_long_long__true__ {}
impl IteratorTraits for std_reverse_iterator_std___cpp2rust_list_iterator_long_long__true__ {
    type DifferenceType = i64;
    type ValueType = i64;
    type Pointer = *const i64;
    type Reference = LvalueRef<Const<i64>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub static mut in_place_index_0: std::cell::LazyCell<std_in_place_index_t_0_> =
    std::cell::LazyCell::new(|| unsafe { <std_in_place_index_t_0_>::default() });
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_allocator_arg_t {
    __empty: EmptyObject,
}
pub unsafe fn __cpp2rust_new_node_1(
    allocator: LvalueRef<Const<CxxAllocator<i64>>>,
    args: RvalueRef<i64>,
) -> *mut std___cpp2rust_list_node_long_long_ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i64>;
    let args = args.as_ptr() as *mut i64;
    {
        return {
            let __p: *mut std___cpp2rust_list_node_long_long_ =
                Box::leak(Box::new(<std___cpp2rust_list_node_long_long_>::zero_init()));
            std___cpp2rust_list_node_long_long_::constructor_1_1(__p, RvalueRef::bind(args));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_2(
    allocator: LvalueRef<Const<CxxAllocator<i64>>>,
    args: LvalueRef<Const<i64>>,
) -> *mut std___cpp2rust_list_node_long_long_ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i64>;
    let args = args.as_ptr() as *const i64;
    {
        return {
            let __p: *mut std___cpp2rust_list_node_long_long_ =
                Box::leak(Box::new(<std___cpp2rust_list_node_long_long_>::zero_init()));
            std___cpp2rust_list_node_long_long_::constructor_1_2(__p, LvalueRef::bind(args));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_3(
    allocator: LvalueRef<Const<CxxAllocator<i64>>>,
    mut object: *mut std___cpp2rust_list_node_long_long_,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i64>;
    {
        {
            let __p = object;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
    }
}
pub unsafe fn __cpp2rust_copied_4(
    __return: *mut CxxAllocator<i64>,
    allocator: LvalueRef<Const<CxxAllocator<i64>>>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i64>;
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_same_allocator_5(
    a: LvalueRef<Const<CxxAllocator<i64>>>,
    b: LvalueRef<Const<CxxAllocator<i64>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<i64>;
    let b = b.as_ptr() as *const CxxAllocator<i64>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_takes_memory_6(
    a: LvalueRef<Const<CxxAllocator<i64>>>,
    b: LvalueRef<Const<CxxAllocator<i64>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<i64>;
    let b = b.as_ptr() as *const CxxAllocator<i64>;
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_move_allocator_7(
    allocator: LvalueRef<CxxAllocator<i64>>,
    other: LvalueRef<CxxAllocator<i64>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<i64>;
    let other = other.as_ptr() as *mut CxxAllocator<i64>;
    {}
}
pub unsafe fn __cpp2rust_replaces_allocator_8(
    a: LvalueRef<Const<CxxAllocator<i64>>>,
    b: LvalueRef<Const<CxxAllocator<i64>>>,
) -> bool {
    let a = a.as_ptr() as *const CxxAllocator<i64>;
    let b = b.as_ptr() as *const CxxAllocator<i64>;
    {
        return false;
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_copy_allocator_9(
    allocator: LvalueRef<CxxAllocator<i64>>,
    other: LvalueRef<Const<CxxAllocator<i64>>>,
) {
    let allocator = allocator.as_ptr() as *mut CxxAllocator<i64>;
    let other = other.as_ptr() as *const CxxAllocator<i64>;
    {}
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
impl std___cpp2rust_list_node_long_long_ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: RvalueRef<i64>) {
        let args = args.as_ptr() as *mut i64;
        (&raw mut (*this).__base).write(<std___cpp2rust_list_link>::default());
        (&raw mut (*this).value).write(*args);
    }
}
impl std___cpp2rust_list_node_long_long_ {
    pub unsafe fn constructor_1_2(this: *mut Self, args: LvalueRef<Const<i64>>) {
        let args = args.as_ptr() as *const i64;
        (&raw mut (*this).__base).write(<std___cpp2rust_list_link>::default());
        (&raw mut (*this).value).write(*args);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_list_node_long_long_ {
    pub __base: std___cpp2rust_list_link,
    pub value: i64,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_list_iterator_long_long__false_ {
    pub __link_: *mut std___cpp2rust_list_link,
}
impl std___cpp2rust_list_iterator_long_long__false_ {
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_list_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i64> {
        let this = this.as_ptr() as *const std___cpp2rust_list_iterator_long_long__false_;
        return LvalueRef::bind(
            &mut (*(derived_ptr!((*this).__link_, std___cpp2rust_list_node_long_long_, __base)
                as *mut std___cpp2rust_list_node_long_long_))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_list_iterator_long_long__false_> {
        let this = this.as_ptr() as *mut std___cpp2rust_list_iterator_long_long__false_;
        (*this).__link_ = (*(*this).__link_).next;
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std___cpp2rust_list_iterator_long_long__false_ {
    type DifferenceType = isize;
    type ValueType = i64;
    type Pointer = *mut i64;
    type Reference = LvalueRef<i64>;
    type IteratorCategory = BidirectionalIteratorTag;
}
impl std___cpp2rust_list_iterator_long_long__true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<Const<std___cpp2rust_list_iterator_long_long__false_>>,
    ) {
        let other = other.as_ptr() as *const std___cpp2rust_list_iterator_long_long__false_;
        (&raw mut (*this).__link_).write((*other).__link_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_list_iterator_long_long__true_ {
    pub __link_: *mut std___cpp2rust_list_link,
}
impl std___cpp2rust_list_iterator_long_long__true_ {
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_list_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i64>> {
        let this = this.as_ptr() as *const std___cpp2rust_list_iterator_long_long__true_;
        return LvalueRef::bind(
            &(*(derived_ptr!((*this).__link_, std___cpp2rust_list_node_long_long_, __base)
                as *mut std___cpp2rust_list_node_long_long_))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_list_iterator_long_long__true_> {
        let this = this.as_ptr() as *mut std___cpp2rust_list_iterator_long_long__true_;
        (*this).__link_ = (*(*this).__link_).next;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_list_iterator_long_long__true_ {
        let this = this.as_ptr() as *mut std___cpp2rust_list_iterator_long_long__true_;
        let mut old: std___cpp2rust_list_iterator_long_long__true_ = *this;
        (*this).__link_ = (*(*this).__link_).next;
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_list_iterator_long_long__true_ {
    type DifferenceType = isize;
    type ValueType = i64;
    type Pointer = *const i64;
    type Reference = LvalueRef<Const<i64>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub unsafe fn operator_eq_10(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_long_long__false_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_long_long__false_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_list_iterator_long_long__false_;
    let b = b.as_ptr() as *const std___cpp2rust_list_iterator_long_long__false_;
    return ((*a).__link_) == ((*b).__link_);
}
pub unsafe fn operator_eq_11(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_long_long__true_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_long_long__true_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_list_iterator_long_long__true_;
    let b = b.as_ptr() as *const std___cpp2rust_list_iterator_long_long__true_;
    return ((*a).__link_) == ((*b).__link_);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
pub struct std_list_long_long__std_allocator_long_long__ {
    end_: *mut std___cpp2rust_list_link,
    size_: usize,
    allocator_: CxxAllocator<i64>,
}
impl std_list_long_long__std_allocator_long_long__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).end_).write(Box::leak(Box::<std___cpp2rust_list_link>::new(
            <std___cpp2rust_list_link>::default(),
        )) as *mut std___cpp2rust_list_link);
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).allocator_).write(CxxAllocator::zero_init());
        std_list_long_long__std_allocator_long_long__::__reset(LvalueRef::bind(this));
    }
    pub unsafe fn constructor_7(
        this: *mut Self,
        other: LvalueRef<Const<std_list_long_long__std_allocator_long_long__>>,
    ) {
        let other = other.as_ptr() as *const std_list_long_long__std_allocator_long_long__;
        (&raw mut (*this).end_).write(Box::leak(Box::<std___cpp2rust_list_link>::new(
            <std___cpp2rust_list_link>::default(),
        )) as *mut std___cpp2rust_list_link);
        (&raw mut (*this).size_).write(0_usize);
        __cpp2rust_copied_4(
            &raw mut (*this).allocator_,
            LvalueRef::bind(&(*other).allocator_),
        );
        std_list_long_long__std_allocator_long_long__::__reset(LvalueRef::bind(this));
        {
            temporary!(__tmp_0: std___cpp2rust_list_iterator_long_long__false_ = ZeroInitialization::zero_init());
            {
                let __object = this;
                let _position: std___cpp2rust_list_iterator_long_long__true_ = {
                    let mut __v: std___cpp2rust_list_iterator_long_long__true_ =
                        ZeroInitialization::zero_init();
                    std___cpp2rust_list_iterator_long_long__true_::constructor_3_1(
                        &raw mut __v,
                        LvalueRef::bind(temporary!(
                            __tmp_0 = std_list_long_long__std_allocator_long_long__::end_22(
                                LvalueRef::bind(this),
                            )
                        )),
                    );
                    __v
                };
                let _first: std___cpp2rust_list_iterator_long_long__true_ =
                    std_list_long_long__std_allocator_long_long__::begin_20(LvalueRef::bind(
                        &raw const (*other),
                    ));
                let _last: std___cpp2rust_list_iterator_long_long__true_ =
                    std_list_long_long__std_allocator_long_long__::end_23(LvalueRef::bind(
                        &raw const (*other),
                    ));
                std_list_long_long__std_allocator_long_long__::insert_52_class_std___cpp2rust_list_iterator_long_long__true__0 ( LvalueRef::bind(__object) , _position , _first , _last , )
            }
        };
    }
    pub unsafe fn constructor_9(
        this: *mut Self,
        other: RvalueRef<std_list_long_long__std_allocator_long_long__>,
    ) {
        let other = other.as_ptr() as *mut std_list_long_long__std_allocator_long_long__;
        (&raw mut (*this).end_).write((*other).end_);
        (&raw mut (*this).size_).write((*other).size_);
        (&raw mut (*this).allocator_).write(Default::default());
        (*other).end_ = Box::leak(Box::<std___cpp2rust_list_link>::new(
            <std___cpp2rust_list_link>::default(),
        )) as *mut std___cpp2rust_list_link;
        std_list_long_long__std_allocator_long_long__::__reset(LvalueRef::bind(&raw mut (*other)));
    }
    pub unsafe fn begin_19(
        this: LvalueRef<Self>,
    ) -> std___cpp2rust_list_iterator_long_long__false_ {
        let this = this.as_ptr() as *mut std_list_long_long__std_allocator_long_long__;
        return {
            let mut __v: std___cpp2rust_list_iterator_long_long__false_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_long_long__false_::constructor_2(
                &raw mut __v,
                (*(*this).end_).next,
            );
            __v
        };
    }
    pub unsafe fn begin_20(
        this: LvalueRef<Const<Self>>,
    ) -> std___cpp2rust_list_iterator_long_long__true_ {
        let this = this.as_ptr() as *const std_list_long_long__std_allocator_long_long__;
        return {
            let mut __v: std___cpp2rust_list_iterator_long_long__true_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_long_long__true_::constructor_2(
                &raw mut __v,
                (*(*this).end_).next,
            );
            __v
        };
    }
    pub unsafe fn end_22(this: LvalueRef<Self>) -> std___cpp2rust_list_iterator_long_long__false_ {
        let this = this.as_ptr() as *mut std_list_long_long__std_allocator_long_long__;
        return {
            let mut __v: std___cpp2rust_list_iterator_long_long__false_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_long_long__false_::constructor_2(
                &raw mut __v,
                (*this).end_,
            );
            __v
        };
    }
    pub unsafe fn end_23(
        this: LvalueRef<Const<Self>>,
    ) -> std___cpp2rust_list_iterator_long_long__true_ {
        let this = this.as_ptr() as *const std_list_long_long__std_allocator_long_long__;
        return {
            let mut __v: std___cpp2rust_list_iterator_long_long__true_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_long_long__true_::constructor_2(
                &raw mut __v,
                (*this).end_,
            );
            __v
        };
    }
    pub unsafe fn push_back_45(this: LvalueRef<Self>, value: RvalueRef<i64>) {
        let this = this.as_ptr() as *mut std_list_long_long__std_allocator_long_long__;
        let value = value.as_ptr() as *mut i64;
        {
            let __object = this;
            let _next: *mut std___cpp2rust_list_link = (*this).end_;
            let _link: *mut std___cpp2rust_list_link = base_ptr!(
                std_list_long_long__std_allocator_long_long__::__new_75_long_long(
                    LvalueRef::bind(this),
                    RvalueRef::bind(value),
                ),
                __base
            )
                as *mut std___cpp2rust_list_link;
            std_list_long_long__std_allocator_long_long__::__link(
                LvalueRef::bind(__object),
                _next,
                _link,
            )
        };
    }
    pub unsafe fn erase_54(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_long_long__true_,
    ) -> std___cpp2rust_list_iterator_long_long__false_ {
        let this = this.as_ptr() as *mut std_list_long_long__std_allocator_long_long__;
        let mut next: *mut std___cpp2rust_list_link = (*position.__link_).next;
        {
            let __object = this;
            let _node: *mut std___cpp2rust_list_node_long_long_ =
                std_list_long_long__std_allocator_long_long__::__unlink(
                    LvalueRef::bind(this),
                    position.__link_,
                );
            std_list_long_long__std_allocator_long_long__::__delete(
                LvalueRef::bind(__object),
                _node,
            )
        };
        return {
            let mut __v: std___cpp2rust_list_iterator_long_long__false_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_long_long__false_::constructor_2(&raw mut __v, next);
            __v
        };
    }
    pub unsafe fn erase_55(
        this: LvalueRef<Self>,
        mut first: std___cpp2rust_list_iterator_long_long__true_,
        mut last: std___cpp2rust_list_iterator_long_long__true_,
    ) -> std___cpp2rust_list_iterator_long_long__false_ {
        let this = this.as_ptr() as *mut std_list_long_long__std_allocator_long_long__;
        'loop_: while !({
            let _a: *const std___cpp2rust_list_iterator_long_long__true_ = &first;
            operator_eq_11(LvalueRef::bind(_a), LvalueRef::bind(&last))
        }) {
            {
                temporary!(__tmp_2: std___cpp2rust_list_iterator_long_long__false_ = ZeroInitialization::zero_init());
                temporary!(__tmp_1: std___cpp2rust_list_iterator_long_long__true_ = ZeroInitialization::zero_init());
                MoveAssignable::move_assign(
                    (&mut first).bind_lvalue(),
                    (temporary!(
                        __tmp_1,
                        std___cpp2rust_list_iterator_long_long__true_::constructor_3_1(
                            &raw mut __tmp_1,
                            LvalueRef::bind(temporary!(
                                __tmp_2 = std_list_long_long__std_allocator_long_long__::erase_54(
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
            let mut __v: std___cpp2rust_list_iterator_long_long__false_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_long_long__false_::constructor_2(
                &raw mut __v,
                last.__link_,
            );
            __v
        };
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_list_long_long__std_allocator_long_long__;
        let mut link: *mut std___cpp2rust_list_link = (*(*this).end_).next;
        'loop_: while (link) != ((*this).end_) {
            let mut next: *mut std___cpp2rust_list_link = (*link).next;
            std_list_long_long__std_allocator_long_long__::__delete(
                LvalueRef::bind(this),
                derived_ptr!(link, std___cpp2rust_list_node_long_long_, __base)
                    as *mut std___cpp2rust_list_node_long_long_,
            );
            link = next;
        }
        std_list_long_long__std_allocator_long_long__::__reset(LvalueRef::bind(this));
    }
    unsafe fn __delete(this: LvalueRef<Self>, mut node: *mut std___cpp2rust_list_node_long_long_) {
        let this = this.as_ptr() as *mut std_list_long_long__std_allocator_long_long__;
        __cpp2rust_delete_3(LvalueRef::bind(&(*this).allocator_), node);
    }
    unsafe fn __take(
        this: LvalueRef<Self>,
        other: LvalueRef<std_list_long_long__std_allocator_long_long__>,
    ) {
        let this = this.as_ptr() as *mut std_list_long_long__std_allocator_long_long__;
        let other = other.as_ptr() as *mut std_list_long_long__std_allocator_long_long__;
        if {
            let _a: *const CxxAllocator<i64> = &(*this).allocator_;
            let _b: *const CxxAllocator<i64> = &(*other).allocator_;
            __cpp2rust_same_allocator_5(LvalueRef::bind(_a), LvalueRef::bind(_b))
        } {
            swap(
                (&mut (*this).end_).bind_lvalue(),
                (&mut (*other).end_).bind_lvalue(),
            );
            swap(
                ((&mut (*this).size_ as *mut usize).cast::<u64>()).bind_lvalue(),
                ((&mut (*other).size_ as *mut usize).cast::<u64>()).bind_lvalue(),
            );
            return;
        }
        {
            let mut position: std___cpp2rust_list_iterator_long_long__false_ =
                std_list_long_long__std_allocator_long_long__::begin_19(LvalueRef::bind(
                    &raw mut (*other),
                ));
            'loop_: while {
                temporary!(__tmp_3: std___cpp2rust_list_iterator_long_long__false_ = ZeroInitialization::zero_init());
                !({
                    let _a: *const std___cpp2rust_list_iterator_long_long__false_ = &position;
                    temporary!(
                        __tmp_3 = std_list_long_long__std_allocator_long_long__::end_22(
                            LvalueRef::bind(&raw mut (*other)),
                        )
                    );
                    operator_eq_10(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_3))
                })
            } {
                'for_body: {
                    std_list_long_long__std_allocator_long_long__::push_back_45(
                        LvalueRef::bind(this),
                        RvalueRef::bind(
                            &mut (*((std___cpp2rust_list_iterator_long_long__false_::operator_deref(
                                LvalueRef::bind(&raw const position),
                            ))
                            .as_ptr() as *mut i64)),
                        ),
                    );
                }
                std___cpp2rust_list_iterator_long_long__false_::operator_inc_6(LvalueRef::bind(
                    &raw mut position,
                ));
            }
        }
        std_list_long_long__std_allocator_long_long__::clear(LvalueRef::bind(&raw mut (*other)));
    }
    unsafe fn __reset(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_list_long_long__std_allocator_long_long__;
        (*(*this).end_).next = (*this).end_;
        (*(*this).end_).previous = (*this).end_;
        (*this).size_ = 0_usize;
    }
    unsafe fn __link(
        this: LvalueRef<Self>,
        mut next: *mut std___cpp2rust_list_link,
        mut link: *mut std___cpp2rust_list_link,
    ) -> std___cpp2rust_list_iterator_long_long__false_ {
        let this = this.as_ptr() as *mut std_list_long_long__std_allocator_long_long__;
        (*link).next = next;
        (*link).previous = (*next).previous;
        (*(*next).previous).next = link;
        (*next).previous = link;
        (*this).size_.prefix_inc();
        return {
            let mut __v: std___cpp2rust_list_iterator_long_long__false_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_long_long__false_::constructor_2(&raw mut __v, link);
            __v
        };
    }
    unsafe fn __unlink(
        this: LvalueRef<Self>,
        mut link: *mut std___cpp2rust_list_link,
    ) -> *mut std___cpp2rust_list_node_long_long_ {
        let this = this.as_ptr() as *mut std_list_long_long__std_allocator_long_long__;
        (*(*link).previous).next = (*link).next;
        (*(*link).next).previous = (*link).previous;
        (*this).size_.prefix_dec();
        return derived_ptr!(link, std___cpp2rust_list_node_long_long_, __base)
            as *mut std___cpp2rust_list_node_long_long_;
    }
    pub unsafe fn assign_15_class_std___cpp2rust_list_iterator_long_long__true__0(
        this: LvalueRef<Self>,
        mut first: std___cpp2rust_list_iterator_long_long__true_,
        mut last: std___cpp2rust_list_iterator_long_long__true_,
    ) {
        let this = this.as_ptr() as *mut std_list_long_long__std_allocator_long_long__;
        let mut position: std___cpp2rust_list_iterator_long_long__false_ =
            std_list_long_long__std_allocator_long_long__::begin_19(LvalueRef::bind(this));
        'loop_: while {
            temporary!(__tmp_4: std___cpp2rust_list_iterator_long_long__false_ = ZeroInitialization::zero_init());
            (!({
                let _a: *const std___cpp2rust_list_iterator_long_long__false_ = &position;
                temporary!(
                    __tmp_4 = std_list_long_long__std_allocator_long_long__::end_22(
                        LvalueRef::bind(this),
                    )
                );
                operator_eq_10(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_4))
            })) && (!({
                let _a: *const std___cpp2rust_list_iterator_long_long__true_ = &first;
                operator_eq_11(LvalueRef::bind(_a), LvalueRef::bind(&last))
            }))
        } {
            (*((std___cpp2rust_list_iterator_long_long__false_::operator_deref(LvalueRef::bind(
                &raw const position,
            )))
            .as_ptr() as *mut i64)) =
                *((std___cpp2rust_list_iterator_long_long__true_::operator_deref(LvalueRef::bind(
                    &raw const first,
                )))
                .as_ptr() as *const i64);
            std___cpp2rust_list_iterator_long_long__false_::operator_inc_6(LvalueRef::bind(
                &raw mut position,
            ));
            std___cpp2rust_list_iterator_long_long__true_::operator_inc_6(LvalueRef::bind(
                &raw mut first,
            ));
        }
        if {
            let _a: *const std___cpp2rust_list_iterator_long_long__true_ = &first;
            operator_eq_11(LvalueRef::bind(_a), LvalueRef::bind(&last))
        } {
            {
                temporary!(__tmp_5: std___cpp2rust_list_iterator_long_long__false_ = ZeroInitialization::zero_init());
                {
                    let __object = this;
                    let _last: std___cpp2rust_list_iterator_long_long__true_ = {
                        let mut __v: std___cpp2rust_list_iterator_long_long__true_ =
                            ZeroInitialization::zero_init();
                        std___cpp2rust_list_iterator_long_long__true_::constructor_3_1(
                            &raw mut __v,
                            LvalueRef::bind(temporary!(
                                __tmp_5 = std_list_long_long__std_allocator_long_long__::end_22(
                                    LvalueRef::bind(this),
                                )
                            )),
                        );
                        __v
                    };
                    std_list_long_long__std_allocator_long_long__::erase_55(
                        LvalueRef::bind(__object),
                        {
                            let mut __v: std___cpp2rust_list_iterator_long_long__true_ =
                                ZeroInitialization::zero_init();
                            std___cpp2rust_list_iterator_long_long__true_::constructor_3_1(
                                &raw mut __v,
                                LvalueRef::bind(&position),
                            );
                            __v
                        },
                        _last,
                    )
                }
            };
        } else {
            {
                temporary!(__tmp_6: std___cpp2rust_list_iterator_long_long__false_ = ZeroInitialization::zero_init());
                {
                    let __object = this;
                    let _position: std___cpp2rust_list_iterator_long_long__true_ = {
                        let mut __v: std___cpp2rust_list_iterator_long_long__true_ =
                            ZeroInitialization::zero_init();
                        std___cpp2rust_list_iterator_long_long__true_::constructor_3_1(
                            &raw mut __v,
                            LvalueRef::bind(temporary!(
                                __tmp_6 = std_list_long_long__std_allocator_long_long__::end_22(
                                    LvalueRef::bind(this),
                                )
                            )),
                        );
                        __v
                    };
                    std_list_long_long__std_allocator_long_long__::insert_52_class_std___cpp2rust_list_iterator_long_long__true__0 ( LvalueRef::bind(__object) , _position , first , last , )
                }
            };
        }
    }
    pub unsafe fn insert_52_class_std___cpp2rust_list_iterator_long_long__true__0(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_long_long__true_,
        mut first: std___cpp2rust_list_iterator_long_long__true_,
        mut last: std___cpp2rust_list_iterator_long_long__true_,
    ) -> std___cpp2rust_list_iterator_long_long__false_ {
        let this = this.as_ptr() as *mut std_list_long_long__std_allocator_long_long__;
        let mut before: *mut std___cpp2rust_list_link = (*position.__link_).previous;
        'loop_: while !({
            let _a: *const std___cpp2rust_list_iterator_long_long__true_ = &first;
            operator_eq_11(LvalueRef::bind(_a), LvalueRef::bind(&last))
        }) {
            {
                let __object = this;
                let _link: *mut std___cpp2rust_list_link = base_ptr!(
                    std_list_long_long__std_allocator_long_long__::__new_75_const_long_long_ref(
                        LvalueRef::bind(this),
                        LvalueRef::bind(
                            &(*((std___cpp2rust_list_iterator_long_long__true_::operator_deref(
                                LvalueRef::bind(&raw const first),
                            ))
                            .as_ptr() as *const i64))
                        ),
                    ),
                    __base
                )
                    as *mut std___cpp2rust_list_link;
                std_list_long_long__std_allocator_long_long__::__link(
                    LvalueRef::bind(__object),
                    position.__link_,
                    _link,
                )
            };
            std___cpp2rust_list_iterator_long_long__true_::operator_inc_6(LvalueRef::bind(
                &raw mut first,
            ));
        }
        return {
            let mut __v: std___cpp2rust_list_iterator_long_long__false_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_long_long__false_::constructor_2(
                &raw mut __v,
                (*before).next,
            );
            __v
        };
    }
    unsafe fn __new_75_long_long(
        this: LvalueRef<Self>,
        args: RvalueRef<i64>,
    ) -> *mut std___cpp2rust_list_node_long_long_ {
        let this = this.as_ptr() as *mut std_list_long_long__std_allocator_long_long__;
        let args = args.as_ptr() as *mut i64;
        return __cpp2rust_new_node_1(LvalueRef::bind(&(*this).allocator_), RvalueRef::bind(args));
    }
    unsafe fn __new_75_const_long_long_ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<i64>>,
    ) -> *mut std___cpp2rust_list_node_long_long_ {
        let this = this.as_ptr() as *mut std_list_long_long__std_allocator_long_long__;
        let args = args.as_ptr() as *const i64;
        return __cpp2rust_new_node_2(LvalueRef::bind(&(*this).allocator_), LvalueRef::bind(args));
    }
}
impl Destructible for std_list_long_long__std_allocator_long_long__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_list_long_long__std_allocator_long_long__;
        std_list_long_long__std_allocator_long_long__::clear(LvalueRef::bind(this));
        {
            let __p = (*this).end_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
    }
}
impl CopyAssignable for std_list_long_long__std_allocator_long_long__ {
    unsafe fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<std_list_long_long__std_allocator_long_long__>>,
    ) -> LvalueRef<std_list_long_long__std_allocator_long_long__> {
        let this = this.as_ptr() as *mut std_list_long_long__std_allocator_long_long__;
        let other = other.as_ptr() as *const std_list_long_long__std_allocator_long_long__;
        if ((this).cast_const()) != (other) {
            if {
                let _a: *const CxxAllocator<i64> = &(*this).allocator_;
                let _b: *const CxxAllocator<i64> = &(*other).allocator_;
                __cpp2rust_replaces_allocator_8(LvalueRef::bind(_a), LvalueRef::bind(_b))
            } {
                std_list_long_long__std_allocator_long_long__::clear(LvalueRef::bind(this));
            }
            ({
                let _allocator: *mut CxxAllocator<i64> = &mut (*this).allocator_;
                let _other: *const CxxAllocator<i64> = &(*other).allocator_;
                __cpp2rust_copy_allocator_9(LvalueRef::bind(_allocator), LvalueRef::bind(_other))
            });
            {
                let __object = this;
                let _first: std___cpp2rust_list_iterator_long_long__true_ =
                    std_list_long_long__std_allocator_long_long__::begin_20(LvalueRef::bind(
                        &raw const (*other),
                    ));
                let _last: std___cpp2rust_list_iterator_long_long__true_ =
                    std_list_long_long__std_allocator_long_long__::end_23(LvalueRef::bind(
                        &raw const (*other),
                    ));
                std_list_long_long__std_allocator_long_long__::assign_15_class_std___cpp2rust_list_iterator_long_long__true__0 ( LvalueRef::bind(__object) , _first , _last , )
            };
        }
        return LvalueRef::bind(&mut (*this));
    }
}
impl MoveAssignable for std_list_long_long__std_allocator_long_long__ {
    unsafe fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_list_long_long__std_allocator_long_long__>,
    ) -> LvalueRef<std_list_long_long__std_allocator_long_long__> {
        let this = this.as_ptr() as *mut std_list_long_long__std_allocator_long_long__;
        let other = other.as_ptr() as *mut std_list_long_long__std_allocator_long_long__;
        if (this) != (other) {
            std_list_long_long__std_allocator_long_long__::clear(LvalueRef::bind(this));
            if {
                let _a: *const CxxAllocator<i64> = &(*this).allocator_;
                let _b: *const CxxAllocator<i64> = &(*other).allocator_;
                __cpp2rust_takes_memory_6(LvalueRef::bind(_a), LvalueRef::bind(_b))
            } {
                {
                    let _allocator: *mut CxxAllocator<i64> = &mut (*this).allocator_;
                    let _other: *mut CxxAllocator<i64> = &mut (*other).allocator_;
                    __cpp2rust_move_allocator_7(
                        LvalueRef::bind(_allocator),
                        LvalueRef::bind(_other),
                    )
                };
                swap(
                    (&mut (*this).end_).bind_lvalue(),
                    (&mut (*other).end_).bind_lvalue(),
                );
                swap(
                    ((&mut (*this).size_ as *mut usize).cast::<u64>()).bind_lvalue(),
                    ((&mut (*other).size_ as *mut usize).cast::<u64>()).bind_lvalue(),
                );
            } else {
                std_list_long_long__std_allocator_long_long__::__take(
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
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Conv {
    pub base: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Sweep {
    pub maxima: std_list_long_long__std_allocator_long_long__,
}
impl Sweep {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Sweep>>) {
        let _a0 = _a0.as_ptr() as *const Sweep;
        std_list_long_long__std_allocator_long_long__::constructor_7(
            &raw mut (*this).maxima,
            LvalueRef::bind(&(*_a0).maxima),
        );
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Sweep>) {
        let _a0 = _a0.as_ptr() as *mut Sweep;
        std_list_long_long__std_allocator_long_long__::constructor_9(
            &raw mut (*this).maxima,
            RvalueRef::bind(&mut (*_a0).maxima),
        );
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        std_list_long_long__std_allocator_long_long__::constructor_1(&raw mut (*this).maxima);
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut c: Conv = Conv { base: 10 };
    libc::printf(
        c"%g %g %g\n".as_ptr() as *const libc::c_char,
        Conv::to_1_double(LvalueRef::bind(&raw const c), c"3".as_ptr()),
        Conv::to_1_float(LvalueRef::bind(&raw const c), c"4".as_ptr()) as f64,
        Conv::a(LvalueRef::bind(&raw const c)),
    );
    object!(s, Sweep::constructor_1());
    {
        temporary!(__tmp_7: i64 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_7 = 4_i64);
            std_list_long_long__std_allocator_long_long__::push_back_45(
                LvalueRef::bind(&raw mut s.maxima),
                RvalueRef::bind(&mut __tmp_7),
            )
        }
    };
    {
        temporary!(__tmp_8: i64 = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_8 = 2_i64);
            std_list_long_long__std_allocator_long_long__::push_back_45(
                LvalueRef::bind(&raw mut s.maxima),
                RvalueRef::bind(&mut __tmp_8),
            )
        }
    };
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        Sweep::run(LvalueRef::bind(&raw mut s)),
    );
    0
}
impl Swappable for std___cpp2rust_list_iterator_long_long__true_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std___cpp2rust_list_iterator_long_long__true_ {
    type IndirectionResult = LvalueRef<Const<i64>>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<i64>> {
        let a = a.as_ptr() as *const Self;
        LvalueRef::bind(
            &(*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr() as *const i64)),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_list_iterator_long_long__true_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_ptr() as *mut Self;
        LvalueRef::bind(
            &mut (*((Self::operator_inc_6(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_list_iterator_long_long__true_ {
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std___cpp2rust_list_iterator_long_long__true_ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_list_iterator_long_long__true_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_long_long__false__ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        mut base: std___cpp2rust_list_iterator_long_long__false_,
    ) {
        (&raw mut (*this).base_).write(base);
    }
    pub unsafe fn base(
        this: LvalueRef<Const<Self>>,
    ) -> std___cpp2rust_list_iterator_long_long__false_ {
        let this = this.as_ptr()
            as *const std_reverse_iterator_std___cpp2rust_list_iterator_long_long__false__;
        return (*this).base_;
    }
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_long_long__true__ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<
            Const<std_reverse_iterator_std___cpp2rust_list_iterator_long_long__false__>,
        >,
    ) {
        let other = other.as_ptr()
            as *const std_reverse_iterator_std___cpp2rust_list_iterator_long_long__false__;
        {
            temporary!(__tmp_0: std___cpp2rust_list_iterator_long_long__false_ = ZeroInitialization::zero_init());
            std___cpp2rust_list_iterator_long_long__true_::constructor_3_1(
                &raw mut (*this).base_,
                LvalueRef::bind(temporary!(
                    __tmp_0 =
                        std_reverse_iterator_std___cpp2rust_list_iterator_long_long__false__::base(
                            LvalueRef::bind(&raw const (*other)),
                        )
                )),
            )
        };
    }
}
impl Default for std_reverse_iterator_std___cpp2rust_list_iterator_long_long__true__ {
    fn default() -> Self {
        unsafe {
            std_reverse_iterator_std___cpp2rust_list_iterator_long_long__true__ {
                base_: <std___cpp2rust_list_iterator_long_long__true_>::default(),
            }
        }
    }
}
impl std_reverse_iterator_std___cpp2rust_list_iterator_long_long__true__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i64>> {
        let this = this.as_ptr()
            as *const std_reverse_iterator_std___cpp2rust_list_iterator_long_long__true__;
        let mut position: std___cpp2rust_list_iterator_long_long__true_ = (*this).base_;
        std___cpp2rust_list_iterator_long_long__true_::operator_dec_8(LvalueRef::bind(
            &raw mut position,
        ));
        return LvalueRef::bind(
            &(*((std___cpp2rust_list_iterator_long_long__true_::operator_deref(LvalueRef::bind(
                &raw const position,
            )))
            .as_ptr() as *const i64)),
        );
    }
    pub unsafe fn operator_inc_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_reverse_iterator_std___cpp2rust_list_iterator_long_long__true__> {
        let this = this.as_ptr()
            as *mut std_reverse_iterator_std___cpp2rust_list_iterator_long_long__true__;
        std___cpp2rust_list_iterator_long_long__true_::operator_dec_8(LvalueRef::bind(
            &raw mut (*this).base_,
        ));
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_9(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std_reverse_iterator_std___cpp2rust_list_iterator_long_long__true__ {
        let this = this.as_ptr()
            as *mut std_reverse_iterator_std___cpp2rust_list_iterator_long_long__true__;
        let mut old: std_reverse_iterator_std___cpp2rust_list_iterator_long_long__true__ = *this;
        std___cpp2rust_list_iterator_long_long__true_::operator_dec_8(LvalueRef::bind(
            &raw mut (*this).base_,
        ));
        return old;
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_less_long_long_ {
    __empty: EmptyObject,
}
impl std_less_long_long_ {
    pub unsafe fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i64>>,
        b: LvalueRef<Const<i64>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_less_long_long_;
        let a = a.as_ptr() as *const i64;
        let b = b.as_ptr() as *const i64;
        return (*a) < (*b);
    }
}
impl std___cpp2rust_list_node_long_long_ {}
impl std___cpp2rust_list_node_long_long_ {}
impl std___cpp2rust_list_iterator_long_long__true_ {}
impl Default for std___cpp2rust_list_iterator_long_long__true_ {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_list_iterator_long_long__true_ {
                __link_: std::ptr::null_mut(),
            }
        }
    }
}
impl std___cpp2rust_list_iterator_long_long__true_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn operator_dec_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_list_iterator_long_long__true_> {
        let this = this.as_ptr() as *mut std___cpp2rust_list_iterator_long_long__true_;
        (*this).__link_ = (*(*this).__link_).previous;
        return LvalueRef::bind(&mut (*this));
    }
}
impl std_list_long_long__std_allocator_long_long__ {
    pub unsafe fn constructor_2(this: *mut Self, allocator: LvalueRef<Const<CxxAllocator<i64>>>) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<i64>;
        (&raw mut (*this).end_).write(Box::leak(Box::<std___cpp2rust_list_link>::new(
            <std___cpp2rust_list_link>::default(),
        )) as *mut std___cpp2rust_list_link);
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).allocator_).write(Default::default());
        std_list_long_long__std_allocator_long_long__::__reset(LvalueRef::bind(this));
    }
    pub unsafe fn rbegin_25(
        this: LvalueRef<Self>,
    ) -> std_reverse_iterator_std___cpp2rust_list_iterator_long_long__false__ {
        let this = this.as_ptr() as *mut std_list_long_long__std_allocator_long_long__;
        return {
            let mut __v: std_reverse_iterator_std___cpp2rust_list_iterator_long_long__false__ =
                ZeroInitialization::zero_init();
            std_reverse_iterator_std___cpp2rust_list_iterator_long_long__false__::constructor_2(
                &raw mut __v,
                std_list_long_long__std_allocator_long_long__::end_22(LvalueRef::bind(this)),
            );
            __v
        };
    }
    pub unsafe fn empty(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_list_long_long__std_allocator_long_long__;
        return ((*this).size_) == (0_usize);
    }
    pub unsafe fn front_36(this: LvalueRef<Self>) -> LvalueRef<i64> {
        let this = this.as_ptr() as *mut std_list_long_long__std_allocator_long_long__;
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*(*this).end_).next,
                std___cpp2rust_list_node_long_long_,
                __base
            ) as *mut std___cpp2rust_list_node_long_long_))
                .value,
        );
    }
    pub unsafe fn splice_58(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_long_long__true_,
        other: LvalueRef<std_list_long_long__std_allocator_long_long__>,
    ) {
        let this = this.as_ptr() as *mut std_list_long_long__std_allocator_long_long__;
        let other = other.as_ptr() as *mut std_list_long_long__std_allocator_long_long__;
        if (this) != (other) {
            {
                temporary!(__tmp_1: std___cpp2rust_list_iterator_long_long__false_ = ZeroInitialization::zero_init());
                temporary!(__tmp_2: std___cpp2rust_list_iterator_long_long__false_ = ZeroInitialization::zero_init());
                {
                    let __object = this;
                    let _other: *mut std_list_long_long__std_allocator_long_long__ = other;
                    let _first: std___cpp2rust_list_iterator_long_long__true_ = {
                        let mut __v: std___cpp2rust_list_iterator_long_long__true_ =
                            ZeroInitialization::zero_init();
                        std___cpp2rust_list_iterator_long_long__true_::constructor_3_1(
                            &raw mut __v,
                            LvalueRef::bind(temporary!(
                                __tmp_1 = std_list_long_long__std_allocator_long_long__::begin_19(
                                    LvalueRef::bind(&raw mut (*other)),
                                )
                            )),
                        );
                        __v
                    };
                    let _last: std___cpp2rust_list_iterator_long_long__true_ = {
                        let mut __v: std___cpp2rust_list_iterator_long_long__true_ =
                            ZeroInitialization::zero_init();
                        std___cpp2rust_list_iterator_long_long__true_::constructor_3_1(
                            &raw mut __v,
                            LvalueRef::bind(temporary!(
                                __tmp_2 = std_list_long_long__std_allocator_long_long__::end_22(
                                    LvalueRef::bind(&raw mut (*other)),
                                )
                            )),
                        );
                        __v
                    };
                    std_list_long_long__std_allocator_long_long__::splice_62(
                        LvalueRef::bind(__object),
                        position,
                        LvalueRef::bind(_other),
                        _first,
                        _last,
                    )
                }
            };
        }
    }
    pub unsafe fn splice_60(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_long_long__true_,
        other: LvalueRef<std_list_long_long__std_allocator_long_long__>,
        mut element: std___cpp2rust_list_iterator_long_long__true_,
    ) {
        let this = this.as_ptr() as *mut std_list_long_long__std_allocator_long_long__;
        let other = other.as_ptr() as *mut std_list_long_long__std_allocator_long_long__;
        if ((position.__link_) != (element.__link_))
            && ((position.__link_) != ((*element.__link_).next))
        {
            {
                let __object = this;
                let _next: *mut std___cpp2rust_list_link = position.__link_;
                let _link: *mut std___cpp2rust_list_link = base_ptr!(
                    std_list_long_long__std_allocator_long_long__::__unlink(
                        LvalueRef::bind(&raw mut (*other)),
                        element.__link_,
                    ),
                    __base
                )
                    as *mut std___cpp2rust_list_link;
                std_list_long_long__std_allocator_long_long__::__link(
                    LvalueRef::bind(__object),
                    _next,
                    _link,
                )
            };
        }
    }
    pub unsafe fn splice_62(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_long_long__true_,
        other: LvalueRef<std_list_long_long__std_allocator_long_long__>,
        mut first: std___cpp2rust_list_iterator_long_long__true_,
        mut last: std___cpp2rust_list_iterator_long_long__true_,
    ) {
        let this = this.as_ptr() as *mut std_list_long_long__std_allocator_long_long__;
        let other = other.as_ptr() as *mut std_list_long_long__std_allocator_long_long__;
        if {
            let _a: *const std___cpp2rust_list_iterator_long_long__true_ = &position;
            operator_eq_11(LvalueRef::bind(_a), LvalueRef::bind(&last))
        } {
            return;
        }
        'loop_: while !({
            let _a: *const std___cpp2rust_list_iterator_long_long__true_ = &first;
            operator_eq_11(LvalueRef::bind(_a), LvalueRef::bind(&last))
        }) {
            let mut link: *mut std___cpp2rust_list_link = first.__link_;
            std___cpp2rust_list_iterator_long_long__true_::operator_inc_6(LvalueRef::bind(
                &raw mut first,
            ));
            std_list_long_long__std_allocator_long_long__::__link(
                LvalueRef::bind(this),
                position.__link_,
                base_ptr!(
                    std_list_long_long__std_allocator_long_long__::__unlink(
                        LvalueRef::bind(&raw mut (*other)),
                        link,
                    ),
                    __base
                ) as *mut std___cpp2rust_list_link,
            );
        }
    }
    pub unsafe fn sort(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_list_long_long__std_allocator_long_long__;
        std_list_long_long__std_allocator_long_long__::sort_73_struct_std_less_long_long_(
            LvalueRef::bind(this),
            <std_less_long_long_>::default(),
        );
    }
    pub unsafe fn merge_70_struct_std_less_long_long_(
        this: LvalueRef<Self>,
        other: LvalueRef<std_list_long_long__std_allocator_long_long__>,
        mut compare: std_less_long_long_,
    ) {
        let this = this.as_ptr() as *mut std_list_long_long__std_allocator_long_long__;
        let other = other.as_ptr() as *mut std_list_long_long__std_allocator_long_long__;
        if (this) == (other) {
            return;
        }
        let mut position: std___cpp2rust_list_iterator_long_long__false_ =
            std_list_long_long__std_allocator_long_long__::begin_19(LvalueRef::bind(this));
        'loop_: while {
            temporary!(__tmp_3: std___cpp2rust_list_iterator_long_long__false_ = ZeroInitialization::zero_init());
            (!({
                let _a: *const std___cpp2rust_list_iterator_long_long__false_ = &position;
                temporary!(
                    __tmp_3 = std_list_long_long__std_allocator_long_long__::end_22(
                        LvalueRef::bind(this),
                    )
                );
                operator_eq_10(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_3))
            })) && (!(std_list_long_long__std_allocator_long_long__::empty(LvalueRef::bind(
                &raw const (*other),
            ))))
        } {
            if std_less_long_long_::operator_call(
                LvalueRef::bind(&raw const compare),
                LvalueRef::bind(
                    (std_list_long_long__std_allocator_long_long__::front_36(LvalueRef::bind(
                        &raw mut (*other),
                    )))
                    .as_ptr() as *mut i64,
                ),
                LvalueRef::bind(
                    &(*((std___cpp2rust_list_iterator_long_long__false_::operator_deref(
                        LvalueRef::bind(&raw const position),
                    ))
                    .as_ptr() as *mut i64)),
                ),
            ) {
                {
                    temporary!(__tmp_4: std___cpp2rust_list_iterator_long_long__false_ = ZeroInitialization::zero_init());
                    {
                        let __object = this;
                        let _other: *mut std_list_long_long__std_allocator_long_long__ = other;
                        let _element: std___cpp2rust_list_iterator_long_long__true_ = {
                            let mut __v: std___cpp2rust_list_iterator_long_long__true_ =
                                ZeroInitialization::zero_init();
                            std___cpp2rust_list_iterator_long_long__true_::constructor_3_1(
                                &raw mut __v,
                                LvalueRef::bind(temporary!(
                                    __tmp_4 =
                                        std_list_long_long__std_allocator_long_long__::begin_19(
                                            LvalueRef::bind(&raw mut (*other)),
                                        )
                                )),
                            );
                            __v
                        };
                        std_list_long_long__std_allocator_long_long__::splice_60(
                            LvalueRef::bind(__object),
                            {
                                let mut __v: std___cpp2rust_list_iterator_long_long__true_ =
                                    ZeroInitialization::zero_init();
                                std___cpp2rust_list_iterator_long_long__true_::constructor_3_1(
                                    &raw mut __v,
                                    LvalueRef::bind(&position),
                                );
                                __v
                            },
                            LvalueRef::bind(_other),
                            _element,
                        )
                    }
                };
            } else {
                std___cpp2rust_list_iterator_long_long__false_::operator_inc_6(LvalueRef::bind(
                    &raw mut position,
                ));
            }
        }
        {
            temporary!(__tmp_5: std___cpp2rust_list_iterator_long_long__false_ = ZeroInitialization::zero_init());
            {
                let __object = this;
                let _position: std___cpp2rust_list_iterator_long_long__true_ = {
                    let mut __v: std___cpp2rust_list_iterator_long_long__true_ =
                        ZeroInitialization::zero_init();
                    std___cpp2rust_list_iterator_long_long__true_::constructor_3_1(
                        &raw mut __v,
                        LvalueRef::bind(temporary!(
                            __tmp_5 = std_list_long_long__std_allocator_long_long__::end_22(
                                LvalueRef::bind(this),
                            )
                        )),
                    );
                    __v
                };
                std_list_long_long__std_allocator_long_long__::splice_58(
                    LvalueRef::bind(__object),
                    _position,
                    LvalueRef::bind(other),
                )
            }
        };
    }
    pub unsafe fn sort_73_struct_std_less_long_long_(
        this: LvalueRef<Self>,
        mut compare: std_less_long_long_,
    ) {
        let this = this.as_ptr() as *mut std_list_long_long__std_allocator_long_long__;
        if ((*this).size_) < (2_usize) {
            return;
        }
        object!(
            half,
            std_list_long_long__std_allocator_long_long__::constructor_2(LvalueRef::bind(
                &(*this).allocator_
            ))
        );
        let mut middle: std___cpp2rust_list_iterator_long_long__false_ =
            std_list_long_long__std_allocator_long_long__::begin_19(LvalueRef::bind(this));
        {
            let mut i: usize = ((*this).size_).wrapping_div(2_usize);
            'loop_: while (i) > (0_usize) {
                'for_body: {
                    std___cpp2rust_list_iterator_long_long__false_::operator_inc_6(
                        LvalueRef::bind(&raw mut middle),
                    );
                }
                i.prefix_dec();
            }
        }
        {
            temporary!(__tmp_6: std___cpp2rust_list_iterator_long_long__false_ = ZeroInitialization::zero_init());
            temporary!(__tmp_7: std___cpp2rust_list_iterator_long_long__false_ = ZeroInitialization::zero_init());
            {
                let __object = &raw mut half;
                let _position: std___cpp2rust_list_iterator_long_long__true_ = {
                    let mut __v: std___cpp2rust_list_iterator_long_long__true_ =
                        ZeroInitialization::zero_init();
                    std___cpp2rust_list_iterator_long_long__true_::constructor_3_1(
                        &raw mut __v,
                        LvalueRef::bind(temporary!(
                            __tmp_6 = std_list_long_long__std_allocator_long_long__::end_22(
                                LvalueRef::bind(&raw mut half),
                            )
                        )),
                    );
                    __v
                };
                let _other: *mut std_list_long_long__std_allocator_long_long__ = &mut (*this);
                let _last: std___cpp2rust_list_iterator_long_long__true_ = {
                    let mut __v: std___cpp2rust_list_iterator_long_long__true_ =
                        ZeroInitialization::zero_init();
                    std___cpp2rust_list_iterator_long_long__true_::constructor_3_1(
                        &raw mut __v,
                        LvalueRef::bind(temporary!(
                            __tmp_7 = std_list_long_long__std_allocator_long_long__::end_22(
                                LvalueRef::bind(this),
                            )
                        )),
                    );
                    __v
                };
                std_list_long_long__std_allocator_long_long__::splice_62(
                    LvalueRef::bind(__object),
                    _position,
                    LvalueRef::bind(_other),
                    {
                        let mut __v: std___cpp2rust_list_iterator_long_long__true_ =
                            ZeroInitialization::zero_init();
                        std___cpp2rust_list_iterator_long_long__true_::constructor_3_1(
                            &raw mut __v,
                            LvalueRef::bind(&middle),
                        );
                        __v
                    },
                    _last,
                )
            }
        };
        let mut rest: Rest_12 = Rest_12 {
            self_: &mut (*this),
            half: &mut half,
        };
        let _dtor_rest = DestroyGuard::new(&raw mut rest);
        std_list_long_long__std_allocator_long_long__::sort_73_struct_std_less_long_long_(
            LvalueRef::bind(this),
            compare,
        );
        std_list_long_long__std_allocator_long_long__::sort_73_struct_std_less_long_long_(
            LvalueRef::bind(&raw mut half),
            compare,
        );
        std_list_long_long__std_allocator_long_long__::merge_70_struct_std_less_long_long_(
            LvalueRef::bind(this),
            LvalueRef::bind(&mut half),
            compare,
        );
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Clone, VaArg, CppRecord, TriviallyDefaultConstructible, CopyAssignable, MoveAssignable,
)]
pub struct Rest_12 {
    pub self_: *mut std_list_long_long__std_allocator_long_long__,
    pub half: *mut std_list_long_long__std_allocator_long_long__,
}
impl Destructible for Rest_12 {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut Rest_12;
        {
            temporary!(__tmp_8: std___cpp2rust_list_iterator_long_long__false_ = ZeroInitialization::zero_init());
            {
                let __object = &raw mut (*(*this).self_);
                let _position: std___cpp2rust_list_iterator_long_long__true_ = {
                    let mut __v: std___cpp2rust_list_iterator_long_long__true_ =
                        ZeroInitialization::zero_init();
                    std___cpp2rust_list_iterator_long_long__true_::constructor_3_1(
                        &raw mut __v,
                        LvalueRef::bind(temporary!(
                            __tmp_8 = std_list_long_long__std_allocator_long_long__::end_22(
                                LvalueRef::bind(&raw mut (*(*this).self_)),
                            )
                        )),
                    );
                    __v
                };
                let _other: *mut std_list_long_long__std_allocator_long_long__ = (*this).half;
                std_list_long_long__std_allocator_long_long__::splice_58(
                    LvalueRef::bind(__object),
                    _position,
                    LvalueRef::bind(_other),
                )
            }
        };
    }
}
impl Conv {
    pub unsafe fn half_2_double(this: LvalueRef<Const<Self>>, mut x: f64) -> f64 {
        let this = this.as_ptr() as *const Conv;
        return (x) / (2_f64);
    }
    pub unsafe fn half_2_int(this: LvalueRef<Const<Self>>, mut x: i32) -> i32 {
        let this = this.as_ptr() as *const Conv;
        return (x) / (2);
    }
}
impl Conv {
    pub unsafe fn to_1_double(this: LvalueRef<Const<Self>>, mut s: *const libc::c_char) -> f64 {
        let this = this.as_ptr() as *const Conv;
        return (Conv::half_2_double(
            LvalueRef::bind(this),
            (((*s.offset((0) as isize)) as i32) - (('0' as libc::c_char) as i32)) as f64,
        )) * ((*this).base as f64);
    }
}
impl Conv {
    pub unsafe fn to_1_float(this: LvalueRef<Const<Self>>, mut s: *const libc::c_char) -> f32 {
        let this = this.as_ptr() as *const Conv;
        return ((((*s.offset((0) as isize)) as i32) - (('0' as libc::c_char) as i32)) as f32)
            * (2_f32);
    }
}
impl Conv {
    pub unsafe fn a(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.as_ptr() as *const Conv;
        return Conv::half_2_int(LvalueRef::bind(this), 9) as f64;
    }
}
impl Sweep {
    pub unsafe fn run(this: LvalueRef<Self>) -> i32 {
        let this = this.as_ptr() as *mut Sweep;
        let mut it: std___cpp2rust_list_iterator_long_long__true_ =
            <std___cpp2rust_list_iterator_long_long__true_>::default();
        let mut r: std_reverse_iterator_std___cpp2rust_list_iterator_long_long__true__ =
            <std_reverse_iterator_std___cpp2rust_list_iterator_long_long__true__>::default();
        std_list_long_long__std_allocator_long_long__::sort(LvalueRef::bind(
            &raw mut (*this).maxima,
        ));
        {
            temporary!(__tmp_10: std___cpp2rust_list_iterator_long_long__false_ = ZeroInitialization::zero_init());
            temporary!(__tmp_9: std___cpp2rust_list_iterator_long_long__true_ = ZeroInitialization::zero_init());
            MoveAssignable::move_assign(
                (&mut it).bind_lvalue(),
                (temporary!(
                    __tmp_9,
                    std___cpp2rust_list_iterator_long_long__true_::constructor_3_1(
                        &raw mut __tmp_9,
                        LvalueRef::bind(temporary!(
                            __tmp_10 = std_list_long_long__std_allocator_long_long__::begin_19(
                                LvalueRef::bind(&raw mut (*this).maxima),
                            )
                        ))
                    )
                ))
                .bind_rvalue(),
            )
            .as_ptr()
        };
        {
            temporary!(__tmp_12: std_reverse_iterator_std___cpp2rust_list_iterator_long_long__false__ = ZeroInitialization::zero_init());
            temporary!(__tmp_11: std_reverse_iterator_std___cpp2rust_list_iterator_long_long__true__ = ZeroInitialization::zero_init());
            MoveAssignable::move_assign((& mut r ).bind_lvalue(), (temporary!(__tmp_11, std_reverse_iterator_std___cpp2rust_list_iterator_long_long__true__::constructor_3_1(&raw mut __tmp_11, LvalueRef::bind(temporary!(__tmp_12 = std_list_long_long__std_allocator_long_long__::rbegin_25 ( LvalueRef::bind(&raw mut ( * this ) . maxima ) , ) ) )) )).bind_rvalue()).as_ptr()
        };
        return   (   (   (   * ((std___cpp2rust_list_iterator_long_long__true_ :: operator_deref ( LvalueRef::bind(&raw const it ) , ) ).as_ptr() as *const i64 )   ) * ( 10_i64 )   ) + (   * ((std_reverse_iterator_std___cpp2rust_list_iterator_long_long__true__ :: operator_deref ( LvalueRef::bind(&raw const r ) , ) ).as_ptr() as *const i64 )   )   ) as i32   ;
    }
}
impl Swappable for std_reverse_iterator_std___cpp2rust_list_iterator_long_long__true__ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>>
    for std_reverse_iterator_std___cpp2rust_list_iterator_long_long__true__
{
    type IndirectionResult = LvalueRef<Const<i64>>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<Const<i64>> {
        let a = a.as_ptr() as *const Self;
        LvalueRef::bind(
            &(*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr() as *const i64)),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>>
    for std_reverse_iterator_std___cpp2rust_list_iterator_long_long__true__
{
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_ptr() as *mut Self;
        LvalueRef::bind(
            &mut (*((Self::operator_inc_8(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>>
    for std_reverse_iterator_std___cpp2rust_list_iterator_long_long__true__
{
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_9(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std_reverse_iterator_std___cpp2rust_list_iterator_long_long__true__
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)>
    for std_reverse_iterator_std___cpp2rust_list_iterator_long_long__true__
{
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
#[derive(Clone, Copy, Default, VaArg, CppRecord, Destructible, TriviallyDestructible)]
pub struct std_in_place_index_t_0_;
pub unsafe fn __cpp2rust_init_globals() {
    std::cell::LazyCell::force(&*&raw const in_place_index_0);
}
