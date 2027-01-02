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
    args: RvalueRef<i32>,
) -> Ptr<std___cpp2rust_list_node_int_> {
    let allocator = allocator.const_cast();
    let args = args.as_pointer();
    {
        return {
            let __p =
                Ptr::alloc(<std___cpp2rust_list_node_int_ as ZeroInitialization>::zero_init());
            std___cpp2rust_list_node_int_::constructor_1_1(
                __p.clone(),
                RvalueRef::bind((args).clone()),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_1(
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
    pub fn constructor_1_1(this: Ptr<Self>, args: RvalueRef<i32>) {
        let args = args.as_pointer();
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
impl std_list_int__std_allocator_int__ {
    pub fn constructor_5_1(
        this: Ptr<Self>,
        mut first: Sq,
        mut last: Sq,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let allocator = allocator.const_cast();
        field!(this, end_).write(Ptr::alloc(<std___cpp2rust_list_link>::default()));
        field!(this, size_).write(0_usize);
        field!(this, allocator_).write(Default::default());
        {
            std_list_int__std_allocator_int__::__reset(LvalueRef::bind(this.clone()))
        };
        {
            temporary!(__tmp_0: Value<std___cpp2rust_list_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                std_list_int__std_allocator_int__::insert_52_struct_Sq_0(
                    LvalueRef::bind(this.clone()),
                    {
                        let __v: Value<std___cpp2rust_list_iterator_int__true_> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std___cpp2rust_list_iterator_int__true_::constructor_3_1(
                            __v.as_pointer(),
                            LvalueRef::bind(temporary!(
                                __tmp_0 = Rc::new(RefCell::new({
                                    std_list_int__std_allocator_int__::end_22(LvalueRef::bind(
                                        this.clone(),
                                    ))
                                }))
                            )),
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                    first,
                    last,
                )
            }
        };
    }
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
    pub fn back_38(this: LvalueRef<Self>) -> LvalueRef<i32> {
        let this = this.as_pointer();
        return LvalueRef::bind(field_ptr!(
            (field!(field!(this, end_).cloned(), previous).cloned()).map_non_null(|__p| {
                __p.derived_ptr::<std___cpp2rust_list_node_int_>(offset_of_field!(
                    std___cpp2rust_list_node_int_,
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
            __cpp2rust_delete_1(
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
    pub fn insert_52_struct_Sq_0(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_list_iterator_int__true_,
        first: Sq,
        last: Sq,
    ) -> std___cpp2rust_list_iterator_int__false_ {
        let this = this.as_pointer();
        let first: Value<Sq> = Rc::new(RefCell::new(first));
        let last: Value<Sq> = Rc::new(RefCell::new(last));
        let mut before: Ptr<std___cpp2rust_list_link> = field!(position.__link_, previous).cloned();
        'loop_: while {
            Sq::operator_ne(
                LvalueRef::bind(first.as_pointer()),
                LvalueRef::bind(last.as_pointer()),
            )
        } {
            {
                temporary!(__tmp_1: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    std_list_int__std_allocator_int__::__link(
                        LvalueRef::bind(this.clone()),
                        (position.__link_).clone(),
                        ({
                            let __object = this.clone();
                            temporary!(
                                __tmp_1 = Rc::new(RefCell::new({
                                    Sq::operator_deref(LvalueRef::bind(first.as_pointer()))
                                }))
                            );
                            std_list_int__std_allocator_int__::__new_75_int(
                                LvalueRef::bind(__object),
                                RvalueRef::bind(__tmp_1.as_pointer()),
                            )
                        })
                        .map_non_null(|__p| field_ptr!(__p, __base)),
                    )
                }
            };
            Sq::operator_inc_2(LvalueRef::bind(first.as_pointer()));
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
    fn __new_75_int(
        this: LvalueRef<Self>,
        args: RvalueRef<i32>,
    ) -> Ptr<std___cpp2rust_list_node_int_> {
        let this = this.as_pointer();
        let args = args.as_pointer();
        return {
            __cpp2rust_new_node_0(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                RvalueRef::bind((args).clone()),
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Sq {
    #[offset(0)]
    pub i: i32,
}
impl Sq {
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return field!(this, i).read() * field!(this, i).read();
    }
    pub fn operator_inc_2(this: LvalueRef<Self>) -> LvalueRef<Sq> {
        let this = this.as_pointer();
        field!(this, i).with_mut(|__v| {
            __v.prefix_inc();
        });
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_3(this: LvalueRef<Self>, mut _a0: i32) -> Sq {
        let this = this.as_pointer();
        let mut t: Sq = *this.upgrade().deref();
        field!(this, i).with_mut(|__v| {
            __v.prefix_inc();
        });
        return t;
    }
    pub fn operator_eq(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<Sq>>) -> bool {
        let this = this.const_cast();
        let o = o.const_cast();
        return { field!(this, i).read() } == { field!(o, i).read() };
    }
    pub fn operator_ne(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<Sq>>) -> bool {
        let this = this.const_cast();
        let o = o.const_cast();
        return { field!(this, i).read() } != { field!(o, i).read() };
    }
}
impl IteratorTraits for Sq {
    type DifferenceType = i64;
    type ValueType = i32;
    type Pointer = ();
    type Reference = i32;
    type IteratorCategory = InputIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Ch {
    #[offset(0)]
    pub i: i32,
}
impl Ch {
    pub fn operator_deref(this: LvalueRef<Const<Self>>, __return: Ptr<Vec<i8>>) {
        let this = this.const_cast();
        __return.write(
            vec!['a' as i8; (field!(this, i).read() as usize) as usize]
                .iter()
                .cloned()
                .chain(std::iter::once(0))
                .collect::<Vec<_>>(),
        );
        return;
    }
    pub fn operator_inc_2(this: LvalueRef<Self>) -> LvalueRef<Ch> {
        let this = this.as_pointer();
        field!(this, i).with_mut(|__v| {
            __v.prefix_inc();
        });
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_3(this: LvalueRef<Self>, mut _a0: i32) -> Ch {
        let this = this.as_pointer();
        let mut t: Ch = *this.upgrade().deref();
        field!(this, i).with_mut(|__v| {
            __v.prefix_inc();
        });
        return t;
    }
    pub fn operator_eq(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<Ch>>) -> bool {
        let this = this.const_cast();
        let o = o.const_cast();
        return { field!(this, i).read() } == { field!(o, i).read() };
    }
    pub fn operator_ne(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<Ch>>) -> bool {
        let this = this.const_cast();
        let o = o.const_cast();
        return { field!(this, i).read() } != { field!(o, i).read() };
    }
}
impl IteratorTraits for Ch {
    type DifferenceType = i64;
    type ValueType = Vec<i8>;
    type Pointer = ();
    type Reference = Vec<i8>;
    type IteratorCategory = InputIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Cc {
    #[offset(0)]
    pub i: i32,
}
impl Cc {
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> i8 {
        let this = this.const_cast();
        return ((('a' as i8) as i32) + field!(this, i).read()) as i8;
    }
    pub fn operator_inc_2(this: LvalueRef<Self>) -> LvalueRef<Cc> {
        let this = this.as_pointer();
        field!(this, i).with_mut(|__v| {
            __v.prefix_inc();
        });
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_3(this: LvalueRef<Self>, mut _a0: i32) -> Cc {
        let this = this.as_pointer();
        let mut t: Cc = *this.upgrade().deref();
        field!(this, i).with_mut(|__v| {
            __v.prefix_inc();
        });
        return t;
    }
    pub fn operator_eq(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<Cc>>) -> bool {
        let this = this.const_cast();
        let o = o.const_cast();
        return { field!(this, i).read() } == { field!(o, i).read() };
    }
    pub fn operator_ne(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<Cc>>) -> bool {
        let this = this.const_cast();
        let o = o.const_cast();
        return { field!(this, i).read() } != { field!(o, i).read() };
    }
}
impl IteratorTraits for Cc {
    type DifferenceType = i64;
    type ValueType = i8;
    type Pointer = ();
    type Reference = i8;
    type IteratorCategory = InputIteratorTag;
}
pub fn test_iv1_2() {
    object!(v, CxxVector<i32>, |v| {
        temporary!(__tmp_2: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_2 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
            vector_construct_values_3(
                v.clone(),
                Sq { i: 1 },
                Sq { i: 5 },
                LvalueRef::bind(__tmp_2.as_pointer()),
            )
        }
    });
    {
        temporary!(__tmp_5: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_4: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<i32>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                temporary!(
                    __tmp_3,
                    Constructor::construct(
                        __tmp_3.as_pointer(),
                        ((temporary!(__tmp_4, {
                            let __n: Value<isize> = Rc::new(RefCell::new(1_isize));
                            Addition::addition(
                                __tmp_4.as_pointer(),
                                (temporary!(
                                    __tmp_5 = Rc::new(RefCell::new((*v.borrow()).begin()))
                                ))
                                .bind_lvalue_const(),
                                __n.as_pointer().bind_lvalue_const(),
                            )
                        }))
                        .bind_lvalue_const(),)
                    )
                );
                vector_insert_values_4(
                    __v.as_pointer(),
                    LvalueRef::bind(v.as_pointer()),
                    ParameterObject::bind(__tmp_3.as_pointer()),
                    Sq { i: 7 },
                    Sq { i: 9 },
                )
            };
        }
    };
    {
        let __begin1: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new((*v.borrow()).begin()));
        let __end1: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new((*v.borrow()).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut x: i32 =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer()
                    .read();
            printf!(b"%d ", x);
        }
    }
    ({ vector_assign_values_5(LvalueRef::bind(v.as_pointer()), Sq { i: 2 }, Sq { i: 4 }) });
    {
        let __begin1: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new((*v.borrow()).begin()));
        let __end1: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new((*v.borrow()).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut x: i32 =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer()
                    .read();
            printf!(b"%d ", x);
        }
    }
    object!(s, CxxVector<Vec<i8>>, |s| {
        temporary!(__tmp_6: Value<CxxAllocator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_6 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
            vector_construct_values_6(
                s.clone(),
                Ch { i: 0 },
                Ch { i: 3 },
                LvalueRef::bind(__tmp_6.as_pointer()),
            )
        }
    });
    {
        temporary!(__tmp_8: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_7: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<Vec<i8>>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                temporary!(
                    __tmp_7,
                    Constructor::construct(
                        __tmp_7.as_pointer(),
                        (
                            (temporary!(__tmp_8 = Rc::new(RefCell::new((*s.borrow()).end()))))
                                .bind_lvalue_const(),
                        )
                    )
                );
                vector_insert_values_7(
                    __v.as_pointer(),
                    LvalueRef::bind(s.as_pointer()),
                    ParameterObject::bind(__tmp_7.as_pointer()),
                    Ch { i: 5 },
                    Ch { i: 6 },
                )
            };
        }
    };
    {
        let __begin1: Value<RandomAccessIterator<Vec<i8>>> =
            Rc::new(RefCell::new((*s.borrow()).begin()));
        let __end1: Value<RandomAccessIterator<Vec<i8>>> =
            Rc::new(RefCell::new((*s.borrow()).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let x: Ptr<Vec<i8>> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            printf!(b"[%s]", x.decay());
        }
    }
    object!(l, std_list_int__std_allocator_int__, |l| {
        temporary!(__tmp_9: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_list_int__std_allocator_int__::constructor_5_1(
            l.clone(),
            Sq { i: 1 },
            Sq { i: 3 },
            LvalueRef::bind(temporary!(
                __tmp_9 = Rc::new(RefCell::new(CxxAllocator::zero_init()))
            )),
        )
    });
    printf!(
        b"%d ",
        ({ std_list_int__std_allocator_int__::back_38(LvalueRef::bind(l.as_pointer()),) })
            .as_pointer()
            .read()
    );
    object!(t, Vec<i8>, |t| {
        temporary!(__tmp_10: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_10 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
            basic_string_construct_8(
                t.clone(),
                Cc { i: 0 },
                Cc { i: 5 },
                LvalueRef::bind(__tmp_10.as_pointer()),
            )
        }
    });
    {
        basic_string_append_9(LvalueRef::bind(t.as_pointer()), Cc { i: 7 }, Cc { i: 9 })
    };
    {
        temporary!(__tmp_12: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_11: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<i8>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                temporary!(
                    __tmp_11,
                    Constructor::construct(
                        __tmp_11.as_pointer(),
                        ((temporary!(
                            __tmp_12 = Rc::new(RefCell::new(RandomAccessIterator::Vec(t.decay())))
                        ))
                        .bind_lvalue_const(),)
                    )
                );
                basic_string_insert_10(
                    __v.as_pointer(),
                    LvalueRef::bind(t.as_pointer()),
                    ParameterObject::bind(__tmp_11.as_pointer()),
                    Cc { i: 20 },
                    Cc { i: 22 },
                )
            };
        }
    };
    printf!(b"%s ", t.decay());
    {
        basic_string_assign_11(LvalueRef::bind(t.as_pointer()), Cc { i: 1 }, Cc { i: 3 })
    };
    printf!(b"%s\n", t.decay());
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        test_iv1_2()
    };
    return 0;
}
pub fn iter_swap_12(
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
pub fn iter_swap_13(
    a: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    b: ParameterObject<RandomAccessIterator<Vec<i8>>>,
) {
    let a = a.as_pointer();
    let b = b.as_pointer();
    swap(
        ((Indirection::indirection(((a).clone()).bind_lvalue_const())).as_pointer()).bind_lvalue(),
        ((Indirection::indirection(((b).clone()).bind_lvalue_const())).as_pointer()).bind_lvalue(),
    );
}
pub fn rotate_14(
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
                    temporary!(__tmp_13: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_14: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        temporary!(
                            __tmp_13,
                            Constructor::construct(
                                __tmp_13.as_pointer(),
                                ((write.as_pointer()).bind_lvalue_const(),)
                            )
                        );
                        temporary!(
                            __tmp_14,
                            Constructor::construct(
                                __tmp_14.as_pointer(),
                                ((read.as_pointer()).bind_lvalue_const(),)
                            )
                        );
                        iter_swap_12(
                            ParameterObject::bind(__tmp_13.as_pointer()),
                            ParameterObject::bind(__tmp_14.as_pointer()),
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
                        temporary!(__tmp_15: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        temporary!(__tmp_16: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        {
                            temporary!(
                                __tmp_15,
                                Constructor::construct(
                                    __tmp_15.as_pointer(),
                                    ((write.as_pointer()).bind_lvalue_const(),)
                                )
                            );
                            temporary!(
                                __tmp_16,
                                Constructor::construct(
                                    __tmp_16.as_pointer(),
                                    ((read.as_pointer()).bind_lvalue_const(),)
                                )
                            );
                            iter_swap_12(
                                ParameterObject::bind(__tmp_15.as_pointer()),
                                ParameterObject::bind(__tmp_16.as_pointer()),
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
pub fn rotate_15(
    __return: Ptr<RandomAccessIterator<Vec<i8>>>,
    first: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    middle: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    last: ParameterObject<RandomAccessIterator<Vec<i8>>>,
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
    object!(write, RandomAccessIterator<Vec<i8>>, |write| {
        Constructor::construct(write.clone(), (((first).clone()).bind_lvalue_const(),))
    });
    object!(next_read, RandomAccessIterator<Vec<i8>>, |next_read| {
        Constructor::construct(next_read.clone(), (((first).clone()).bind_lvalue_const(),))
    });
    {
        object!(read, RandomAccessIterator<Vec<i8>>, |read| {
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
                    temporary!(__tmp_17: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_18: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        temporary!(
                            __tmp_17,
                            Constructor::construct(
                                __tmp_17.as_pointer(),
                                ((write.as_pointer()).bind_lvalue_const(),)
                            )
                        );
                        temporary!(
                            __tmp_18,
                            Constructor::construct(
                                __tmp_18.as_pointer(),
                                ((read.as_pointer()).bind_lvalue_const(),)
                            )
                        );
                        iter_swap_13(
                            ParameterObject::bind(__tmp_17.as_pointer()),
                            ParameterObject::bind(__tmp_18.as_pointer()),
                        )
                    }
                };
                PrefixIncrement::prefix_increment((write.as_pointer()).bind_lvalue()).as_pointer();
            }
            PrefixIncrement::prefix_increment((read.as_pointer()).bind_lvalue()).as_pointer();
        }
    }
    object!(result, RandomAccessIterator<Vec<i8>>, |result| {
        Constructor::construct(result.clone(), ((write.as_pointer()).bind_lvalue_const(),))
    });
    'loop_: while NotEqualComparable::is_not_equal(
        (write.as_pointer()).bind_lvalue_const(),
        (next_read.as_pointer()).bind_lvalue_const(),
    ) {
        object!(next_middle, RandomAccessIterator<Vec<i8>>, |next_middle| {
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
            object!(read, RandomAccessIterator<Vec<i8>>, |read| {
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
                        temporary!(__tmp_19: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        temporary!(__tmp_20: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        {
                            temporary!(
                                __tmp_19,
                                Constructor::construct(
                                    __tmp_19.as_pointer(),
                                    ((write.as_pointer()).bind_lvalue_const(),)
                                )
                            );
                            temporary!(
                                __tmp_20,
                                Constructor::construct(
                                    __tmp_20.as_pointer(),
                                    ((read.as_pointer()).bind_lvalue_const(),)
                                )
                            );
                            iter_swap_13(
                                ParameterObject::bind(__tmp_19.as_pointer()),
                                ParameterObject::bind(__tmp_20.as_pointer()),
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
pub fn allocator_allocate_16(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<i32> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_allocate_17(
    self_: LvalueRef<CxxAllocator<Vec<i8>>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<Vec<i8>> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<Vec<i8>> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_max_size_18(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub fn allocator_max_size_19(_a0: LvalueRef<Const<CxxAllocator<Vec<i8>>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(32usize as u64)
        as usize;
}
pub fn allocator_construct_20(
    _a0: LvalueRef<CxxAllocator<i32>>,
    mut object: Ptr<i32>,
    args: RvalueRef<i32>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<i32>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_construct_21(
    _a0: LvalueRef<CxxAllocator<Vec<i8>>>,
    mut object: Ptr<Vec<i8>>,
    args: RvalueRef<Vec<i8>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Vec<i8>>();
        (__p.clone()).write(args.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        __p
    };
}
pub fn allocator_destroy_22(_a0: LvalueRef<CxxAllocator<i32>>, mut object: Ptr<i32>) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_23(_a0: LvalueRef<CxxAllocator<Vec<i8>>>, mut object: Ptr<Vec<i8>>) {
    let _a0 = _a0.as_pointer();
    Destructible::destroy(ReferenceBinding::bind_lvalue((object).clone()));
}
pub fn basic_string_construct_8(
    __return: Ptr<Vec<i8>>,
    first: Cc,
    last: Cc,
    _a2: LvalueRef<Const<CxxAllocator<i8>>>,
) {
    let _a2 = _a2.const_cast();
    let first: Value<Cc> = Rc::new(RefCell::new(first));
    let last: Value<Cc> = Rc::new(RefCell::new(last));
    let string: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_string = DestroyGuard::new(&string);
    'loop_: while {
        Cc::operator_ne(
            LvalueRef::bind(first.as_pointer()),
            LvalueRef::bind(last.as_pointer()),
        )
    } {
        'for_body: {
            {
                let mut __tmp_21 = { { Cc::operator_deref(LvalueRef::bind(first.as_pointer())) } };
                string.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push(__tmp_21);
                    (*__b0).push(0)
                })
            };
        }
        Cc::operator_inc_2(LvalueRef::bind(first.as_pointer()));
    }
    __return.write((*string.borrow_mut()).take_chars());
    return;
}
pub fn basic_string_append_9(
    self_: LvalueRef<Vec<i8>>,
    mut first: Cc,
    mut last: Cc,
) -> LvalueRef<Vec<i8>> {
    let self_ = self_.as_pointer();
    return LvalueRef::bind({
        temporary!(__tmp_23: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let mut __tmp_22 = {
                {
                    let __v: Value<Vec<i8>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    {
                        temporary!(__tmp_23 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                        basic_string_construct_8(
                            __v.as_pointer(),
                            first,
                            last,
                            LvalueRef::bind(__tmp_23.as_pointer()),
                        )
                    };
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }
            };
            self_.with_mut(|__v: &mut Vec<i8>| __v.append_chars((__tmp_22).chars()));
            (self_).clone()
        }
    });
}
pub fn basic_string_assign_11(
    self_: LvalueRef<Vec<i8>>,
    mut first: Cc,
    mut last: Cc,
) -> LvalueRef<Vec<i8>> {
    let self_ = self_.as_pointer();
    return LvalueRef::bind({
        temporary!(__tmp_25: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_24: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            self_.write(
                (temporary!(__tmp_24, {
                    temporary!(__tmp_25 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                    basic_string_construct_8(
                        __tmp_24.as_pointer(),
                        first,
                        last,
                        LvalueRef::bind(__tmp_25.as_pointer()),
                    )
                }))
                .with_mut(|__v: &mut Vec<i8>| __v.take_chars()),
            );
            (self_).clone()
        }
    });
}
pub fn basic_string_insert_10(
    __return: Ptr<RandomAccessIterator<i8>>,
    self_: LvalueRef<Vec<i8>>,
    position: ParameterObject<RandomAccessIterator<i8>>,
    mut first: Cc,
    mut last: Cc,
) {
    let position = position.as_pointer();
    let self_ = self_.as_pointer();
    let mut pos: usize = {
        temporary!(__tmp_27: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (match (temporary!(
            __tmp_27 = Rc::new(RefCell::new(RandomAccessIterator::Vec(self_.decay())))
        ),)
        {
            (__tmp_26,) => {
                let __r: Value<isize> = Rc::new(RefCell::new(0));
                Subtraction::subtraction(
                    __r.as_pointer(),
                    ((position).clone()).bind_lvalue_const(),
                    ((__tmp_26).clone()).bind_lvalue_const(),
                );
                __r.as_pointer().read()
            }
        }) as usize
    };
    {
        temporary!(__tmp_29: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let mut __tmp_28 = {
                {
                    let __v: Value<Vec<i8>> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    {
                        temporary!(__tmp_29 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                        basic_string_construct_8(
                            __v.as_pointer(),
                            first,
                            last,
                            LvalueRef::bind(__tmp_29.as_pointer()),
                        )
                    };
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }
            };
            self_.with_mut(|__v: &mut Vec<i8>| __v.insert_chars(pos, (__tmp_28).chars()));
        }
    };
    {
        temporary!(__tmp_30: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __n: Value<isize> = Rc::new(RefCell::new(pos as isize));
            Addition::addition(
                __return.clone(),
                (temporary!(
                    __tmp_30 = Rc::new(RefCell::new(RandomAccessIterator::Vec(self_.decay())))
                ))
                .bind_lvalue_const(),
                __n.as_pointer().bind_lvalue_const(),
            )
        }
    };
    return;
}
pub fn vector_reserve_range_24(
    _a0: LvalueRef<CxxVector<i32>>,
    _a1: LvalueRef<Const<Sq>>,
    _a2: LvalueRef<Const<Sq>>,
    _a3: InputIteratorTag,
) {
    let _a0 = _a0.as_pointer();
    let _a1 = _a1.const_cast();
    let _a2 = _a2.const_cast();
    let _a3: Value<InputIteratorTag> = Rc::new(RefCell::new(_a3));
}
pub fn vector_reserve_range_25(
    _a0: LvalueRef<CxxVector<Vec<i8>>>,
    _a1: LvalueRef<Const<Ch>>,
    _a2: LvalueRef<Const<Ch>>,
    _a3: InputIteratorTag,
) {
    let _a0 = _a0.as_pointer();
    let _a1 = _a1.const_cast();
    let _a2 = _a2.const_cast();
    let _a3: Value<InputIteratorTag> = Rc::new(RefCell::new(_a3));
}
pub fn vector_construct_values_3(
    __return: Ptr<CxxVector<i32>>,
    first: Sq,
    last: Sq,
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
) {
    let allocator = allocator.const_cast();
    let first: Value<Sq> = Rc::new(RefCell::new(first));
    let last: Value<Sq> = Rc::new(RefCell::new(last));
    object!(result, CxxVector<i32>, |result| CxxVector::construct(
        result.clone(),
        (((allocator).clone()).bind_lvalue_const(),)
    ));
    {
        vector_reserve_range_24(
            LvalueRef::bind(result.as_pointer()),
            LvalueRef::bind(first.as_pointer()),
            LvalueRef::bind(last.as_pointer()),
            InputIteratorTag,
        )
    };
    'loop_: while {
        Sq::operator_ne(
            LvalueRef::bind(first.as_pointer()),
            LvalueRef::bind(last.as_pointer()),
        )
    } {
        'for_body: {
            CxxVector::emplace_back((result.as_pointer()).bind_lvalue(), {
                Sq::operator_deref(LvalueRef::bind(first.as_pointer()))
            });
        }
        Sq::operator_inc_2(LvalueRef::bind(first.as_pointer()));
    }
    CxxVector::construct(__return.clone(), ((result.as_pointer()).bind_rvalue(),));
    return;
}
pub fn vector_construct_values_6(
    __return: Ptr<CxxVector<Vec<i8>>>,
    first: Ch,
    last: Ch,
    allocator: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
) {
    let allocator = allocator.const_cast();
    let first: Value<Ch> = Rc::new(RefCell::new(first));
    let last: Value<Ch> = Rc::new(RefCell::new(last));
    object!(result, CxxVector<Vec<i8>>, |result| CxxVector::construct(
        result.clone(),
        (((allocator).clone()).bind_lvalue_const(),)
    ));
    {
        vector_reserve_range_25(
            LvalueRef::bind(result.as_pointer()),
            LvalueRef::bind(first.as_pointer()),
            LvalueRef::bind(last.as_pointer()),
            InputIteratorTag,
        )
    };
    'loop_: while {
        Ch::operator_ne(
            LvalueRef::bind(first.as_pointer()),
            LvalueRef::bind(last.as_pointer()),
        )
    } {
        'for_body: {
            {
                temporary!(__tmp_31: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                CxxVector::emplace_back(
                    (result.as_pointer()).bind_lvalue(),
                    (<RvalueRef<Vec<i8>>>::bind(temporary!(
                        __tmp_31,
                        Ch::operator_deref(
                            LvalueRef::bind(first.as_pointer()),
                            __tmp_31.as_pointer(),
                        )
                    )),),
                )
            };
        }
        Ch::operator_inc_2(LvalueRef::bind(first.as_pointer()));
    }
    CxxVector::construct(__return.clone(), ((result.as_pointer()).bind_rvalue(),));
    return;
}
pub fn vector_assign_values_5(self_: LvalueRef<CxxVector<i32>>, first: Sq, last: Sq) {
    let self_ = self_.as_pointer();
    let first: Value<Sq> = Rc::new(RefCell::new(first));
    let last: Value<Sq> = Rc::new(RefCell::new(last));
    CxxVector::clear(((self_).clone()).bind_lvalue());
    {
        vector_reserve_range_24(
            LvalueRef::bind((self_).clone()),
            LvalueRef::bind(first.as_pointer()),
            LvalueRef::bind(last.as_pointer()),
            InputIteratorTag,
        )
    };
    'loop_: while {
        Sq::operator_ne(
            LvalueRef::bind(first.as_pointer()),
            LvalueRef::bind(last.as_pointer()),
        )
    } {
        'for_body: {
            CxxVector::emplace_back(((self_).clone()).bind_lvalue(), {
                Sq::operator_deref(LvalueRef::bind(first.as_pointer()))
            });
        }
        Sq::operator_inc_2(LvalueRef::bind(first.as_pointer()));
    }
}
pub fn vector_insert_values_4(
    __return: Ptr<RandomAccessIterator<i32>>,
    self_: LvalueRef<CxxVector<i32>>,
    position: ParameterObject<RandomAccessIterator<i32>>,
    first: Sq,
    last: Sq,
) {
    let position = position.as_pointer();
    let self_ = self_.as_pointer();
    let first: Value<Sq> = Rc::new(RefCell::new(first));
    let last: Value<Sq> = Rc::new(RefCell::new(last));
    let mut index: isize = {
        temporary!(__tmp_33: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(
            __tmp_33 = Rc::new(RefCell::new((*self_.upgrade().deref()).begin()))
        ),)
        {
            (__tmp_32,) => {
                let __r: Value<isize> = Rc::new(RefCell::new(0));
                Subtraction::subtraction(
                    __r.as_pointer(),
                    ((position).clone()).bind_lvalue_const(),
                    ((__tmp_32).clone()).bind_lvalue_const(),
                );
                __r.as_pointer().read()
            }
        }
    };
    let mut size: isize = ((*self_.upgrade().deref()).size()) as isize;
    'loop_: while {
        Sq::operator_ne(
            LvalueRef::bind(first.as_pointer()),
            LvalueRef::bind(last.as_pointer()),
        )
    } {
        'for_body: {
            CxxVector::emplace_back(((self_).clone()).bind_lvalue(), {
                Sq::operator_deref(LvalueRef::bind(first.as_pointer()))
            });
        }
        Sq::operator_inc_2(LvalueRef::bind(first.as_pointer()));
    }
    {
        temporary!(__tmp_35: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_34: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_37: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_36: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_38: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<i32>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                temporary!(__tmp_34, {
                    let __n: Value<isize> = Rc::new(RefCell::new(index));
                    Addition::addition(
                        __tmp_34.as_pointer(),
                        (temporary!(
                            __tmp_35 = Rc::new(RefCell::new((*self_.upgrade().deref()).begin()))
                        ))
                        .bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                });
                temporary!(__tmp_36, {
                    let __n: Value<isize> = Rc::new(RefCell::new(size));
                    Addition::addition(
                        __tmp_36.as_pointer(),
                        (temporary!(
                            __tmp_37 = Rc::new(RefCell::new((*self_.upgrade().deref()).begin()))
                        ))
                        .bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                });
                temporary!(__tmp_38 = Rc::new(RefCell::new((*self_.upgrade().deref()).end())));
                rotate_14(
                    __v.as_pointer(),
                    ParameterObject::bind(__tmp_34.as_pointer()),
                    ParameterObject::bind(__tmp_36.as_pointer()),
                    ParameterObject::bind(__tmp_38.as_pointer()),
                )
            };
        }
    };
    {
        temporary!(__tmp_39: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __n: Value<isize> = Rc::new(RefCell::new(index));
            Addition::addition(
                __return.clone(),
                (temporary!(__tmp_39 = Rc::new(RefCell::new((*self_.upgrade().deref()).begin()))))
                    .bind_lvalue_const(),
                __n.as_pointer().bind_lvalue_const(),
            )
        }
    };
    return;
}
pub fn vector_insert_values_7(
    __return: Ptr<RandomAccessIterator<Vec<i8>>>,
    self_: LvalueRef<CxxVector<Vec<i8>>>,
    position: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    first: Ch,
    last: Ch,
) {
    let position = position.as_pointer();
    let self_ = self_.as_pointer();
    let first: Value<Ch> = Rc::new(RefCell::new(first));
    let last: Value<Ch> = Rc::new(RefCell::new(last));
    let mut index: isize = {
        temporary!(__tmp_41: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(
            __tmp_41 = Rc::new(RefCell::new((*self_.upgrade().deref()).begin()))
        ),)
        {
            (__tmp_40,) => {
                let __r: Value<isize> = Rc::new(RefCell::new(0));
                Subtraction::subtraction(
                    __r.as_pointer(),
                    ((position).clone()).bind_lvalue_const(),
                    ((__tmp_40).clone()).bind_lvalue_const(),
                );
                __r.as_pointer().read()
            }
        }
    };
    let mut size: isize = ((*self_.upgrade().deref()).size()) as isize;
    'loop_: while {
        Ch::operator_ne(
            LvalueRef::bind(first.as_pointer()),
            LvalueRef::bind(last.as_pointer()),
        )
    } {
        'for_body: {
            {
                temporary!(__tmp_42: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                CxxVector::emplace_back(
                    ((self_).clone()).bind_lvalue(),
                    (<RvalueRef<Vec<i8>>>::bind(temporary!(
                        __tmp_42,
                        Ch::operator_deref(
                            LvalueRef::bind(first.as_pointer()),
                            __tmp_42.as_pointer(),
                        )
                    )),),
                )
            };
        }
        Ch::operator_inc_2(LvalueRef::bind(first.as_pointer()));
    }
    {
        temporary!(__tmp_44: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_43: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_46: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_45: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_47: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<Vec<i8>>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                temporary!(__tmp_43, {
                    let __n: Value<isize> = Rc::new(RefCell::new(index));
                    Addition::addition(
                        __tmp_43.as_pointer(),
                        (temporary!(
                            __tmp_44 = Rc::new(RefCell::new((*self_.upgrade().deref()).begin()))
                        ))
                        .bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                });
                temporary!(__tmp_45, {
                    let __n: Value<isize> = Rc::new(RefCell::new(size));
                    Addition::addition(
                        __tmp_45.as_pointer(),
                        (temporary!(
                            __tmp_46 = Rc::new(RefCell::new((*self_.upgrade().deref()).begin()))
                        ))
                        .bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                });
                temporary!(__tmp_47 = Rc::new(RefCell::new((*self_.upgrade().deref()).end())));
                rotate_15(
                    __v.as_pointer(),
                    ParameterObject::bind(__tmp_43.as_pointer()),
                    ParameterObject::bind(__tmp_45.as_pointer()),
                    ParameterObject::bind(__tmp_47.as_pointer()),
                )
            };
        }
    };
    {
        temporary!(__tmp_48: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __n: Value<isize> = Rc::new(RefCell::new(index));
            Addition::addition(
                __return.clone(),
                (temporary!(__tmp_48 = Rc::new(RefCell::new((*self_.upgrade().deref()).begin()))))
                    .bind_lvalue_const(),
                __n.as_pointer().bind_lvalue_const(),
            )
        }
    };
    return;
}
impl Swappable for Sq {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for Sq {
    type IndirectionResult = i32;
    fn indirection(a: LvalueRef<Const<Self>>) -> i32 {
        let a = a.const_cast();
        { Self::operator_deref(LvalueRef::bind((a).clone())) }
    }
}
impl PrefixIncrement<LvalueRef<Self>> for Sq {
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_2(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>> for Sq {
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write({ Self::operator_post_inc_3(LvalueRef::bind((a).clone()), 0) });
    }
}
impl Swappable for Ch {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for Ch {
    type IndirectionResult = Vec<i8>;
    fn indirection(a: LvalueRef<Const<Self>>) -> Vec<i8> {
        let a = a.const_cast();
        {
            let __v: Value<Vec<i8>> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Self::operator_deref(LvalueRef::bind((a).clone()), __v.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }
    }
}
impl PrefixIncrement<LvalueRef<Self>> for Ch {
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_2(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>> for Ch {
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write({ Self::operator_post_inc_3(LvalueRef::bind((a).clone()), 0) });
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Sq {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Cpp17EqualityComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for Sq {
    type EqualResult = bool;
    fn equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return.write({
            Self::operator_eq(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
        });
    }
}
impl NotEqualComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for Sq {
    type NotEqualResult = bool;
    fn not_equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return.write({
            Self::operator_ne(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
        });
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Ch {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Cpp17EqualityComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for Ch {
    type EqualResult = bool;
    fn equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return.write({
            Self::operator_eq(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
        });
    }
}
impl NotEqualComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>> for Ch {
    type NotEqualResult = bool;
    fn not_equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return.write({
            Self::operator_ne(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
        });
    }
}
impl Constructor<(RvalueRef<Self>,)> for Sq {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for Ch {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
pub struct OrphanRuleMarker;
impl Cpp17EmplaceConstructible<CxxAllocator<Vec<i8>>, (RvalueRef<Vec<i8>>,), OrphanRuleMarker>
    for Vec<i8>
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<Vec<i8>>>,
        p: Ptr<Vec<i8>>,
        __args: (RvalueRef<Vec<i8>>,),
    ) {
        let (args,) = __args;
        let a = a.as_pointer();
        let args = args.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Vec<i8>>();
            (__p.clone()).write(args.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
            __p
        });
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
