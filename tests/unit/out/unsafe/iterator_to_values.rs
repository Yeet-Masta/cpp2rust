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
    args: RvalueRef<i32>,
) -> *mut std___cpp2rust_list_node_int_ {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
    let args = args.as_ptr() as *mut i32;
    {
        return {
            let __p: *mut std___cpp2rust_list_node_int_ =
                Box::leak(Box::new(<std___cpp2rust_list_node_int_>::zero_init()));
            std___cpp2rust_list_node_int_::constructor_1_1(__p, RvalueRef::bind(args));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub unsafe fn __cpp2rust_delete_1(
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
        let args = args.as_ptr() as *mut i32;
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
impl std_list_int__std_allocator_int__ {
    pub unsafe fn constructor_5_1(
        this: *mut Self,
        mut first: Sq,
        mut last: Sq,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
        (&raw mut (*this).end_).write(Box::leak(Box::<std___cpp2rust_list_link>::new(
            <std___cpp2rust_list_link>::default(),
        )) as *mut std___cpp2rust_list_link);
        (&raw mut (*this).size_).write(0_usize);
        (&raw mut (*this).allocator_).write(Default::default());
        std_list_int__std_allocator_int__::__reset(LvalueRef::bind(this));
        {
            temporary!(__tmp_0: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init());
            {
                let __object = this;
                let _position: std___cpp2rust_list_iterator_int__true_ = {
                    let mut __v: std___cpp2rust_list_iterator_int__true_ =
                        ZeroInitialization::zero_init();
                    std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                        &raw mut __v,
                        LvalueRef::bind(temporary!(
                            __tmp_0 =
                                std_list_int__std_allocator_int__::end_22(LvalueRef::bind(this),)
                        )),
                    );
                    __v
                };
                std_list_int__std_allocator_int__::insert_52_struct_Sq_0(
                    LvalueRef::bind(__object),
                    _position,
                    first,
                    last,
                )
            }
        };
    }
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
    pub unsafe fn end_22(this: LvalueRef<Self>) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        return {
            let mut __v: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_int__false_::constructor_2(&raw mut __v, (*this).end_);
            __v
        };
    }
    pub unsafe fn back_38(this: LvalueRef<Self>) -> LvalueRef<i32> {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        return LvalueRef::bind(
            &mut (*(derived_ptr!(
                (*(*this).end_).previous,
                std___cpp2rust_list_node_int_,
                __base
            ) as *mut std___cpp2rust_list_node_int_))
                .value,
        );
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
        __cpp2rust_delete_1(LvalueRef::bind(&(*this).allocator_), node);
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
    pub unsafe fn insert_52_struct_Sq_0(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_int__true_,
        mut first: Sq,
        mut last: Sq,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        let mut before: *mut std___cpp2rust_list_link = (*position.__link_).previous;
        'loop_: while Sq::operator_ne(LvalueRef::bind(&raw const first), LvalueRef::bind(&last)) {
            {
                temporary!(__tmp_1: i32 = ZeroInitialization::zero_init());
                {
                    let __object = this;
                    let _link: *mut std___cpp2rust_list_link = base_ptr!(
                        {
                            let __object = this;
                            temporary!(
                                __tmp_1 = Sq::operator_deref(LvalueRef::bind(&raw const first),)
                            );
                            std_list_int__std_allocator_int__::__new_75_int(
                                LvalueRef::bind(__object),
                                RvalueRef::bind(&mut __tmp_1),
                            )
                        },
                        __base
                    )
                        as *mut std___cpp2rust_list_link;
                    std_list_int__std_allocator_int__::__link(
                        LvalueRef::bind(__object),
                        position.__link_,
                        _link,
                    )
                }
            };
            Sq::operator_inc_2(LvalueRef::bind(&raw mut first));
        }
        return {
            let mut __v: std___cpp2rust_list_iterator_int__false_ = ZeroInitialization::zero_init();
            std___cpp2rust_list_iterator_int__false_::constructor_2(&raw mut __v, (*before).next);
            __v
        };
    }
    unsafe fn __new_75_int(
        this: LvalueRef<Self>,
        args: RvalueRef<i32>,
    ) -> *mut std___cpp2rust_list_node_int_ {
        let this = this.as_ptr() as *mut std_list_int__std_allocator_int__;
        let args = args.as_ptr() as *mut i32;
        return __cpp2rust_new_node_0(LvalueRef::bind(&(*this).allocator_), RvalueRef::bind(args));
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
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Sq {
    pub i: i32,
}
impl Sq {
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.as_ptr() as *const Sq;
        return ((*this).i) * ((*this).i);
    }
    pub unsafe fn operator_inc_2(this: LvalueRef<Self>) -> LvalueRef<Sq> {
        let this = this.as_ptr() as *mut Sq;
        (*this).i.prefix_inc();
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_3(this: LvalueRef<Self>, mut _a0: i32) -> Sq {
        let this = this.as_ptr() as *mut Sq;
        let mut t: Sq = *this;
        (*this).i.prefix_inc();
        return t;
    }
    pub unsafe fn operator_eq(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<Sq>>) -> bool {
        let this = this.as_ptr() as *const Sq;
        let o = o.as_ptr() as *const Sq;
        return ((*this).i) == ((*o).i);
    }
    pub unsafe fn operator_ne(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<Sq>>) -> bool {
        let this = this.as_ptr() as *const Sq;
        let o = o.as_ptr() as *const Sq;
        return ((*this).i) != ((*o).i);
    }
}
impl IteratorTraits for Sq {
    type DifferenceType = i64;
    type ValueType = i32;
    type Pointer = ();
    type Reference = i32;
    type IteratorCategory = InputIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Ch {
    pub i: i32,
}
impl Ch {
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>, __return: *mut Vec<libc::c_char>) {
        let this = this.as_ptr() as *const Ch;
        __return.write(
            vec!['a' as libc::c_char; ((*this).i as usize) as usize]
                .iter()
                .cloned()
                .chain(std::iter::once(0))
                .collect::<Vec<_>>(),
        );
        return;
    }
    pub unsafe fn operator_inc_2(this: LvalueRef<Self>) -> LvalueRef<Ch> {
        let this = this.as_ptr() as *mut Ch;
        (*this).i.prefix_inc();
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_3(this: LvalueRef<Self>, mut _a0: i32) -> Ch {
        let this = this.as_ptr() as *mut Ch;
        let mut t: Ch = *this;
        (*this).i.prefix_inc();
        return t;
    }
    pub unsafe fn operator_eq(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<Ch>>) -> bool {
        let this = this.as_ptr() as *const Ch;
        let o = o.as_ptr() as *const Ch;
        return ((*this).i) == ((*o).i);
    }
    pub unsafe fn operator_ne(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<Ch>>) -> bool {
        let this = this.as_ptr() as *const Ch;
        let o = o.as_ptr() as *const Ch;
        return ((*this).i) != ((*o).i);
    }
}
impl IteratorTraits for Ch {
    type DifferenceType = i64;
    type ValueType = Vec<libc::c_char>;
    type Pointer = ();
    type Reference = Vec<libc::c_char>;
    type IteratorCategory = InputIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Cc {
    pub i: i32,
}
impl Cc {
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> libc::c_char {
        let this = this.as_ptr() as *const Cc;
        return ((('a' as libc::c_char) as i32) + ((*this).i)) as libc::c_char;
    }
    pub unsafe fn operator_inc_2(this: LvalueRef<Self>) -> LvalueRef<Cc> {
        let this = this.as_ptr() as *mut Cc;
        (*this).i.prefix_inc();
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_3(this: LvalueRef<Self>, mut _a0: i32) -> Cc {
        let this = this.as_ptr() as *mut Cc;
        let mut t: Cc = *this;
        (*this).i.prefix_inc();
        return t;
    }
    pub unsafe fn operator_eq(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<Cc>>) -> bool {
        let this = this.as_ptr() as *const Cc;
        let o = o.as_ptr() as *const Cc;
        return ((*this).i) == ((*o).i);
    }
    pub unsafe fn operator_ne(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<Cc>>) -> bool {
        let this = this.as_ptr() as *const Cc;
        let o = o.as_ptr() as *const Cc;
        return ((*this).i) != ((*o).i);
    }
}
impl IteratorTraits for Cc {
    type DifferenceType = i64;
    type ValueType = libc::c_char;
    type Pointer = ();
    type Reference = libc::c_char;
    type IteratorCategory = InputIteratorTag;
}
pub unsafe fn test_iv1_2() {
    object!(v, CxxVector<i32>, |v| {
        temporary!(__tmp_2: CxxAllocator<i32> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_2 = CxxAllocator::zero_init());
            vector_construct_values_3(v, Sq { i: 1 }, Sq { i: 5 }, LvalueRef::bind(&mut __tmp_2))
        }
    });
    {
        temporary!(__tmp_5: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_4: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_3: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
            {
                let _self_: *mut CxxVector<i32> = &mut v;
                temporary!(
                    __tmp_3,
                    Constructor::construct(
                        &raw mut __tmp_3,
                        ((temporary!(
                            __tmp_4,
                            Addition::addition(
                                &raw mut __tmp_4,
                                (temporary!(__tmp_5 = (v).begin())).bind_lvalue_const(),
                                (&(1_isize)).bind_lvalue_const()
                            )
                        ))
                        .bind_lvalue_const(),)
                    )
                );
                vector_insert_values_4(
                    &raw mut __v,
                    LvalueRef::bind(_self_),
                    ParameterObject::bind(&mut __tmp_3),
                    Sq { i: 7 },
                    Sq { i: 9 },
                )
            };
        }
    };
    {
        let mut __begin1: RandomAccessIterator<i32> = (v).begin();
        let mut __end1: RandomAccessIterator<i32> = (v).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut x: i32 = *((Indirection::indirection((&mut __begin1).bind_lvalue_const()))
                .as_ptr() as *mut i32);
            libc::printf(c"%d ".as_ptr() as *const libc::c_char, x);
        }
    }
    vector_assign_values_5(LvalueRef::bind(&mut v), Sq { i: 2 }, Sq { i: 4 });
    {
        let mut __begin1: RandomAccessIterator<i32> = (v).begin();
        let mut __end1: RandomAccessIterator<i32> = (v).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let mut x: i32 = *((Indirection::indirection((&mut __begin1).bind_lvalue_const()))
                .as_ptr() as *mut i32);
            libc::printf(c"%d ".as_ptr() as *const libc::c_char, x);
        }
    }
    object!(s, CxxVector<Vec<libc::c_char>>, |s| {
        temporary!(__tmp_6: CxxAllocator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_6 = CxxAllocator::zero_init());
            vector_construct_values_6(s, Ch { i: 0 }, Ch { i: 3 }, LvalueRef::bind(&mut __tmp_6))
        }
    });
    {
        temporary!(__tmp_8: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_7: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init();
            {
                let _self_: *mut CxxVector<Vec<libc::c_char>> = &mut s;
                temporary!(
                    __tmp_7,
                    Constructor::construct(
                        &raw mut __tmp_7,
                        ((temporary!(__tmp_8 = (s).end())).bind_lvalue_const(),)
                    )
                );
                vector_insert_values_7(
                    &raw mut __v,
                    LvalueRef::bind(_self_),
                    ParameterObject::bind(&mut __tmp_7),
                    Ch { i: 5 },
                    Ch { i: 6 },
                )
            };
        }
    };
    {
        let mut __begin1: RandomAccessIterator<Vec<libc::c_char>> = (s).begin();
        let mut __end1: RandomAccessIterator<Vec<libc::c_char>> = (s).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let x: *mut Vec<libc::c_char> =
                &mut (*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *mut Vec<libc::c_char>));
            libc::printf(c"[%s]".as_ptr() as *const libc::c_char, (*x).as_ptr());
        }
    }
    object!(l, std_list_int__std_allocator_int__, |l| {
        temporary!(__tmp_9: CxxAllocator<i32> = ZeroInitialization::zero_init());
        std_list_int__std_allocator_int__::constructor_5_1(
            l,
            Sq { i: 1 },
            Sq { i: 3 },
            LvalueRef::bind(temporary!(__tmp_9 = CxxAllocator::zero_init())),
        )
    });
    libc::printf(
        c"%d ".as_ptr() as *const libc::c_char,
        *((std_list_int__std_allocator_int__::back_38(LvalueRef::bind(&raw mut l))).as_ptr()
            as *mut i32),
    );
    object!(t, Vec<libc::c_char>, |t| {
        temporary!(__tmp_10: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_10 = CxxAllocator::zero_init());
            basic_string_construct_8(t, Cc { i: 0 }, Cc { i: 5 }, LvalueRef::bind(&mut __tmp_10))
        }
    });
    basic_string_append_9(LvalueRef::bind(&mut t), Cc { i: 7 }, Cc { i: 9 });
    {
        temporary!(__tmp_12: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_11: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init();
            {
                let _self_: *mut Vec<libc::c_char> = &mut t;
                temporary!(
                    __tmp_11,
                    Constructor::construct(
                        &raw mut __tmp_11,
                        (
                            (temporary!(__tmp_12 = RandomAccessIterator::Vec((t).as_mut_ptr())))
                                .bind_lvalue_const(),
                        )
                    )
                );
                basic_string_insert_10(
                    &raw mut __v,
                    LvalueRef::bind(_self_),
                    ParameterObject::bind(&mut __tmp_11),
                    Cc { i: 20 },
                    Cc { i: 22 },
                )
            };
        }
    };
    libc::printf(c"%s ".as_ptr() as *const libc::c_char, (t).as_ptr());
    basic_string_assign_11(LvalueRef::bind(&mut t), Cc { i: 1 }, Cc { i: 3 });
    libc::printf(c"%s\n".as_ptr() as *const libc::c_char, (t).as_ptr());
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    test_iv1_2();
    return 0;
}
pub unsafe fn iter_swap_12(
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
pub unsafe fn iter_swap_13(
    a: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    b: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
) {
    let a = a.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    let b = b.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    swap(
        ((Indirection::indirection((a).bind_lvalue_const())).as_ptr() as *mut Vec<libc::c_char>)
            .bind_lvalue(),
        ((Indirection::indirection((b).bind_lvalue_const())).as_ptr() as *mut Vec<libc::c_char>)
            .bind_lvalue(),
    );
}
pub unsafe fn rotate_14(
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
                    temporary!(__tmp_13: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                    temporary!(__tmp_14: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                    {
                        temporary!(
                            __tmp_13,
                            Constructor::construct(
                                &raw mut __tmp_13,
                                ((&mut write).bind_lvalue_const(),)
                            )
                        );
                        temporary!(
                            __tmp_14,
                            Constructor::construct(
                                &raw mut __tmp_14,
                                ((&mut read).bind_lvalue_const(),)
                            )
                        );
                        iter_swap_12(
                            ParameterObject::bind(&mut __tmp_13),
                            ParameterObject::bind(&mut __tmp_14),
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
                        temporary!(__tmp_15: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                        temporary!(__tmp_16: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
                        {
                            temporary!(
                                __tmp_15,
                                Constructor::construct(
                                    &raw mut __tmp_15,
                                    ((&mut write).bind_lvalue_const(),)
                                )
                            );
                            temporary!(
                                __tmp_16,
                                Constructor::construct(
                                    &raw mut __tmp_16,
                                    ((&mut read).bind_lvalue_const(),)
                                )
                            );
                            iter_swap_12(
                                ParameterObject::bind(&mut __tmp_15),
                                ParameterObject::bind(&mut __tmp_16),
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
pub unsafe fn rotate_15(
    __return: *mut RandomAccessIterator<Vec<libc::c_char>>,
    first: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    middle: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    last: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
) {
    let first = first.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    let middle = middle.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    let last = last.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    if Cpp17EqualityComparable::is_equal((first).bind_lvalue_const(), (middle).bind_lvalue_const())
    {
        Constructor::construct(__return, ((last).bind_rvalue(),));
        return;
    }
    if Cpp17EqualityComparable::is_equal((middle).bind_lvalue_const(), (last).bind_lvalue_const()) {
        Constructor::construct(__return, ((first).bind_rvalue(),));
        return;
    }
    object!(write, RandomAccessIterator<Vec<libc::c_char>>, |write| {
        Constructor::construct(write, ((first).bind_lvalue_const(),))
    });
    object!(
        next_read,
        RandomAccessIterator<Vec<libc::c_char>>,
        |next_read| Constructor::construct(next_read, ((first).bind_lvalue_const(),))
    );
    {
        object!(read, RandomAccessIterator<Vec<libc::c_char>>, |read| {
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
                    temporary!(__tmp_17: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
                    temporary!(__tmp_18: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
                    {
                        temporary!(
                            __tmp_17,
                            Constructor::construct(
                                &raw mut __tmp_17,
                                ((&mut write).bind_lvalue_const(),)
                            )
                        );
                        temporary!(
                            __tmp_18,
                            Constructor::construct(
                                &raw mut __tmp_18,
                                ((&mut read).bind_lvalue_const(),)
                            )
                        );
                        iter_swap_13(
                            ParameterObject::bind(&mut __tmp_17),
                            ParameterObject::bind(&mut __tmp_18),
                        )
                    }
                };
                PrefixIncrement::prefix_increment((&mut write).bind_lvalue()).as_ptr();
            }
            PrefixIncrement::prefix_increment((&mut read).bind_lvalue()).as_ptr();
        }
    }
    object!(result, RandomAccessIterator<Vec<libc::c_char>>, |result| {
        Constructor::construct(result, ((&mut write).bind_lvalue_const(),))
    });
    'loop_: while NotEqualComparable::is_not_equal(
        (&mut write).bind_lvalue_const(),
        (&mut next_read).bind_lvalue_const(),
    ) {
        object!(
            next_middle,
            RandomAccessIterator<Vec<libc::c_char>>,
            |next_middle| Constructor::construct(
                next_middle,
                ((&mut next_read).bind_lvalue_const(),)
            )
        );
        CopyAssignable::copy_assign(
            (&mut next_read).bind_lvalue(),
            (&mut write).bind_lvalue_const(),
        )
        .as_ptr();
        {
            object!(read, RandomAccessIterator<Vec<libc::c_char>>, |read| {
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
                        temporary!(__tmp_19: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
                        temporary!(__tmp_20: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
                        {
                            temporary!(
                                __tmp_19,
                                Constructor::construct(
                                    &raw mut __tmp_19,
                                    ((&mut write).bind_lvalue_const(),)
                                )
                            );
                            temporary!(
                                __tmp_20,
                                Constructor::construct(
                                    &raw mut __tmp_20,
                                    ((&mut read).bind_lvalue_const(),)
                                )
                            );
                            iter_swap_13(
                                ParameterObject::bind(&mut __tmp_19),
                                ParameterObject::bind(&mut __tmp_20),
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
pub unsafe fn allocator_allocate_16(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut i32 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<i32>;
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_17(
    self_: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut Vec<libc::c_char> {
    let self_ = self_.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    return <CxxAllocator<Vec<libc::c_char>> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_18(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub unsafe fn allocator_max_size_19(
    _a0: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<Vec<libc::c_char>>() as u64) as usize;
}
pub unsafe fn allocator_construct_20(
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
pub unsafe fn allocator_construct_21(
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
pub unsafe fn allocator_destroy_22(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
}
pub unsafe fn allocator_destroy_23(
    _a0: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
    mut object: *mut Vec<libc::c_char>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
    Destructible::destroy(ReferenceBinding::bind_lvalue(object));
}
pub unsafe fn basic_string_construct_8(
    __return: *mut Vec<libc::c_char>,
    mut first: Cc,
    mut last: Cc,
    _a2: LvalueRef<Const<CxxAllocator<libc::c_char>>>,
) {
    let _a2 = _a2.as_ptr() as *const CxxAllocator<libc::c_char>;
    let mut string: Vec<libc::c_char> = vec![0];
    let _dtor_string = DestroyGuard::new(&raw mut string);
    'loop_: while Cc::operator_ne(LvalueRef::bind(&raw const first), LvalueRef::bind(&last)) {
        'for_body: {
            {
                let mut __tmp_21 = { Cc::operator_deref(LvalueRef::bind(&raw const first)) };
                (string).pop();
                (string).push(__tmp_21);
                (string).push(0)
            };
        }
        Cc::operator_inc_2(LvalueRef::bind(&raw mut first));
    }
    __return.write(std::mem::replace(&mut string, vec![0]));
    return;
}
pub unsafe fn basic_string_append_9(
    self_: LvalueRef<Vec<libc::c_char>>,
    mut first: Cc,
    mut last: Cc,
) -> LvalueRef<Vec<libc::c_char>> {
    let self_ = self_.as_ptr() as *mut Vec<libc::c_char>;
    return LvalueRef::bind({
        temporary!(__tmp_23: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_22: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            (*self_).append_chars(
                (*temporary!(__tmp_22, {
                    temporary!(__tmp_23 = CxxAllocator::zero_init());
                    basic_string_construct_8(
                        &raw mut __tmp_22,
                        first,
                        last,
                        LvalueRef::bind(&mut __tmp_23),
                    )
                }))
                .chars(),
            );
            &raw mut (*self_)
        }
    });
}
pub unsafe fn basic_string_assign_11(
    self_: LvalueRef<Vec<libc::c_char>>,
    mut first: Cc,
    mut last: Cc,
) -> LvalueRef<Vec<libc::c_char>> {
    let self_ = self_.as_ptr() as *mut Vec<libc::c_char>;
    return LvalueRef::bind({
        temporary!(__tmp_25: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_24: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            (*self_) = std::mem::replace(
                &mut (*(temporary!(__tmp_24, {
                    temporary!(__tmp_25 = CxxAllocator::zero_init());
                    basic_string_construct_8(
                        &raw mut __tmp_24,
                        first,
                        last,
                        LvalueRef::bind(&mut __tmp_25),
                    )
                }))),
                vec![0],
            );
            &raw mut (*self_)
        }
    });
}
pub unsafe fn basic_string_insert_10(
    __return: *mut RandomAccessIterator<libc::c_char>,
    self_: LvalueRef<Vec<libc::c_char>>,
    position: ParameterObject<RandomAccessIterator<libc::c_char>>,
    mut first: Cc,
    mut last: Cc,
) {
    let position = position.as_ptr() as *mut RandomAccessIterator<libc::c_char>;
    let self_ = self_.as_ptr() as *mut Vec<libc::c_char>;
    let mut pos: usize = {
        temporary!(__tmp_27: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        (match (
            temporary!(__tmp_27 = RandomAccessIterator::Vec((*self_).as_ptr().cast_mut()))
                as *const RandomAccessIterator<libc::c_char>,
        ) {
            (__tmp_26,) => {
                let mut __r: isize = 0;
                Subtraction::subtraction(
                    &raw mut __r,
                    (position).bind_lvalue_const(),
                    (__tmp_26).bind_lvalue_const(),
                );
                __r
            }
        }) as usize
    };
    {
        temporary!(__tmp_29: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_28: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            (*self_).insert_chars(
                pos,
                (*temporary!(__tmp_28, {
                    temporary!(__tmp_29 = CxxAllocator::zero_init());
                    basic_string_construct_8(
                        &raw mut __tmp_28,
                        first,
                        last,
                        LvalueRef::bind(&mut __tmp_29),
                    )
                }))
                .chars(),
            );
        }
    };
    Addition::addition(
        __return,
        (&mut (RandomAccessIterator::Vec((*self_).as_mut_ptr()))).bind_lvalue_const(),
        (&(pos as isize)).bind_lvalue_const(),
    );
    return;
}
pub unsafe fn vector_reserve_range_24(
    _a0: LvalueRef<CxxVector<i32>>,
    _a1: LvalueRef<Const<Sq>>,
    _a2: LvalueRef<Const<Sq>>,
    mut _a3: InputIteratorTag,
) {
    let _a0 = _a0.as_ptr() as *mut CxxVector<i32>;
    let _a1 = _a1.as_ptr() as *const Sq;
    let _a2 = _a2.as_ptr() as *const Sq;
}
pub unsafe fn vector_reserve_range_25(
    _a0: LvalueRef<CxxVector<Vec<libc::c_char>>>,
    _a1: LvalueRef<Const<Ch>>,
    _a2: LvalueRef<Const<Ch>>,
    mut _a3: InputIteratorTag,
) {
    let _a0 = _a0.as_ptr() as *mut CxxVector<Vec<libc::c_char>>;
    let _a1 = _a1.as_ptr() as *const Ch;
    let _a2 = _a2.as_ptr() as *const Ch;
}
pub unsafe fn vector_construct_values_3(
    __return: *mut CxxVector<i32>,
    mut first: Sq,
    mut last: Sq,
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<i32>;
    object!(result, CxxVector<i32>, |result| Constructor::construct(
        result,
        ((allocator).bind_lvalue_const(),)
    ));
    vector_reserve_range_24(
        LvalueRef::bind(&mut result),
        LvalueRef::bind(&first),
        LvalueRef::bind(&last),
        InputIteratorTag,
    );
    'loop_: while Sq::operator_ne(LvalueRef::bind(&raw const first), LvalueRef::bind(&last)) {
        'for_body: {
            &mut *CxxVector::emplace_back(
                (&mut result).bind_lvalue(),
                Sq::operator_deref(LvalueRef::bind(&raw const first)),
            );
        }
        Sq::operator_inc_2(LvalueRef::bind(&raw mut first));
    }
    Constructor::construct(__return, ((&mut result).bind_rvalue(),));
    return;
}
pub unsafe fn vector_construct_values_6(
    __return: *mut CxxVector<Vec<libc::c_char>>,
    mut first: Ch,
    mut last: Ch,
    allocator: LvalueRef<Const<CxxAllocator<Vec<libc::c_char>>>>,
) {
    let allocator = allocator.as_ptr() as *const CxxAllocator<Vec<libc::c_char>>;
    object!(result, CxxVector<Vec<libc::c_char>>, |result| {
        Constructor::construct(result, ((allocator).bind_lvalue_const(),))
    });
    vector_reserve_range_25(
        LvalueRef::bind(&mut result),
        LvalueRef::bind(&first),
        LvalueRef::bind(&last),
        InputIteratorTag,
    );
    'loop_: while Ch::operator_ne(LvalueRef::bind(&raw const first), LvalueRef::bind(&last)) {
        'for_body: {
            {
                temporary!(__tmp_30: Vec<libc::c_char> = ZeroInitialization::zero_init());
                &mut *CxxVector::emplace_back(
                    (&mut result).bind_lvalue(),
                    (<RvalueRef<Vec<libc::c_char>>>::bind(temporary!(
                        __tmp_30,
                        Ch::operator_deref(LvalueRef::bind(&raw const first), &raw mut __tmp_30,)
                    )),),
                )
            };
        }
        Ch::operator_inc_2(LvalueRef::bind(&raw mut first));
    }
    Constructor::construct(__return, ((&mut result).bind_rvalue(),));
    return;
}
pub unsafe fn vector_assign_values_5(
    self_: LvalueRef<CxxVector<i32>>,
    mut first: Sq,
    mut last: Sq,
) {
    let self_ = self_.as_ptr() as *mut CxxVector<i32>;
    CxxVector::clear((self_).bind_lvalue());
    vector_reserve_range_24(
        LvalueRef::bind(self_),
        LvalueRef::bind(&first),
        LvalueRef::bind(&last),
        InputIteratorTag,
    );
    'loop_: while Sq::operator_ne(LvalueRef::bind(&raw const first), LvalueRef::bind(&last)) {
        'for_body: {
            &mut *CxxVector::emplace_back(
                (self_).bind_lvalue(),
                Sq::operator_deref(LvalueRef::bind(&raw const first)),
            );
        }
        Sq::operator_inc_2(LvalueRef::bind(&raw mut first));
    }
}
pub unsafe fn vector_insert_values_4(
    __return: *mut RandomAccessIterator<i32>,
    self_: LvalueRef<CxxVector<i32>>,
    position: ParameterObject<RandomAccessIterator<i32>>,
    mut first: Sq,
    mut last: Sq,
) {
    let position = position.as_ptr() as *mut RandomAccessIterator<i32>;
    let self_ = self_.as_ptr() as *mut CxxVector<i32>;
    let mut index: isize = {
        temporary!(__tmp_32: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        match (temporary!(__tmp_32 = (*self_).begin()) as *const RandomAccessIterator<i32>,) {
            (__tmp_31,) => {
                let mut __r: isize = 0;
                Subtraction::subtraction(
                    &raw mut __r,
                    (position).bind_lvalue_const(),
                    (__tmp_31).bind_lvalue_const(),
                );
                __r
            }
        }
    };
    let mut size: isize = ((*self_).size()) as isize;
    'loop_: while Sq::operator_ne(LvalueRef::bind(&raw const first), LvalueRef::bind(&last)) {
        'for_body: {
            &mut *CxxVector::emplace_back(
                (self_).bind_lvalue(),
                Sq::operator_deref(LvalueRef::bind(&raw const first)),
            );
        }
        Sq::operator_inc_2(LvalueRef::bind(&raw mut first));
    }
    {
        temporary!(__tmp_34: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_33: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_36: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_35: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_37: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<i32> = ZeroInitialization::zero_init();
            {
                temporary!(
                    __tmp_33,
                    Addition::addition(
                        &raw mut __tmp_33,
                        (temporary!(__tmp_34 = (*self_).begin())).bind_lvalue_const(),
                        (&(index)).bind_lvalue_const()
                    )
                );
                temporary!(
                    __tmp_35,
                    Addition::addition(
                        &raw mut __tmp_35,
                        (temporary!(__tmp_36 = (*self_).begin())).bind_lvalue_const(),
                        (&(size)).bind_lvalue_const()
                    )
                );
                temporary!(__tmp_37 = (*self_).end());
                rotate_14(
                    &raw mut __v,
                    ParameterObject::bind(&mut __tmp_33),
                    ParameterObject::bind(&mut __tmp_35),
                    ParameterObject::bind(&mut __tmp_37),
                )
            };
        }
    };
    Addition::addition(
        __return,
        (&mut ((*self_).begin())).bind_lvalue_const(),
        (&(index)).bind_lvalue_const(),
    );
    return;
}
pub unsafe fn vector_insert_values_7(
    __return: *mut RandomAccessIterator<Vec<libc::c_char>>,
    self_: LvalueRef<CxxVector<Vec<libc::c_char>>>,
    position: ParameterObject<RandomAccessIterator<Vec<libc::c_char>>>,
    mut first: Ch,
    mut last: Ch,
) {
    let position = position.as_ptr() as *mut RandomAccessIterator<Vec<libc::c_char>>;
    let self_ = self_.as_ptr() as *mut CxxVector<Vec<libc::c_char>>;
    let mut index: isize = {
        temporary!(__tmp_39: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        match (temporary!(__tmp_39 = (*self_).begin())
            as *const RandomAccessIterator<Vec<libc::c_char>>,)
        {
            (__tmp_38,) => {
                let mut __r: isize = 0;
                Subtraction::subtraction(
                    &raw mut __r,
                    (position).bind_lvalue_const(),
                    (__tmp_38).bind_lvalue_const(),
                );
                __r
            }
        }
    };
    let mut size: isize = ((*self_).size()) as isize;
    'loop_: while Ch::operator_ne(LvalueRef::bind(&raw const first), LvalueRef::bind(&last)) {
        'for_body: {
            {
                temporary!(__tmp_40: Vec<libc::c_char> = ZeroInitialization::zero_init());
                &mut *CxxVector::emplace_back(
                    (self_).bind_lvalue(),
                    (<RvalueRef<Vec<libc::c_char>>>::bind(temporary!(
                        __tmp_40,
                        Ch::operator_deref(LvalueRef::bind(&raw const first), &raw mut __tmp_40,)
                    )),),
                )
            };
        }
        Ch::operator_inc_2(LvalueRef::bind(&raw mut first));
    }
    {
        temporary!(__tmp_42: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_41: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_44: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_43: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        temporary!(__tmp_45: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<Vec<libc::c_char>> = ZeroInitialization::zero_init();
            {
                temporary!(
                    __tmp_41,
                    Addition::addition(
                        &raw mut __tmp_41,
                        (temporary!(__tmp_42 = (*self_).begin())).bind_lvalue_const(),
                        (&(index)).bind_lvalue_const()
                    )
                );
                temporary!(
                    __tmp_43,
                    Addition::addition(
                        &raw mut __tmp_43,
                        (temporary!(__tmp_44 = (*self_).begin())).bind_lvalue_const(),
                        (&(size)).bind_lvalue_const()
                    )
                );
                temporary!(__tmp_45 = (*self_).end());
                rotate_15(
                    &raw mut __v,
                    ParameterObject::bind(&mut __tmp_41),
                    ParameterObject::bind(&mut __tmp_43),
                    ParameterObject::bind(&mut __tmp_45),
                )
            };
        }
    };
    Addition::addition(
        __return,
        (&mut ((*self_).begin())).bind_lvalue_const(),
        (&(index)).bind_lvalue_const(),
    );
    return;
}
impl Swappable for Sq {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for Sq {
    type IndirectionResult = i32;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> i32 {
        let a = a.as_ptr() as *const Self;
        Self::operator_deref(LvalueRef::bind(&raw const (*a)))
    }
}
impl PrefixIncrement<LvalueRef<Self>> for Sq {
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_ptr() as *mut Self;
        LvalueRef::bind(
            &mut (*((Self::operator_inc_2(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>> for Sq {
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_3(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Swappable for Ch {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_ptr() as *mut Self;
        let u = u.as_ptr() as *mut Self;
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for Ch {
    type IndirectionResult = Vec<libc::c_char>;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> Vec<libc::c_char> {
        let a = a.as_ptr() as *const Self;
        {
            let mut __v: Vec<libc::c_char> = ZeroInitialization::zero_init();
            Self::operator_deref(LvalueRef::bind(&raw const (*a)), &raw mut __v);
            __v
        }
    }
}
impl PrefixIncrement<LvalueRef<Self>> for Ch {
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_ptr() as *mut Self;
        LvalueRef::bind(
            &mut (*((Self::operator_inc_2(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>> for Ch {
    type PostfixIncrementResult = Self;
    unsafe fn postfix_increment(__return: *mut Self, a: LvalueRef<Self>) {
        let a = a.as_ptr() as *mut Self;
        __return.write(Self::operator_post_inc_3(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Sq {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Cpp17EqualityComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for Sq {
    type EqualResult = bool;
    unsafe fn equal(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.as_ptr() as *const Self;
        let b = b.as_ptr() as *const Self;
        __return.write(Self::operator_eq(
            LvalueRef::bind(&raw const (*a)),
            LvalueRef::bind(b),
        ));
    }
}
impl NotEqualComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for Sq {
    type NotEqualResult = bool;
    unsafe fn not_equal(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.as_ptr() as *const Self;
        let b = b.as_ptr() as *const Self;
        __return.write(Self::operator_ne(
            LvalueRef::bind(&raw const (*a)),
            LvalueRef::bind(b),
        ));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Ch {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write(*args);
    }
}
impl Cpp17EqualityComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for Ch {
    type EqualResult = bool;
    unsafe fn equal(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.as_ptr() as *const Self;
        let b = b.as_ptr() as *const Self;
        __return.write(Self::operator_eq(
            LvalueRef::bind(&raw const (*a)),
            LvalueRef::bind(b),
        ));
    }
}
impl NotEqualComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for Ch {
    type NotEqualResult = bool;
    unsafe fn not_equal(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.as_ptr() as *const Self;
        let b = b.as_ptr() as *const Self;
        __return.write(Self::operator_ne(
            LvalueRef::bind(&raw const (*a)),
            LvalueRef::bind(b),
        ));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Sq {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
impl Constructor<(RvalueRef<Self>,)> for Ch {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        __return.write(*args);
    }
}
pub struct OrphanRuleMarker;
impl
    Cpp17EmplaceConstructible<
        CxxAllocator<Vec<libc::c_char>>,
        (RvalueRef<Vec<libc::c_char>>,),
        OrphanRuleMarker,
    > for Vec<libc::c_char>
{
    unsafe fn emplace_construct(
        a: LvalueRef<CxxAllocator<Vec<libc::c_char>>>,
        p: *mut Vec<libc::c_char>,
        __args: (RvalueRef<Vec<libc::c_char>>,),
    ) {
        let (args,) = __args;
        let a = a.as_ptr() as *mut CxxAllocator<Vec<libc::c_char>>;
        let args = args.as_ptr() as *mut Vec<libc::c_char>;
        &({
            let __p: *mut Vec<libc::c_char> = (p as *mut ::libc::c_void).cast();
            (__p).write(std::mem::replace(&mut (*args), vec![0]));
            __p
        });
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
