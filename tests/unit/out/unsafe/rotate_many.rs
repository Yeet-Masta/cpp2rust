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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct std_allocator_arg_t {
    __empty: EmptyObject,
}
pub unsafe fn __cpp2rust_new_node_0(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: LvalueRef<Const<i32>>,
) -> *mut std___cpp2rust_forward_node_int_ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
    let args = args.as_ptr() as *const i32;
    {
        return {
            let __p: *mut std___cpp2rust_forward_node_int_ =
                Box::leak(Box::new(<std___cpp2rust_forward_node_int_>::zero_init()));
            std___cpp2rust_forward_node_int_::constructor_1_1(__p, LvalueRef::bind(args));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_new_node_1(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: LvalueRef<Const<i32>>,
) -> *mut std___cpp2rust_list_node_int_ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
    let args = args.as_ptr() as *const i32;
    {
        return {
            let __p: *mut std___cpp2rust_list_node_int_ =
                Box::leak(Box::new(<std___cpp2rust_list_node_int_>::zero_init()));
            std___cpp2rust_list_node_int_::constructor_1_1(__p, LvalueRef::bind(args));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_2(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    mut object: *mut std___cpp2rust_forward_node_int_,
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
pub unsafe fn __cpp2rust_delete_3(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    mut object: *mut std___cpp2rust_list_node_int_,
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
pub struct std___cpp2rust_forward_link {
    pub next: *mut std___cpp2rust_forward_link,
}
impl std___cpp2rust_forward_link {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_forward_link {
    fn default() -> Self {
        unsafe {
            std___cpp2rust_forward_link {
                next: std::ptr::null_mut(),
            }
        }
    }
}
impl std___cpp2rust_forward_node_int_ {
    pub unsafe fn constructor_1_1(this: *mut Self, args: LvalueRef<Const<i32>>) {
        let args = args.as_ptr() as *const i32;
        (&raw mut (*this).__base).write(<std___cpp2rust_forward_link>::default());
        (&raw mut (*this).value).write(*args);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_forward_node_int_ {
    pub __base: std___cpp2rust_forward_link,
    pub value: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_forward_iterator_int__false_ {
    pub __link_: *mut std___cpp2rust_forward_link,
}
impl std___cpp2rust_forward_iterator_int__false_ {
    pub unsafe fn constructor_2(this: *mut Self, mut link: *mut std___cpp2rust_forward_link) {
        (&raw mut (*this).__link_).write(link);
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.as_ptr() as *const std___cpp2rust_forward_iterator_int__false_;
        return LvalueRef::bind(
            &mut (*(derived_ptr!((*this).__link_, std___cpp2rust_forward_node_int_, __base)
                as *mut std___cpp2rust_forward_node_int_))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_forward_iterator_int__false_> {
        let this = this.as_ptr() as *mut std___cpp2rust_forward_iterator_int__false_;
        (*this).__link_ = (*(*this).__link_).next;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_forward_iterator_int__false_ {
        let this = this.as_ptr() as *mut std___cpp2rust_forward_iterator_int__false_;
        let mut old: std___cpp2rust_forward_iterator_int__false_ = *this;
        (*this).__link_ = (*(*this).__link_).next;
        return old;
    }
}
impl IteratorTraits for std___cpp2rust_forward_iterator_int__false_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *mut i32;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = ForwardIteratorTag;
}
impl std___cpp2rust_forward_iterator_int__true_ {
    pub unsafe fn constructor_3_1(
        this: *mut Self,
        other: LvalueRef<Const<std___cpp2rust_forward_iterator_int__false_>>,
    ) {
        let other = other.as_ptr() as *const std___cpp2rust_forward_iterator_int__false_;
        (&raw mut (*this).__link_).write((*other).__link_);
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std___cpp2rust_forward_iterator_int__true_ {
    pub __link_: *mut std___cpp2rust_forward_link,
}
impl std___cpp2rust_forward_iterator_int__true_ {}
impl IteratorTraits for std___cpp2rust_forward_iterator_int__true_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *const i32;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = ForwardIteratorTag;
}
pub unsafe fn operator_eq_4(
    a: LvalueRef<Const<std___cpp2rust_forward_iterator_int__false_>>,
    b: LvalueRef<Const<std___cpp2rust_forward_iterator_int__false_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_forward_iterator_int__false_;
    let b = b.as_ptr() as *const std___cpp2rust_forward_iterator_int__false_;
    return ((*a).__link_) == ((*b).__link_);
}
pub unsafe fn operator_ne_5(
    a: LvalueRef<Const<std___cpp2rust_forward_iterator_int__false_>>,
    b: LvalueRef<Const<std___cpp2rust_forward_iterator_int__false_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_forward_iterator_int__false_;
    let b = b.as_ptr() as *const std___cpp2rust_forward_iterator_int__false_;
    return ((*a).__link_) != ((*b).__link_);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_forward_list_int__std_allocator_int__ {
    head_: *mut std___cpp2rust_forward_link,
    allocator_: CxxAllocator<i32>,
}
impl std_forward_list_int__std_allocator_int__ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        values: ParameterObject<CxxInitializerList<i32>>,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let values = values.as_ptr() as *mut CxxInitializerList<i32>;
        let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
        (&raw mut (*this).head_).write(Box::leak(Box::<std___cpp2rust_forward_link>::new(
            <std___cpp2rust_forward_link>::default(),
        )) as *mut std___cpp2rust_forward_link);
        (&raw mut (*this).allocator_).write(Default::default());
        {
            temporary!(__tmp_0: std___cpp2rust_forward_iterator_int__false_ = ZeroInitialization::zero_init());
            {
                let __object = this;
                let _position: std___cpp2rust_forward_iterator_int__true_ = {
                    let mut __v: std___cpp2rust_forward_iterator_int__true_ =
                        ZeroInitialization::zero_init();
                    std___cpp2rust_forward_iterator_int__true_::constructor_3_1(
                        &raw mut __v,
                        LvalueRef::bind(temporary!(
                            __tmp_0 = std_forward_list_int__std_allocator_int__::before_begin_19(
                                LvalueRef::bind(this),
                            )
                        )),
                    );
                    __v
                };
                let _first: *const i32 = (*values).begin();
                let _last: *const i32 = (*values).end();
                std_forward_list_int__std_allocator_int__::insert_after_40_const_int_ptr_0(
                    LvalueRef::bind(__object),
                    _position,
                    _first,
                    _last,
                )
            }
        };
    }
    pub unsafe fn before_begin_19(
        this: LvalueRef<Self>,
    ) -> std___cpp2rust_forward_iterator_int__false_ {
        let this = this.as_ptr() as *mut std_forward_list_int__std_allocator_int__;
        return {
            let mut __v: std___cpp2rust_forward_iterator_int__false_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_forward_iterator_int__false_::constructor_2(&raw mut __v, (*this).head_);
            __v
        };
    }
    pub unsafe fn begin_22(this: LvalueRef<Self>) -> std___cpp2rust_forward_iterator_int__false_ {
        let this = this.as_ptr() as *mut std_forward_list_int__std_allocator_int__;
        return {
            let mut __v: std___cpp2rust_forward_iterator_int__false_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_forward_iterator_int__false_::constructor_2(
                &raw mut __v,
                (*(*this).head_).next,
            );
            __v
        };
    }
    pub unsafe fn end_25(this: LvalueRef<Self>) -> std___cpp2rust_forward_iterator_int__false_ {
        let this = this.as_ptr() as *mut std_forward_list_int__std_allocator_int__;
        return {
            let mut __v: std___cpp2rust_forward_iterator_int__false_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_forward_iterator_int__false_::constructor_2(
                &raw mut __v,
                std::ptr::null_mut(),
            );
            __v
        };
    }
    pub unsafe fn erase_after_43(
        this: LvalueRef<Self>,
        mut first: std___cpp2rust_forward_iterator_int__true_,
        mut last: std___cpp2rust_forward_iterator_int__true_,
    ) -> std___cpp2rust_forward_iterator_int__false_ {
        let this = this.as_ptr() as *mut std_forward_list_int__std_allocator_int__;
        'loop_: while ((*first.__link_).next) != (last.__link_) {
            std_forward_list_int__std_allocator_int__::__delete(
                LvalueRef::bind(this),
                std_forward_list_int__std_allocator_int__::__unlink_after(first.__link_),
            );
        }
        return {
            let mut __v: std___cpp2rust_forward_iterator_int__false_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_forward_iterator_int__false_::constructor_2(&raw mut __v, last.__link_);
            __v
        };
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_forward_list_int__std_allocator_int__;
        {
            temporary!(__tmp_1: std___cpp2rust_forward_iterator_int__false_ = ZeroInitialization::zero_init());
            temporary!(__tmp_2: std___cpp2rust_forward_iterator_int__false_ = ZeroInitialization::zero_init());
            {
                let __object = this;
                let _first: std___cpp2rust_forward_iterator_int__true_ = {
                    let mut __v: std___cpp2rust_forward_iterator_int__true_ =
                        ZeroInitialization::zero_init();
                    std___cpp2rust_forward_iterator_int__true_::constructor_3_1(
                        &raw mut __v,
                        LvalueRef::bind(temporary!(
                            __tmp_1 = std_forward_list_int__std_allocator_int__::before_begin_19(
                                LvalueRef::bind(this),
                            )
                        )),
                    );
                    __v
                };
                let _last: std___cpp2rust_forward_iterator_int__true_ = {
                    let mut __v: std___cpp2rust_forward_iterator_int__true_ =
                        ZeroInitialization::zero_init();
                    std___cpp2rust_forward_iterator_int__true_::constructor_3_1(
                        &raw mut __v,
                        LvalueRef::bind(temporary!(
                            __tmp_2 = std_forward_list_int__std_allocator_int__::end_25(
                                LvalueRef::bind(this),
                            )
                        )),
                    );
                    __v
                };
                std_forward_list_int__std_allocator_int__::erase_after_43(
                    LvalueRef::bind(__object),
                    _first,
                    _last,
                )
            }
        };
    }
    unsafe fn __delete(this: LvalueRef<Self>, mut node: *mut std___cpp2rust_forward_node_int_) {
        let this = this.as_ptr() as *mut std_forward_list_int__std_allocator_int__;
        __cpp2rust_delete_2(LvalueRef::bind(&(*this).allocator_), node);
    }
    unsafe fn __link(
        mut before: *mut std___cpp2rust_forward_link,
        mut link: *mut std___cpp2rust_forward_link,
    ) -> std___cpp2rust_forward_iterator_int__false_ {
        (*link).next = (*before).next;
        (*before).next = link;
        return {
            let mut __v: std___cpp2rust_forward_iterator_int__false_ =
                ZeroInitialization::zero_init();
            std___cpp2rust_forward_iterator_int__false_::constructor_2(&raw mut __v, link);
            __v
        };
    }
    unsafe fn __unlink_after(
        mut before: *mut std___cpp2rust_forward_link,
    ) -> *mut std___cpp2rust_forward_node_int_ {
        let mut link: *mut std___cpp2rust_forward_link = (*before).next;
        (*before).next = (*link).next;
        return derived_ptr!(link, std___cpp2rust_forward_node_int_, __base)
            as *mut std___cpp2rust_forward_node_int_;
    }
    pub unsafe fn insert_after_40_const_int_ptr_0(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_forward_iterator_int__true_,
        mut first: *const i32,
        mut last: *const i32,
    ) -> std___cpp2rust_forward_iterator_int__false_ {
        let this = this.as_ptr() as *mut std_forward_list_int__std_allocator_int__;
        object!(
            inserted,
            std___cpp2rust_forward_iterator_int__false_::constructor_2(position.__link_)
        );
        'loop_: while (first) != (last) {
            MoveAssignable::move_assign(
                (&mut inserted).bind_lvalue(),
                (&mut (std_forward_list_int__std_allocator_int__::__link(
                    inserted.__link_,
                    base_ptr!(
                        std_forward_list_int__std_allocator_int__::__new_65_const_int_ref(
                            LvalueRef::bind(this),
                            LvalueRef::bind(&(*first)),
                        ),
                        __base
                    ) as *mut std___cpp2rust_forward_link,
                )))
                    .bind_rvalue(),
            )
            .as_ptr();
            first.prefix_inc();
        }
        return inserted;
    }
    unsafe fn __new_65_const_int_ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<i32>>,
    ) -> *mut std___cpp2rust_forward_node_int_ {
        let this = this.as_ptr() as *mut std_forward_list_int__std_allocator_int__;
        let args = args.as_ptr() as *const i32;
        return __cpp2rust_new_node_0(LvalueRef::bind(&(*this).allocator_), LvalueRef::bind(args));
    }
}
impl Destructible for std_forward_list_int__std_allocator_int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_forward_list_int__std_allocator_int__;
        std_forward_list_int__std_allocator_int__::clear(LvalueRef::bind(this));
        {
            let __p = (*this).head_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
            }
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(&raw mut (*this).allocator_));
    }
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
    pub unsafe fn constructor_1_1(this: *mut Self, args: LvalueRef<Const<i32>>) {
        let args = args.as_ptr() as *const i32;
        (&raw mut (*this).__base).write(<std___cpp2rust_list_link>::default());
        (&raw mut (*this).value).write(*args);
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
        let this = this.as_ptr() as *const std___cpp2rust_list_iterator_int__false_;
        return LvalueRef::bind(
            &mut (*(derived_ptr!((*this).__link_, std___cpp2rust_list_node_int_, __base)
                as *mut std___cpp2rust_list_node_int_))
                .value,
        );
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_list_iterator_int__false_> {
        let this = this.as_ptr() as *mut std___cpp2rust_list_iterator_int__false_;
        (*this).__link_ = (*(*this).__link_).next;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_ptr() as *mut std___cpp2rust_list_iterator_int__false_;
        let mut old: std___cpp2rust_list_iterator_int__false_ = *this;
        (*this).__link_ = (*(*this).__link_).next;
        return old;
    }
    pub unsafe fn operator_dec_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_list_iterator_int__false_> {
        let this = this.as_ptr() as *mut std___cpp2rust_list_iterator_int__false_;
        (*this).__link_ = (*(*this).__link_).previous;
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
        let other = other.as_ptr() as *const std___cpp2rust_list_iterator_int__false_;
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
impl std___cpp2rust_list_iterator_int__true_ {}
impl IteratorTraits for std___cpp2rust_list_iterator_int__true_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = *const i32;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = BidirectionalIteratorTag;
}
pub unsafe fn operator_eq_6(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_int__false_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_int__false_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_list_iterator_int__false_;
    let b = b.as_ptr() as *const std___cpp2rust_list_iterator_int__false_;
    return ((*a).__link_) == ((*b).__link_);
}
pub unsafe fn operator_ne_7(
    a: LvalueRef<Const<std___cpp2rust_list_iterator_int__false_>>,
    b: LvalueRef<Const<std___cpp2rust_list_iterator_int__false_>>,
) -> bool {
    let a = a.as_ptr() as *const std___cpp2rust_list_iterator_int__false_;
    let b = b.as_ptr() as *const std___cpp2rust_list_iterator_int__false_;
    return ((*a).__link_) != ((*b).__link_);
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
pub struct std_list_int__std_allocator_int__ {
    end_: *mut std___cpp2rust_list_link,
    size_: usize,
    allocator_: CxxAllocator<i32>,
}
impl std_list_int__std_allocator_int__ {
    pub unsafe fn constructor_6(
        this: *mut Self,
        values: ParameterObject<CxxInitializerList<i32>>,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let values = values.as_ptr() as *mut CxxInitializerList<i32>;
        let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
        (&raw mut (*this).end_).write(Box::leak(Box::<std___cpp2rust_list_link>::new(
            <std___cpp2rust_list_link>::default(),
        )) as *mut std___cpp2rust_list_link);
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).allocator_).write(Default::default());
        std_list_int__std_allocator_int__::__reset(LvalueRef::bind(this));
        {
            temporary!(__tmp_3: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
            {
                let __object = this;
                let _position: std___cpp2rust_list_iterator_int__true_ = {
                    let mut __v: std___cpp2rust_list_iterator_int__true_ =
                        ZeroInitialization::zero_init();
                    std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                        &raw mut __v,
                        LvalueRef::bind(temporary!(
                            __tmp_3 =
                                std_list_int__std_allocator_int__::end_22(LvalueRef::bind(this),)
                        )),
                    );
                    __v
                };
                let _first: *const i32 = (*values).begin();
                let _last: *const i32 = (*values).end();
                std_list_int__std_allocator_int__::insert_52_const_int_ptr_0(
                    LvalueRef::bind(__object),
                    _position,
                    _first,
                    _last,
                )
            }
        };
    }
    pub unsafe fn begin_19(this: LvalueRef<Self>) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        return {
            let mut __v: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_int__false_::constructor_2(
                &raw mut __v,
                (*(*this).end_).next,
            );
            __v
        };
    }
    pub unsafe fn end_22(this: LvalueRef<Self>) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        return {
            let mut __v: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_int__false_::constructor_2(&raw mut __v, (*this).end_);
            __v
        };
    }
    pub unsafe fn clear(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        let mut link: *mut std___cpp2rust_list_link = (*(*this).end_).next;
        'loop_: while (link) != ((*this).end_) {
            let mut next: *mut std___cpp2rust_list_link = (*link).next;
            std_list_int__std_allocator_int__::__delete(
                LvalueRef::bind(this),
                derived_ptr!(link, std___cpp2rust_list_node_int_, __base)
                    as *mut std___cpp2rust_list_node_int_,
            );
            link = next;
        }
        std_list_int__std_allocator_int__::__reset(LvalueRef::bind(this));
    }
    unsafe fn __delete(this: LvalueRef<Self>, mut node: *mut std___cpp2rust_list_node_int_) {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        __cpp2rust_delete_3(LvalueRef::bind(&(*this).allocator_), node);
    }
    unsafe fn __reset(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        (*(*this).end_).next = (*this).end_;
        (*(*this).end_).previous = (*this).end_;
        (*this).size_ = 0_usize;
    }
    unsafe fn __link(
        this: LvalueRef<Self>,
        mut next: *mut std___cpp2rust_list_link,
        mut link: *mut std___cpp2rust_list_link,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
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
    pub unsafe fn insert_52_const_int_ptr_0(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_int__true_,
        mut first: *const i32,
        mut last: *const i32,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        let mut before: *mut std___cpp2rust_list_link = (*position.__link_).previous;
        'loop_: while (first) != (last) {
            {
                let __object = this;
                let _link: *mut std___cpp2rust_list_link = base_ptr!(
                    std_list_int__std_allocator_int__::__new_75_const_int_ref(
                        LvalueRef::bind(this),
                        LvalueRef::bind(&(*first)),
                    ),
                    __base
                )
                    as *mut std___cpp2rust_list_link;
                std_list_int__std_allocator_int__::__link(
                    LvalueRef::bind(__object),
                    position.__link_,
                    _link,
                )
            };
            first.prefix_inc();
        }
        return {
            let mut __v: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_int__false_::constructor_2(&raw mut __v, (*before).next);
            __v
        };
    }
    unsafe fn __new_75_const_int_ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<i32>>,
    ) -> *mut std___cpp2rust_list_node_int_ {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        let args = args.as_ptr() as *const i32;
        return __cpp2rust_new_node_1(LvalueRef::bind(&(*this).allocator_), LvalueRef::bind(args));
    }
}
impl Destructible for std_list_int__std_allocator_int__ {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        std_list_int__std_allocator_int__::clear(LvalueRef::bind(this));
        {
            let __p = (*this).end_;
            if !__p.is_null() {
                ::std::mem::drop(Box::from_raw(__p))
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
    object!(v, CxxVector<i32>, |v| Constructor::construct(
        v,
        (100000_usize,)
    ));
    {
        temporary!(__tmp_4: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_5: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_4 = (v).begin());
            temporary!(__tmp_5 = (v).end());
            iota_8(
                ParameterObject::bind(&mut __tmp_4),
                ParameterObject::bind(&mut __tmp_5),
                0,
            )
        }
    };
    object!(it, RandomAccessIterator<i32>, |it| {
        temporary!(__tmp_6: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_8: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_7: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_9: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_6 = (v).begin());
            temporary!(
                __tmp_7,
                Addition::addition(
                    &raw mut __tmp_7,
                    (temporary!(__tmp_8 = (v).begin())).bind_lvalue_const(),
                    (&(1_isize)).bind_lvalue_const()
                )
            );
            temporary!(__tmp_9 = (v).end());
            rotate_9(
                it,
                ParameterObject::bind(&mut __tmp_6),
                ParameterObject::bind(&mut __tmp_7),
                ParameterObject::bind(&mut __tmp_9),
            )
        }
    });
    {
        temporary!(__tmp_11: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        libc::printf(
            c"%d %d %d\n".as_ptr() as *const libc::c_char,
            (match (temporary!(__tmp_11 = (v).begin()) as *const RandomAccessIterator<i32>,) {
                (__tmp_10,) => {
                    let mut __r: isize = 0;
                    Subtraction::subtraction(
                        &raw mut __r,
                        (&mut it).bind_lvalue_const(),
                        (__tmp_10).bind_lvalue_const(),
                    );
                    __r
                }
            }) as i32,
            *(v).element(0_usize),
            *(v).back(),
        )
    };
    {
        temporary!(__tmp_13: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_15: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_14: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_16: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_12: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        MoveAssignable::move_assign(
            (&mut it).bind_lvalue(),
            (temporary!(__tmp_12, {
                temporary!(__tmp_13 = (v).begin());
                temporary!(
                    __tmp_14,
                    Subtraction::subtraction(
                        &raw mut __tmp_14,
                        (temporary!(__tmp_15 = (v).end())).bind_lvalue_const(),
                        (&(3_isize)).bind_lvalue_const()
                    )
                );
                temporary!(__tmp_16 = (v).end());
                rotate_9(
                    &raw mut __tmp_12,
                    ParameterObject::bind(&mut __tmp_13),
                    ParameterObject::bind(&mut __tmp_14),
                    ParameterObject::bind(&mut __tmp_16),
                )
            }))
            .bind_rvalue(),
        )
        .as_ptr()
    };
    {
        temporary!(__tmp_18: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        libc::printf(
            c"%d %d %d\n".as_ptr() as *const libc::c_char,
            (match (temporary!(__tmp_18 = (v).begin()) as *const RandomAccessIterator<i32>,) {
                (__tmp_17,) => {
                    let mut __r: isize = 0;
                    Subtraction::subtraction(
                        &raw mut __r,
                        (&mut it).bind_lvalue_const(),
                        (__tmp_17).bind_lvalue_const(),
                    );
                    __r
                }
            }) as i32,
            *(v).element(0_usize),
            *(v).back(),
        )
    };
    {
        temporary!(__tmp_20: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_21: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_19: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        MoveAssignable::move_assign(
            (&mut it).bind_lvalue(),
            (temporary!(__tmp_19, {
                temporary!(__tmp_20 = (v).begin());
                temporary!(__tmp_21 = (v).end());
                stable_partition_10(
                    &raw mut __tmp_19,
                    ParameterObject::bind(&mut __tmp_20),
                    ParameterObject::bind(&mut __tmp_21),
                    FnPtr::<fn(i32) -> bool>::new(|mut x: i32| -> bool {
                        unsafe {
                            return ((x) % (3)) == (0);
                        }
                    }),
                )
            }))
            .bind_rvalue(),
        )
        .as_ptr()
    };
    {
        temporary!(__tmp_23: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        libc::printf(
            c"%d %d %d\n".as_ptr() as *const libc::c_char,
            (match (temporary!(__tmp_23 = (v).begin()) as *const RandomAccessIterator<i32>,) {
                (__tmp_22,) => {
                    let mut __r: isize = 0;
                    Subtraction::subtraction(
                        &raw mut __r,
                        (&mut it).bind_lvalue_const(),
                        (__tmp_22).bind_lvalue_const(),
                    );
                    __r
                }
            }) as i32,
            *(v).element(1_usize),
            *(v).back(),
        )
    };
    {
        let mut k: i32 = 0;
        'loop_: while (k) <= (7) {
            'for_body: {
                object!(f, std_forward_list_int__std_allocator_int__, |f| {
                    temporary!(__tmp_25: [ i32 ; 7] = ZeroInitialization::zero_init());
                    temporary!(__tmp_24: CxxInitializerList<i32> = ZeroInitialization::zero_init());
                    temporary!(__tmp_26: CxxAllocator<i32> = ZeroInitialization::zero_init());
                    std_forward_list_int__std_allocator_int__::constructor_6(
                        f,
                        ParameterObject::bind(temporary!(
                            __tmp_24 = CxxInitializerList::new(
                                temporary!(__tmp_25 = [1, 2, 3, 4, 5, 6, 7,]) as *const i32,
                                7
                            )
                        )),
                        LvalueRef::bind(temporary!(__tmp_26 = CxxAllocator::zero_init())),
                    )
                });
                let mut m: std___cpp2rust_forward_iterator_int__false_ = {
                    let _first: std___cpp2rust_forward_iterator_int__false_ =
                        std_forward_list_int__std_allocator_int__::begin_22(LvalueRef::bind(
                            &raw mut f,
                        ));
                    let _middle: std___cpp2rust_forward_iterator_int__false_ = next_11(
                        std_forward_list_int__std_allocator_int__::begin_22(LvalueRef::bind(
                            &raw mut f,
                        )),
                        k as isize,
                    );
                    let _last: std___cpp2rust_forward_iterator_int__false_ =
                        std_forward_list_int__std_allocator_int__::end_25(LvalueRef::bind(
                            &raw mut f,
                        ));
                    rotate_12(_first, _middle, _last)
                };
                {
                    let mut __begin2: std___cpp2rust_forward_iterator_int__false_ =
                        std_forward_list_int__std_allocator_int__::begin_22(LvalueRef::bind(
                            &raw mut f,
                        ));
                    let mut __end2: std___cpp2rust_forward_iterator_int__false_ =
                        std_forward_list_int__std_allocator_int__::end_25(LvalueRef::bind(
                            &raw mut f,
                        ));
                    'loop_: while {
                        let _a: *const std___cpp2rust_forward_iterator_int__false_ = &__begin2;
                        operator_ne_5(LvalueRef::bind(_a), LvalueRef::bind(&__end2))
                    } {
                        'for_body: {
                            let mut x: i32 =
                                *((std___cpp2rust_forward_iterator_int__false_::operator_deref(
                                    LvalueRef::bind(&raw const __begin2),
                                ))
                                .as_ptr() as *mut i32);
                            libc::printf(c"%d".as_ptr() as *const libc::c_char, x);
                        }
                        std___cpp2rust_forward_iterator_int__false_::operator_inc_6(
                            LvalueRef::bind(&raw mut __begin2),
                        );
                    }
                }
                libc::printf(
                    c" %d\n".as_ptr() as *const libc::c_char,
                    distance_13(
                        std_forward_list_int__std_allocator_int__::begin_22(LvalueRef::bind(
                            &raw mut f,
                        )),
                        m,
                    ) as i32,
                );
            }
            k.prefix_inc();
        }
    }
    object!(l, std_list_int__std_allocator_int__, |l| {
        temporary!(__tmp_28: [ i32 ; 6] = ZeroInitialization::zero_init());
        temporary!(__tmp_27: CxxInitializerList<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_29: CxxAllocator<i32> = ZeroInitialization::zero_init());
        std_list_int__std_allocator_int__::constructor_6(
            l,
            ParameterObject::bind(temporary!(
                __tmp_27 = CxxInitializerList::new(
                    temporary!(__tmp_28 = [5, 1, 4, 2, 3, 6,]) as *const i32,
                    6
                )
            )),
            LvalueRef::bind(temporary!(__tmp_29 = CxxAllocator::zero_init())),
        )
    });
    let mut calls: i32 = 0;
    let mut p: std___cpp2rust_list_iterator_int__false_ = {
        let _first: std___cpp2rust_list_iterator_int__false_ =
            std_list_int__std_allocator_int__::begin_19(LvalueRef::bind(&raw mut l));
        let _last: std___cpp2rust_list_iterator_int__false_ =
            std_list_int__std_allocator_int__::end_22(LvalueRef::bind(&raw mut l));
        stable_partition_14(
            _first,
            _last,
            lambda!(
                {
                    let calls: *mut i32 = &mut calls;
                },
                |mut x: i32| -> bool {
                    (*calls).prefix_inc();
                    return ((x) % (2)) == (0);
                }
            ),
        )
    };
    {
        let mut __begin1: std___cpp2rust_list_iterator_int__false_ =
            std_list_int__std_allocator_int__::begin_19(LvalueRef::bind(&raw mut l));
        let mut __end1: std___cpp2rust_list_iterator_int__false_ =
            std_list_int__std_allocator_int__::end_22(LvalueRef::bind(&raw mut l));
        'loop_: while {
            let _a: *const std___cpp2rust_list_iterator_int__false_ = &__begin1;
            operator_ne_7(LvalueRef::bind(_a), LvalueRef::bind(&__end1))
        } {
            'for_body: {
                let mut x: i32 = *((std___cpp2rust_list_iterator_int__false_::operator_deref(
                    LvalueRef::bind(&raw const __begin1),
                ))
                .as_ptr() as *mut i32);
                libc::printf(c"%d".as_ptr() as *const libc::c_char, x);
            }
            std___cpp2rust_list_iterator_int__false_::operator_inc_6(LvalueRef::bind(
                &raw mut __begin1,
            ));
        }
    }
    libc::printf(
        c" %d %d\n".as_ptr() as *const libc::c_char,
        *((std___cpp2rust_list_iterator_int__false_::operator_deref(LvalueRef::bind(&raw const p)))
            .as_ptr() as *mut i32),
        calls,
    );
    object!(w, CxxVector<i32>, |w| Constructor::construct(
        w,
        (20000_usize,)
    ));
    {
        let mut i: i32 = 0;
        'loop_: while (i) < (10000) {
            'for_body: {
                (*(w).element(i as usize)) = (2) * (i);
                (*(w).element(((i) + (10000)) as usize)) = ((2) * (i)) + (1);
            }
            i.prefix_inc();
        }
    }
    {
        temporary!(__tmp_30: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_31: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_32: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_30 = (w).begin());
            temporary!(
                __tmp_31,
                Addition::addition(
                    &raw mut __tmp_31,
                    (&mut ((w).begin())).bind_lvalue_const(),
                    (&(10000_isize)).bind_lvalue_const()
                )
            );
            temporary!(__tmp_32 = (w).end());
            inplace_merge_15(
                ParameterObject::bind(&mut __tmp_30),
                ParameterObject::bind(&mut __tmp_31),
                ParameterObject::bind(&mut __tmp_32),
            )
        }
    };
    {
        temporary!(__tmp_33: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_34: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            ({
                temporary!(__tmp_33 = (w).begin());
                temporary!(__tmp_34 = (w).end());
                is_sorted_16(
                    ParameterObject::bind(&mut __tmp_33),
                    ParameterObject::bind(&mut __tmp_34),
                )
            }) as i32,
        )
    };
    0
}
pub unsafe fn advance_by_17(
    it: LvalueRef<std___cpp2rust_forward_iterator_int__false_>,
    mut n: i64,
    mut _a2: InputIteratorTag,
) {
    let it = it.as_ptr() as *mut std___cpp2rust_forward_iterator_int__false_;
    'loop_: while (n) > (0_i64) {
        'for_body: {
            std___cpp2rust_forward_iterator_int__false_::operator_inc_6(LvalueRef::bind(
                &raw mut (*it),
            ));
        }
        n.prefix_dec();
    }
}
pub unsafe fn advance_by_18(
    it: LvalueRef<std___cpp2rust_list_iterator_int__false_>,
    mut n: i64,
    mut _a2: BidirectionalIteratorTag,
) {
    let it = it.as_ptr() as *mut std___cpp2rust_list_iterator_int__false_;
    'loop_: while (n) > (0_i64) {
        'for_body: {
            std___cpp2rust_list_iterator_int__false_::operator_inc_6(LvalueRef::bind(
                &raw mut (*it),
            ));
        }
        n.prefix_dec();
    }
    'loop_: while (n) < (0_i64) {
        'for_body: {
            std___cpp2rust_list_iterator_int__false_::operator_dec_8(LvalueRef::bind(
                &raw mut (*it),
            ));
        }
        n.prefix_inc();
    }
}
pub unsafe fn advance_by_19(
    it: LvalueRef<RandomAccessIterator<i32>>,
    mut n: i64,
    mut _a2: RandomAccessIteratorTag,
) {
    let it = it.as_ptr() as *mut RandomAccessIterator<i32>;
    AdditionAssignment::addition_assignment(
        (it).bind_lvalue(),
        (&(n as isize)).bind_lvalue_const(),
    )
    .as_ptr();
}
pub unsafe fn advance_20(it: LvalueRef<std___cpp2rust_forward_iterator_int__false_>, mut n: i64) {
    let it = it.as_ptr() as *mut std___cpp2rust_forward_iterator_int__false_;
    advance_by_17(LvalueRef::bind(it), n, InputIteratorTag);
}
pub unsafe fn advance_21(it: LvalueRef<RandomAccessIterator<i32>>, mut n: i64) {
    let it = it.as_ptr() as *mut RandomAccessIterator<i32>;
    advance_by_19(LvalueRef::bind(it), n, RandomAccessIteratorTag);
}
pub unsafe fn advance_22(it: LvalueRef<std___cpp2rust_list_iterator_int__false_>, mut n: i64) {
    let it = it.as_ptr() as *mut std___cpp2rust_list_iterator_int__false_;
    advance_by_18(LvalueRef::bind(it), n, BidirectionalIteratorTag);
}
pub unsafe fn distance_between_23(
    mut first: std___cpp2rust_forward_iterator_int__false_,
    mut last: std___cpp2rust_forward_iterator_int__false_,
    mut _a2: InputIteratorTag,
) -> isize {
    let mut n: isize = 0_isize;
    'loop_: while {
        let _a: *const std___cpp2rust_forward_iterator_int__false_ = &first;
        operator_ne_5(LvalueRef::bind(_a), LvalueRef::bind(&last))
    } {
        'for_body: {
            n.prefix_inc();
        }
        std___cpp2rust_forward_iterator_int__false_::operator_inc_6(LvalueRef::bind(
            &raw mut first,
        ));
    }
    return n;
}
pub unsafe fn distance_between_24(
    mut first: std___cpp2rust_list_iterator_int__false_,
    mut last: std___cpp2rust_list_iterator_int__false_,
    mut _a2: InputIteratorTag,
) -> isize {
    let mut n: isize = 0_isize;
    'loop_: while {
        let _a: *const std___cpp2rust_list_iterator_int__false_ = &first;
        operator_ne_7(LvalueRef::bind(_a), LvalueRef::bind(&last))
    } {
        'for_body: {
            n.prefix_inc();
        }
        std___cpp2rust_list_iterator_int__false_::operator_inc_6(LvalueRef::bind(&raw mut first));
    }
    return n;
}
pub unsafe fn distance_between_25(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut _a2: RandomAccessIteratorTag,
) -> isize {
    let first = first.as_ptr() as *mut RandomAccessIterator<i32>;
    let last = last.as_ptr() as *mut RandomAccessIterator<i32>;
    return {
        let mut __r: isize = 0;
        Subtraction::subtraction(
            &raw mut __r,
            (last).bind_lvalue_const(),
            (first).bind_lvalue_const(),
        );
        __r
    };
}
pub unsafe fn distance_26(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) -> isize {
    let first = first.as_ptr() as *mut RandomAccessIterator<i32>;
    let last = last.as_ptr() as *mut RandomAccessIterator<i32>;
    {
        temporary!(__tmp_35: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_36: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        return {
            temporary!(
                __tmp_35,
                Constructor::construct(&raw mut __tmp_35, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_36,
                Constructor::construct(&raw mut __tmp_36, ((last).bind_lvalue_const(),))
            );
            distance_between_25(
                ParameterObject::bind(&mut __tmp_35),
                ParameterObject::bind(&mut __tmp_36),
                RandomAccessIteratorTag,
            )
        };
    };
}
pub unsafe fn distance_13(
    mut first: std___cpp2rust_forward_iterator_int__false_,
    mut last: std___cpp2rust_forward_iterator_int__false_,
) -> isize {
    return distance_between_23(first, last, InputIteratorTag);
}
pub unsafe fn distance_27(
    mut first: std___cpp2rust_list_iterator_int__false_,
    mut last: std___cpp2rust_list_iterator_int__false_,
) -> isize {
    return distance_between_24(first, last, InputIteratorTag);
}
pub unsafe fn next_11(
    mut it: std___cpp2rust_forward_iterator_int__false_,
    mut n: isize,
) -> std___cpp2rust_forward_iterator_int__false_ {
    advance_20(LvalueRef::bind(&mut it), n as i64);
    return it;
}
pub unsafe fn iter_swap_28(
    a: ParameterObject<RandomAccessIterator<i32>>,
    b: ParameterObject<RandomAccessIterator<i32>>,
) {
    let a = a.as_ptr() as *mut RandomAccessIterator<i32>;
    let b = b.as_ptr() as *mut RandomAccessIterator<i32>;
    swap(
        ((Indirection::indirection((a).bind_lvalue_const())).as_ptr() as *mut i32).bind_lvalue(),
        ((Indirection::indirection((b).bind_lvalue_const())).as_ptr() as *mut i32).bind_lvalue(),
    );
}
pub unsafe fn iter_swap_29(
    mut a: std___cpp2rust_forward_iterator_int__false_,
    mut b: std___cpp2rust_forward_iterator_int__false_,
) {
    swap(
        ((std___cpp2rust_forward_iterator_int__false_::operator_deref(LvalueRef::bind(
            &raw const a,
        )))
        .as_ptr() as *mut i32)
            .bind_lvalue(),
        ((std___cpp2rust_forward_iterator_int__false_::operator_deref(LvalueRef::bind(
            &raw const b,
        )))
        .as_ptr() as *mut i32)
            .bind_lvalue(),
    );
}
pub unsafe fn iter_swap_30(
    mut a: std___cpp2rust_list_iterator_int__false_,
    mut b: std___cpp2rust_list_iterator_int__false_,
) {
    swap(
        ((std___cpp2rust_list_iterator_int__false_::operator_deref(LvalueRef::bind(&raw const a)))
            .as_ptr() as *mut i32)
            .bind_lvalue(),
        ((std___cpp2rust_list_iterator_int__false_::operator_deref(LvalueRef::bind(&raw const b)))
            .as_ptr() as *mut i32)
            .bind_lvalue(),
    );
}
pub unsafe fn rotate_9(
    __return: *mut RandomAccessIterator<i32>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    middle: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<i32>;
    let middle = middle.as_ptr() as *mut RandomAccessIterator<i32>;
    let last = last.as_ptr() as *mut RandomAccessIterator<i32>;
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (middle).bind_lvalue_const())
    {
        Constructor::construct(__return, ((last).bind_rvalue(),));
        return;
    }
    if Cpp17EqualityComparable::is_equal((middle).bind_lvalue_const(), (last).bind_lvalue_const()) {
        Constructor::construct(__return, ((first).bind_rvalue(),));
        return;
    }
    object!(write, RandomAccessIterator<i32>, |write| {
        Constructor::construct(write, ((first).bind_lvalue_const(),))
    });
    object!(next_read, RandomAccessIterator<i32>, |next_read| {
        Constructor::construct(next_read, ((first).bind_lvalue_const(),))
    });
    {
        object!(read, RandomAccessIterator<i32>, |read| {
            Constructor::construct(read, ((middle).bind_lvalue_const(),))
        });
        'loop_: while NotEqualComparable::is_not_equal(
            (&mut read).bind_lvalue_const(),
            (last).bind_lvalue_const(),
        ) {
            'for_body: {
                if Cpp17EqualityComparable::is_equal(
                    (&mut write).bind_lvalue_const(),
                    (&mut next_read).bind_lvalue_const(),
                ) {
                    CopyAssignable::copy_assign(
                        (&mut next_read).bind_lvalue(),
                        (&mut read).bind_lvalue_const(),
                    )
                    .as_ptr();
                }
                {
                    temporary!(__tmp_37: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                    temporary!(__tmp_38: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                    {
                        temporary!(
                            __tmp_37,
                            Constructor::construct(
                                &raw mut __tmp_37,
                                ((&mut write).bind_lvalue_const(),)
                            )
                        );
                        temporary!(
                            __tmp_38,
                            Constructor::construct(
                                &raw mut __tmp_38,
                                ((&mut read).bind_lvalue_const(),)
                            )
                        );
                        iter_swap_28(
                            ParameterObject::bind(&mut __tmp_37),
                            ParameterObject::bind(&mut __tmp_38),
                        )
                    }
                };
                PrefixIncrement::prefix_increment((&mut write).bind_lvalue()).as_ptr();
            }
            PrefixIncrement::prefix_increment((&mut read).bind_lvalue()).as_ptr();
        }
    }
    object!(result, RandomAccessIterator<i32>, |result| {
        Constructor::construct(result, ((&mut write).bind_lvalue_const(),))
    });
    'loop_: while NotEqualComparable::is_not_equal(
        (&mut write).bind_lvalue_const(),
        (&mut next_read).bind_lvalue_const(),
    ) {
        object!(next_middle, RandomAccessIterator<i32>, |next_middle| {
            Constructor::construct(next_middle, ((&mut next_read).bind_lvalue_const(),))
        });
        CopyAssignable::copy_assign(
            (&mut next_read).bind_lvalue(),
            (&mut write).bind_lvalue_const(),
        )
        .as_ptr();
        {
            object!(read, RandomAccessIterator<i32>, |read| {
                Constructor::construct(read, ((&next_middle).bind_lvalue_const(),))
            });
            'loop_: while NotEqualComparable::is_not_equal(
                (&mut read).bind_lvalue_const(),
                (last).bind_lvalue_const(),
            ) {
                'for_body: {
                    if Cpp17EqualityComparable::is_equal(
                        (&mut write).bind_lvalue_const(),
                        (&mut next_read).bind_lvalue_const(),
                    ) {
                        CopyAssignable::copy_assign(
                            (&mut next_read).bind_lvalue(),
                            (&mut read).bind_lvalue_const(),
                        )
                        .as_ptr();
                    }
                    {
                        temporary!(__tmp_39: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                        temporary!(__tmp_40: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                        {
                            temporary!(
                                __tmp_39,
                                Constructor::construct(
                                    &raw mut __tmp_39,
                                    ((&mut write).bind_lvalue_const(),)
                                )
                            );
                            temporary!(
                                __tmp_40,
                                Constructor::construct(
                                    &raw mut __tmp_40,
                                    ((&mut read).bind_lvalue_const(),)
                                )
                            );
                            iter_swap_28(
                                ParameterObject::bind(&mut __tmp_39),
                                ParameterObject::bind(&mut __tmp_40),
                            )
                        }
                    };
                    PrefixIncrement::prefix_increment((&mut write).bind_lvalue()).as_ptr();
                }
                PrefixIncrement::prefix_increment((&mut read).bind_lvalue()).as_ptr();
            }
        }
    }
    Constructor::construct(__return, ((&result).bind_lvalue_const(),));
    return;
}
pub unsafe fn rotate_12(
    mut first: std___cpp2rust_forward_iterator_int__false_,
    mut middle: std___cpp2rust_forward_iterator_int__false_,
    mut last: std___cpp2rust_forward_iterator_int__false_,
) -> std___cpp2rust_forward_iterator_int__false_ {
    if {
        let _a: *const std___cpp2rust_forward_iterator_int__false_ = &first;
        operator_eq_4(LvalueRef::bind(_a), LvalueRef::bind(&middle))
    } {
        return last;
    }
    if {
        let _a: *const std___cpp2rust_forward_iterator_int__false_ = &middle;
        operator_eq_4(LvalueRef::bind(_a), LvalueRef::bind(&last))
    } {
        return first;
    }
    let mut write: std___cpp2rust_forward_iterator_int__false_ = first;
    let mut next_read: std___cpp2rust_forward_iterator_int__false_ = first;
    {
        let mut read: std___cpp2rust_forward_iterator_int__false_ = middle;
        'loop_: while {
            let _a: *const std___cpp2rust_forward_iterator_int__false_ = &read;
            operator_ne_5(LvalueRef::bind(_a), LvalueRef::bind(&last))
        } {
            'for_body: {
                if {
                    let _a: *const std___cpp2rust_forward_iterator_int__false_ = &write;
                    operator_eq_4(LvalueRef::bind(_a), LvalueRef::bind(&next_read))
                } {
                    CopyAssignable::copy_assign(
                        (&mut next_read).bind_lvalue(),
                        (&mut read).bind_lvalue_const(),
                    )
                    .as_ptr();
                }
                iter_swap_29(write, read);
                std___cpp2rust_forward_iterator_int__false_::operator_inc_6(LvalueRef::bind(
                    &raw mut write,
                ));
            }
            std___cpp2rust_forward_iterator_int__false_::operator_inc_6(LvalueRef::bind(
                &raw mut read,
            ));
        }
    }
    let result: std___cpp2rust_forward_iterator_int__false_ = write;
    'loop_: while {
        let _a: *const std___cpp2rust_forward_iterator_int__false_ = &write;
        operator_ne_5(LvalueRef::bind(_a), LvalueRef::bind(&next_read))
    } {
        let next_middle: std___cpp2rust_forward_iterator_int__false_ = next_read;
        CopyAssignable::copy_assign(
            (&mut next_read).bind_lvalue(),
            (&mut write).bind_lvalue_const(),
        )
        .as_ptr();
        {
            let mut read: std___cpp2rust_forward_iterator_int__false_ = next_middle;
            'loop_: while {
                let _a: *const std___cpp2rust_forward_iterator_int__false_ = &read;
                operator_ne_5(LvalueRef::bind(_a), LvalueRef::bind(&last))
            } {
                'for_body: {
                    if {
                        let _a: *const std___cpp2rust_forward_iterator_int__false_ = &write;
                        operator_eq_4(LvalueRef::bind(_a), LvalueRef::bind(&next_read))
                    } {
                        CopyAssignable::copy_assign(
                            (&mut next_read).bind_lvalue(),
                            (&mut read).bind_lvalue_const(),
                        )
                        .as_ptr();
                    }
                    iter_swap_29(write, read);
                    std___cpp2rust_forward_iterator_int__false_::operator_inc_6(LvalueRef::bind(
                        &raw mut write,
                    ));
                }
                std___cpp2rust_forward_iterator_int__false_::operator_inc_6(LvalueRef::bind(
                    &raw mut read,
                ));
            }
        }
    }
    return result;
}
pub unsafe fn rotate_31(
    mut first: std___cpp2rust_list_iterator_int__false_,
    mut middle: std___cpp2rust_list_iterator_int__false_,
    mut last: std___cpp2rust_list_iterator_int__false_,
) -> std___cpp2rust_list_iterator_int__false_ {
    if {
        let _a: *const std___cpp2rust_list_iterator_int__false_ = &first;
        operator_eq_6(LvalueRef::bind(_a), LvalueRef::bind(&middle))
    } {
        return last;
    }
    if {
        let _a: *const std___cpp2rust_list_iterator_int__false_ = &middle;
        operator_eq_6(LvalueRef::bind(_a), LvalueRef::bind(&last))
    } {
        return first;
    }
    let mut write: std___cpp2rust_list_iterator_int__false_ = first;
    let mut next_read: std___cpp2rust_list_iterator_int__false_ = first;
    {
        let mut read: std___cpp2rust_list_iterator_int__false_ = middle;
        'loop_: while {
            let _a: *const std___cpp2rust_list_iterator_int__false_ = &read;
            operator_ne_7(LvalueRef::bind(_a), LvalueRef::bind(&last))
        } {
            'for_body: {
                if {
                    let _a: *const std___cpp2rust_list_iterator_int__false_ = &write;
                    operator_eq_6(LvalueRef::bind(_a), LvalueRef::bind(&next_read))
                } {
                    CopyAssignable::copy_assign(
                        (&mut next_read).bind_lvalue(),
                        (&mut read).bind_lvalue_const(),
                    )
                    .as_ptr();
                }
                iter_swap_30(write, read);
                std___cpp2rust_list_iterator_int__false_::operator_inc_6(LvalueRef::bind(
                    &raw mut write,
                ));
            }
            std___cpp2rust_list_iterator_int__false_::operator_inc_6(LvalueRef::bind(
                &raw mut read,
            ));
        }
    }
    let result: std___cpp2rust_list_iterator_int__false_ = write;
    'loop_: while {
        let _a: *const std___cpp2rust_list_iterator_int__false_ = &write;
        operator_ne_7(LvalueRef::bind(_a), LvalueRef::bind(&next_read))
    } {
        let next_middle: std___cpp2rust_list_iterator_int__false_ = next_read;
        CopyAssignable::copy_assign(
            (&mut next_read).bind_lvalue(),
            (&mut write).bind_lvalue_const(),
        )
        .as_ptr();
        {
            let mut read: std___cpp2rust_list_iterator_int__false_ = next_middle;
            'loop_: while {
                let _a: *const std___cpp2rust_list_iterator_int__false_ = &read;
                operator_ne_7(LvalueRef::bind(_a), LvalueRef::bind(&last))
            } {
                'for_body: {
                    if {
                        let _a: *const std___cpp2rust_list_iterator_int__false_ = &write;
                        operator_eq_6(LvalueRef::bind(_a), LvalueRef::bind(&next_read))
                    } {
                        CopyAssignable::copy_assign(
                            (&mut next_read).bind_lvalue(),
                            (&mut read).bind_lvalue_const(),
                        )
                        .as_ptr();
                    }
                    iter_swap_30(write, read);
                    std___cpp2rust_list_iterator_int__false_::operator_inc_6(LvalueRef::bind(
                        &raw mut write,
                    ));
                }
                std___cpp2rust_list_iterator_int__false_::operator_inc_6(LvalueRef::bind(
                    &raw mut read,
                ));
            }
        }
    }
    return result;
}
pub unsafe fn partition_halves_32(
    __return: *mut RandomAccessIterator<i32>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    pred: LvalueRef<FnPtr<fn(i32) -> bool>>,
    mut n: i64,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<i32>;
    let last = last.as_ptr() as *mut RandomAccessIterator<i32>;
    let pred = pred.as_ptr() as *mut FnPtr<fn(i32) -> bool>;
    if (n) == (1_i64) {
        Constructor::construct(
            __return,
            ((if (*pred).call(
                *((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut i32),
            ) {
                last
            } else {
                first
            })
            .bind_lvalue_const(),),
        );
        return;
    }
    object!(middle, RandomAccessIterator<i32>, |middle| {
        Constructor::construct(middle, ((first).bind_lvalue_const(),))
    });
    advance_21(LvalueRef::bind(&mut middle), (n) / (2_i64));
    object!(begin, RandomAccessIterator<i32>, |begin| {
        temporary!(__tmp_41: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_42: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_41,
                Constructor::construct(&raw mut __tmp_41, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_42,
                Constructor::construct(&raw mut __tmp_42, ((&mut middle).bind_lvalue_const(),))
            );
            partition_halves_32(
                begin,
                ParameterObject::bind(&mut __tmp_41),
                ParameterObject::bind(&mut __tmp_42),
                LvalueRef::bind(pred),
                (n) / (2_i64),
            )
        }
    });
    object!(end, RandomAccessIterator<i32>, |end| {
        temporary!(__tmp_43: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_44: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_43,
                Constructor::construct(&raw mut __tmp_43, ((&mut middle).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_44,
                Constructor::construct(&raw mut __tmp_44, ((last).bind_lvalue_const(),))
            );
            partition_halves_32(
                end,
                ParameterObject::bind(&mut __tmp_43),
                ParameterObject::bind(&mut __tmp_44),
                LvalueRef::bind(pred),
                (n) - ((n) / (2_i64)),
            )
        }
    });
    {
        temporary!(__tmp_45: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_46: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_47: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_45,
                Constructor::construct(&raw mut __tmp_45, ((&mut begin).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_46,
                Constructor::construct(&raw mut __tmp_46, ((&mut middle).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_47,
                Constructor::construct(&raw mut __tmp_47, ((&mut end).bind_lvalue_const(),))
            );
            rotate_9(
                __return,
                ParameterObject::bind(&mut __tmp_45),
                ParameterObject::bind(&mut __tmp_46),
                ParameterObject::bind(&mut __tmp_47),
            )
        }
    };
    return;
}
pub unsafe fn partition_halves_33(
    mut first: std___cpp2rust_list_iterator_int__false_,
    mut last: std___cpp2rust_list_iterator_int__false_,
    pred: LvalueRef<FnPtr<fn(i32) -> bool>>,
    mut n: i64,
) -> std___cpp2rust_list_iterator_int__false_ {
    let pred = pred.as_ptr() as *mut FnPtr<fn(i32) -> bool>;
    if (n) == (1_i64) {
        return if (*pred).call(
            *((std___cpp2rust_list_iterator_int__false_::operator_deref(LvalueRef::bind(
                &raw const first,
            )))
            .as_ptr() as *mut i32),
        ) {
            last
        } else {
            first
        };
    }
    let mut middle: std___cpp2rust_list_iterator_int__false_ = first;
    advance_22(LvalueRef::bind(&mut middle), (n) / (2_i64));
    let mut begin: std___cpp2rust_list_iterator_int__false_ =
        partition_halves_33(first, middle, LvalueRef::bind(pred), (n) / (2_i64));
    let mut end: std___cpp2rust_list_iterator_int__false_ =
        partition_halves_33(middle, last, LvalueRef::bind(pred), (n) - ((n) / (2_i64)));
    return rotate_31(begin, middle, end);
}
pub unsafe fn stable_partition_10(
    __return: *mut RandomAccessIterator<i32>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut pred: FnPtr<fn(i32) -> bool>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<i32>;
    let last = last.as_ptr() as *mut RandomAccessIterator<i32>;
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        Constructor::construct(__return, ((first).bind_rvalue(),));
        return;
    }
    {
        temporary!(__tmp_48: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_49: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_50: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_51: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_48,
                Constructor::construct(&raw mut __tmp_48, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_49,
                Constructor::construct(&raw mut __tmp_49, ((last).bind_lvalue_const(),))
            );
            let _n: i64 = ({
                temporary!(
                    __tmp_50,
                    Constructor::construct(&raw mut __tmp_50, ((first).bind_lvalue_const(),))
                );
                temporary!(
                    __tmp_51,
                    Constructor::construct(&raw mut __tmp_51, ((last).bind_lvalue_const(),))
                );
                distance_26(
                    ParameterObject::bind(&mut __tmp_50),
                    ParameterObject::bind(&mut __tmp_51),
                )
            }) as i64;
            partition_halves_32(
                __return,
                ParameterObject::bind(&mut __tmp_48),
                ParameterObject::bind(&mut __tmp_49),
                LvalueRef::bind(&mut pred),
                _n,
            )
        }
    };
    return;
}
pub unsafe fn stable_partition_14(
    mut first: std___cpp2rust_list_iterator_int__false_,
    mut last: std___cpp2rust_list_iterator_int__false_,
    mut pred: FnPtr<fn(i32) -> bool>,
) -> std___cpp2rust_list_iterator_int__false_ {
    if {
        let _a: *const std___cpp2rust_list_iterator_int__false_ = &first;
        operator_eq_6(LvalueRef::bind(_a), LvalueRef::bind(&last))
    } {
        return first;
    }
    return {
        let _first: std___cpp2rust_list_iterator_int__false_ = first;
        let _last: std___cpp2rust_list_iterator_int__false_ = last;
        let _n: i64 = distance_27(first, last) as i64;
        partition_halves_33(_first, _last, LvalueRef::bind(&mut pred), _n)
    };
}
pub unsafe fn is_sorted_until_34(
    __return: *mut RandomAccessIterator<i32>,
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<i32>;
    let last = last.as_ptr() as *mut RandomAccessIterator<i32>;
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (last).bind_lvalue_const()) {
        Constructor::construct(__return, ((last).bind_rvalue(),));
        return;
    }
    object!(next, RandomAccessIterator<i32>, |next| {
        Constructor::construct(next, ((first).bind_lvalue_const(),))
    });
    PrefixIncrement::prefix_increment((&mut next).bind_lvalue()).as_ptr();
    'loop_: while NotEqualComparable::is_not_equal(
        (&mut next).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            if (*((Indirection::indirection((&mut next).bind_lvalue_const())).as_ptr() as *mut i32))
                < (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut i32))
            {
                Constructor::construct(__return, ((&mut next).bind_rvalue(),));
                return;
            }
            CopyAssignable::copy_assign((first).bind_lvalue(), (&mut next).bind_lvalue_const())
                .as_ptr();
        }
        PrefixIncrement::prefix_increment((&mut next).bind_lvalue()).as_ptr();
    }
    Constructor::construct(__return, ((last).bind_rvalue(),));
    return;
}
pub unsafe fn is_sorted_16(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) -> bool {
    let first = first.as_ptr() as *mut RandomAccessIterator<i32>;
    let last = last.as_ptr() as *mut RandomAccessIterator<i32>;
    return {
        temporary!(__tmp_53: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_54: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_52: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        Cpp17EqualityComparable::is_equal(
            (temporary!(__tmp_52, {
                temporary!(
                    __tmp_53,
                    Constructor::construct(&raw mut __tmp_53, ((first).bind_lvalue_const(),))
                );
                temporary!(
                    __tmp_54,
                    Constructor::construct(&raw mut __tmp_54, ((last).bind_lvalue_const(),))
                );
                is_sorted_until_34(
                    &raw mut __tmp_52,
                    ParameterObject::bind(&mut __tmp_53),
                    ParameterObject::bind(&mut __tmp_54),
                )
            }))
            .bind_lvalue_const(),
            (last).bind_lvalue_const(),
        )
    };
}
pub unsafe fn merge_ranges_35(
    first: ParameterObject<RandomAccessIterator<i32>>,
    middle: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut n1: i64,
    mut n2: i64,
    comp: LvalueRef<cpp2rust_library_LessElements>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<i32>;
    let middle = middle.as_ptr() as *mut RandomAccessIterator<i32>;
    let last = last.as_ptr() as *mut RandomAccessIterator<i32>;
    let comp = comp.as_ptr() as *mut cpp2rust_library_LessElements;
    if ((n1) == (0_i64)) || ((n2) == (0_i64)) {
        return;
    }
    if ((n1) + (n2)) == (2_i64) {
        if {
            let _a: *mut i32 = &mut (*((Indirection::indirection((middle).bind_lvalue_const()))
                .as_ptr() as *mut i32));
            let _b: *mut i32 = &mut (*((Indirection::indirection((first).bind_lvalue_const()))
                .as_ptr() as *mut i32));
            cpp2rust_library_LessElements::operator_call_1_int_int(
                LvalueRef::bind(&raw mut (*comp)),
                LvalueRef::bind(_a),
                LvalueRef::bind(_b),
            )
        } {
            {
                temporary!(__tmp_55: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                temporary!(__tmp_56: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                {
                    temporary!(
                        __tmp_55,
                        Constructor::construct(&raw mut __tmp_55, ((first).bind_lvalue_const(),))
                    );
                    temporary!(
                        __tmp_56,
                        Constructor::construct(&raw mut __tmp_56, ((middle).bind_lvalue_const(),))
                    );
                    iter_swap_28(
                        ParameterObject::bind(&mut __tmp_55),
                        ParameterObject::bind(&mut __tmp_56),
                    )
                }
            };
        };
        return;
    }
    object!(cut1, RandomAccessIterator<i32>, |cut1| {
        Constructor::construct(cut1, ((first).bind_lvalue_const(),))
    });
    object!(cut2, RandomAccessIterator<i32>, |cut2| {
        Constructor::construct(cut2, ((middle).bind_lvalue_const(),))
    });
    let mut half1: i64 = 0_i64;
    let mut half2: i64 = 0_i64;
    if (n1) > (n2) {
        half1 = (n1) / (2_i64);
        advance_21(LvalueRef::bind(&mut cut1), half1);
        {
            let mut n: i64 = n2;
            'loop_: while (n) > (0_i64) {
                object!(it, RandomAccessIterator<i32>, |it| Constructor::construct(
                    it,
                    ((&mut cut2).bind_lvalue_const(),)
                ));
                advance_21(LvalueRef::bind(&mut it), (n) / (2_i64));
                if {
                    let _a: *mut i32 =
                        &mut (*((Indirection::indirection((&mut it).bind_lvalue_const())).as_ptr()
                            as *mut i32));
                    let _b: *mut i32 = &mut (*((Indirection::indirection(
                        (&mut cut1).bind_lvalue_const(),
                    ))
                    .as_ptr() as *mut i32));
                    cpp2rust_library_LessElements::operator_call_1_int_int(
                        LvalueRef::bind(&raw mut (*comp)),
                        LvalueRef::bind(_a),
                        LvalueRef::bind(_b),
                    )
                } {
                    half2 += ((n) / (2_i64)) + (1_i64);
                    CopyAssignable::copy_assign(
                        (&mut cut2).bind_lvalue(),
                        (PrefixIncrement::prefix_increment((&mut it).bind_lvalue()).as_ptr())
                            .bind_lvalue_const(),
                    )
                    .as_ptr();
                    n -= ((n) / (2_i64)) + (1_i64);
                } else {
                    n /= 2_i64;
                };
            }
        }
    } else {
        half2 = (n2) / (2_i64);
        advance_21(LvalueRef::bind(&mut cut2), half2);
        {
            let mut n: i64 = n1;
            'loop_: while (n) > (0_i64) {
                object!(it, RandomAccessIterator<i32>, |it| Constructor::construct(
                    it,
                    ((&mut cut1).bind_lvalue_const(),)
                ));
                advance_21(LvalueRef::bind(&mut it), (n) / (2_i64));
                if !({
                    let _a: *mut i32 = &mut (*((Indirection::indirection(
                        (&mut cut2).bind_lvalue_const(),
                    ))
                    .as_ptr() as *mut i32));
                    let _b: *mut i32 =
                        &mut (*((Indirection::indirection((&mut it).bind_lvalue_const())).as_ptr()
                            as *mut i32));
                    cpp2rust_library_LessElements::operator_call_1_int_int(
                        LvalueRef::bind(&raw mut (*comp)),
                        LvalueRef::bind(_a),
                        LvalueRef::bind(_b),
                    )
                }) {
                    half1 += ((n) / (2_i64)) + (1_i64);
                    CopyAssignable::copy_assign(
                        (&mut cut1).bind_lvalue(),
                        (PrefixIncrement::prefix_increment((&mut it).bind_lvalue()).as_ptr())
                            .bind_lvalue_const(),
                    )
                    .as_ptr();
                    n -= ((n) / (2_i64)) + (1_i64);
                } else {
                    n /= 2_i64;
                };
            }
        }
    }
    object!(next, RandomAccessIterator<i32>, |next| {
        temporary!(__tmp_57: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_58: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_59: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_57,
                Constructor::construct(&raw mut __tmp_57, ((&mut cut1).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_58,
                Constructor::construct(&raw mut __tmp_58, ((middle).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_59,
                Constructor::construct(&raw mut __tmp_59, ((&mut cut2).bind_lvalue_const(),))
            );
            rotate_9(
                next,
                ParameterObject::bind(&mut __tmp_57),
                ParameterObject::bind(&mut __tmp_58),
                ParameterObject::bind(&mut __tmp_59),
            )
        }
    });
    {
        temporary!(__tmp_60: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_61: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_62: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_60,
                Constructor::construct(&raw mut __tmp_60, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_61,
                Constructor::construct(&raw mut __tmp_61, ((&mut cut1).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_62,
                Constructor::construct(&raw mut __tmp_62, ((&mut next).bind_lvalue_const(),))
            );
            merge_ranges_35(
                ParameterObject::bind(&mut __tmp_60),
                ParameterObject::bind(&mut __tmp_61),
                ParameterObject::bind(&mut __tmp_62),
                half1,
                half2,
                LvalueRef::bind(comp),
            )
        }
    };
    {
        temporary!(__tmp_63: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_64: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_65: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_63,
                Constructor::construct(&raw mut __tmp_63, ((&mut next).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_64,
                Constructor::construct(&raw mut __tmp_64, ((&mut cut2).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_65,
                Constructor::construct(&raw mut __tmp_65, ((last).bind_lvalue_const(),))
            );
            merge_ranges_35(
                ParameterObject::bind(&mut __tmp_63),
                ParameterObject::bind(&mut __tmp_64),
                ParameterObject::bind(&mut __tmp_65),
                (n1) - (half1),
                (n2) - (half2),
                LvalueRef::bind(comp),
            )
        }
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct cpp2rust_library_LessElements {
    __empty: EmptyObject,
}
impl cpp2rust_library_LessElements {
    pub unsafe fn operator_call_1_int_int(
        this: LvalueRef<Self>,
        a: LvalueRef<i32>,
        b: LvalueRef<i32>,
    ) -> bool {
        let this = this.as_ptr() as *mut cpp2rust_library_LessElements;
        let a = a.as_ptr() as *mut i32;
        let b = b.as_ptr() as *mut i32;
        return (*a) < (*b);
    }
}
pub unsafe fn inplace_merge_15(
    first: ParameterObject<RandomAccessIterator<i32>>,
    middle: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<i32>;
    let middle = middle.as_ptr() as *mut RandomAccessIterator<i32>;
    let last = last.as_ptr() as *mut RandomAccessIterator<i32>;
    let mut comp: cpp2rust_library_LessElements = <cpp2rust_library_LessElements>::default();
    {
        temporary!(__tmp_66: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_67: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_68: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_69: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_70: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_71: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_72: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            temporary!(
                __tmp_66,
                Constructor::construct(&raw mut __tmp_66, ((first).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_67,
                Constructor::construct(&raw mut __tmp_67, ((middle).bind_lvalue_const(),))
            );
            temporary!(
                __tmp_68,
                Constructor::construct(&raw mut __tmp_68, ((last).bind_lvalue_const(),))
            );
            let _n1: i64 = ({
                temporary!(
                    __tmp_69,
                    Constructor::construct(&raw mut __tmp_69, ((first).bind_lvalue_const(),))
                );
                temporary!(
                    __tmp_70,
                    Constructor::construct(&raw mut __tmp_70, ((middle).bind_lvalue_const(),))
                );
                distance_26(
                    ParameterObject::bind(&mut __tmp_69),
                    ParameterObject::bind(&mut __tmp_70),
                )
            }) as i64;
            let _n2: i64 = ({
                temporary!(
                    __tmp_71,
                    Constructor::construct(&raw mut __tmp_71, ((middle).bind_lvalue_const(),))
                );
                temporary!(
                    __tmp_72,
                    Constructor::construct(&raw mut __tmp_72, ((last).bind_lvalue_const(),))
                );
                distance_26(
                    ParameterObject::bind(&mut __tmp_71),
                    ParameterObject::bind(&mut __tmp_72),
                )
            }) as i64;
            merge_ranges_35(
                ParameterObject::bind(&mut __tmp_66),
                ParameterObject::bind(&mut __tmp_67),
                ParameterObject::bind(&mut __tmp_68),
                _n1,
                _n2,
                LvalueRef::bind(&mut comp),
            )
        }
    };
}
pub unsafe fn iota_8(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut value: i32,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<i32>;
    let last = last.as_ptr() as *mut RandomAccessIterator<i32>;
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            (*((Indirection::indirection((first).bind_lvalue_const())).as_ptr() as *mut i32)) =
                value;
            value.prefix_inc();
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
}
pub unsafe fn allocator_allocate_36(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut i32 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<i32>;
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_37(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub unsafe fn allocator_construct_38(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
    {
        let __p: *mut i32 = (object as *mut ::libc::c_void).cast();
        (__p).write(0_i32);
        __p
    };
}
pub unsafe fn allocator_destroy_39(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
}
impl Swappable for std___cpp2rust_forward_iterator_int__false_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std___cpp2rust_forward_iterator_int__false_ {
    type IndirectionResult = LvalueRef<i32>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let a = a.as_ptr() as *const Self;
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr() as *mut i32)),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_forward_iterator_int__false_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_ptr() as *mut Self;
        LvalueRef::bind(
            &mut (*((Self::operator_inc_6(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_forward_iterator_int__false_ {
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Swappable for std___cpp2rust_list_iterator_int__false_ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std___cpp2rust_list_iterator_int__false_ {
    type IndirectionResult = LvalueRef<i32>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let a = a.as_ptr() as *const Self;
        LvalueRef::bind(
            &mut (*((Self::operator_deref(LvalueRef::bind(&raw const (*a)))).as_ptr() as *mut i32)),
        )
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_list_iterator_int__false_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_ptr() as *mut Self;
        LvalueRef::bind(
            &mut (*((Self::operator_inc_6(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_list_iterator_int__false_ {
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std___cpp2rust_forward_iterator_int__false_ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std___cpp2rust_list_iterator_int__false_ {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_forward_iterator_int__false_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_list_iterator_int__false_ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl CopyAssignable for std_forward_list_int__std_allocator_int__ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_forward_list_int__std_allocator_int__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_forward_list_int__std_allocator_int__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_forward_list_int__std_allocator_int__::move_assign is never defined")
    }
}
impl CopyAssignable for std_list_int__std_allocator_int__ {
    unsafe fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_list_int__std_allocator_int__::copy_assign is never defined")
    }
}
impl MoveAssignable for std_list_int__std_allocator_int__ {
    unsafe fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_list_int__std_allocator_int__::move_assign is never defined")
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
