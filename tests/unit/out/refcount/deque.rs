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
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__ {
    #[offset(0)]
    #[byte_size(24)]
    base_: std___cpp2rust_deque_iterator_int__false_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__ {
    pub fn constructor_2(this: Ptr<Self>, mut base: std___cpp2rust_deque_iterator_int__false_) {
        field!(this, base_).write((base).clone());
    }
    pub fn base(this: LvalueRef<Const<Self>>) -> std___cpp2rust_deque_iterator_int__false_ {
        let this = this.const_cast();
        return this.with(|__s| __s.base_.clone());
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.const_cast();
        let position: Value<std___cpp2rust_deque_iterator_int__false_> =
            Rc::new(RefCell::new(this.with(|__s| __s.base_.clone())));
        std___cpp2rust_deque_iterator_int__false_::operator_dec_9(LvalueRef::bind(
            position.as_pointer(),
        ));
        return LvalueRef::bind(
            ({
                std___cpp2rust_deque_iterator_int__false_::operator_deref(LvalueRef::bind(
                    position.as_pointer(),
                ))
            })
            .as_pointer(),
        );
    }
    pub fn operator_inc_8(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__> {
        let this = this.as_pointer();
        std___cpp2rust_deque_iterator_int__false_::operator_dec_9(LvalueRef::bind(field_ptr!(
            this, base_
        )));
        return LvalueRef::bind((this).clone());
    }
}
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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char___false__ {
    #[offset(0)]
    #[byte_size(24)]
    base_: std___cpp2rust_deque_iterator_std_basic_string_char___false_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char___false__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char___false__
{
    type DifferenceType = isize;
    type ValueType = Vec<i8>;
    type Pointer = Ptr<Vec<i8>>;
    type Reference = LvalueRef<Vec<i8>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char___true__ {
    #[offset(0)]
    #[byte_size(24)]
    base_: std___cpp2rust_deque_iterator_std_basic_string_char___true_,
}
impl std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char___true__ {}
impl IteratorTraits
    for std_reverse_iterator_std___cpp2rust_deque_iterator_std_basic_string_char___true__
{
    type DifferenceType = isize;
    type ValueType = Vec<i8>;
    type Pointer = Ptr<Vec<i8>>;
    type Reference = LvalueRef<Const<Vec<i8>>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
pub fn operator_ne_0(
    a: LvalueRef<Const<std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__>>,
    b: LvalueRef<Const<std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return {
        temporary!(__tmp_0: Value<std___cpp2rust_deque_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<std___cpp2rust_deque_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_0 = Rc::new(RefCell::new(
                    ({
                        std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__::base(
                            LvalueRef::bind((a).clone()),
                        )
                    })
                ))
            );
            temporary!(
                __tmp_1 = Rc::new(RefCell::new(
                    ({
                        std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__::base(
                            LvalueRef::bind((b).clone()),
                        )
                    })
                ))
            );
            operator_ne_1(
                LvalueRef::bind(__tmp_0.as_pointer()),
                LvalueRef::bind(__tmp_1.as_pointer()),
            )
        })
    };
}
pub fn __invoke_2(f: RvalueRef<FnPtr<fn(i32) -> i32>>, args: RvalueRef<i32>) -> i32 {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        return ({ ({ (*f.upgrade().deref()).clone() }).call((args.read())) });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_3(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: LvalueRef<Const<i32>>,
) -> Ptr<i32> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return Ptr::alloc((args.read()));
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
pub fn __cpp2rust_new_node_5(
    allocator: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    args: LvalueRef<Const<Vec<i8>>>,
) -> Ptr<Vec<i8>> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return Ptr::alloc((*args.upgrade().deref()).clone());
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_6(
    allocator: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    args: Ptr<i8>,
) -> Ptr<Vec<i8>> {
    let allocator = allocator.const_cast();
    {
        return Ptr::alloc({
            let mut __bytes = (args).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_node_7(allocator: LvalueRef<Const<CxxAllocator<Vec<i8>>>>) -> Ptr<Vec<i8>> {
    let allocator = allocator.const_cast();
    {
        return Ptr::alloc(vec![0]);
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_element_8(
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    args: LvalueRef<Const<i32>>,
) -> Ptr<i32> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return ({
            __cpp2rust_new_node_3(
                LvalueRef::bind((allocator).clone()),
                LvalueRef::bind((args).clone()),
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
pub fn __cpp2rust_new_element_10(
    allocator: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    args: LvalueRef<Const<Vec<i8>>>,
) -> Ptr<Vec<i8>> {
    let allocator = allocator.const_cast();
    let args = args.const_cast();
    {
        return ({
            __cpp2rust_new_node_5(
                LvalueRef::bind((allocator).clone()),
                LvalueRef::bind((args).clone()),
            )
        });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_element_11(
    allocator: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    args: Ptr<i8>,
) -> Ptr<Vec<i8>> {
    let allocator = allocator.const_cast();
    {
        return ({ __cpp2rust_new_node_6(LvalueRef::bind((allocator).clone()), (args).clone()) });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_new_element_12(
    allocator: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
) -> Ptr<Vec<i8>> {
    let allocator = allocator.const_cast();
    {
        return ({ __cpp2rust_new_node_7(LvalueRef::bind((allocator).clone())) });
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_delete_13(allocator: LvalueRef<Const<CxxAllocator<i32>>>, mut object: Ptr<i32>) {
    let allocator = allocator.const_cast();
    {
        object.delete();
    }
}
pub fn __cpp2rust_delete_14(
    allocator: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    mut object: Ptr<Vec<i8>>,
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
pub fn __cpp2rust_copied_15(
    __return: Ptr<CxxAllocator<i32>>,
    allocator: LvalueRef<Const<CxxAllocator<i32>>>,
) {
    let allocator = allocator.const_cast();
    {
        __return.write(CxxAllocator::zero_init());
        return;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_same_allocator_16(
    a: LvalueRef<Const<CxxAllocator<i32>>>,
    b: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_takes_memory_17(
    a: LvalueRef<Const<CxxAllocator<i32>>>,
    b: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        return true;
    }
    panic!("ub: non-void function does not return a value")
}
pub fn __cpp2rust_move_allocator_18(
    allocator: LvalueRef<CxxAllocator<i32>>,
    other: LvalueRef<CxxAllocator<i32>>,
) {
    let allocator = allocator.as_pointer();
    let other = other.as_pointer();
    {}
}
pub fn __cpp2rust_equal_19(
    a: LvalueRef<Const<std_deque_int__std_allocator_int__>>,
    b: LvalueRef<Const<std_deque_int__std_allocator_int__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    let i: Value<std___cpp2rust_deque_iterator_int__true_> = Rc::new(RefCell::new(
        ({ std_deque_int__std_allocator_int__::begin_20(LvalueRef::bind((a).clone())) }),
    ));
    let j: Value<std___cpp2rust_deque_iterator_int__true_> = Rc::new(RefCell::new(
        ({ std_deque_int__std_allocator_int__::begin_20(LvalueRef::bind((b).clone())) }),
    ));
    'loop_: while {
        temporary!(__tmp_2: Value<std___cpp2rust_deque_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<std___cpp2rust_deque_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_2 = Rc::new(RefCell::new(
                    ({ std_deque_int__std_allocator_int__::end_23(LvalueRef::bind((a).clone()),) })
                ))
            );
            operator_ne_20(
                LvalueRef::bind(i.as_pointer()),
                LvalueRef::bind(__tmp_2.as_pointer()),
            )
        }) && ({
            temporary!(
                __tmp_3 = Rc::new(RefCell::new(
                    ({ std_deque_int__std_allocator_int__::end_23(LvalueRef::bind((b).clone()),) })
                ))
            );
            operator_ne_20(
                LvalueRef::bind(j.as_pointer()),
                LvalueRef::bind(__tmp_3.as_pointer()),
            )
        })
    } {
        if !((({
            std___cpp2rust_deque_iterator_int__true_::operator_deref(LvalueRef::bind(
                i.as_pointer(),
            ))
        })
        .const_cast()
        .read())
            == (({
                std___cpp2rust_deque_iterator_int__true_::operator_deref(LvalueRef::bind(
                    j.as_pointer(),
                ))
            })
            .const_cast()
            .read()))
        {
            return false;
        }
        std___cpp2rust_deque_iterator_int__true_::operator_inc_7(LvalueRef::bind(i.as_pointer()));
        std___cpp2rust_deque_iterator_int__true_::operator_inc_7(LvalueRef::bind(j.as_pointer()));
    }
    return {
        temporary!(__tmp_4: Value<std___cpp2rust_deque_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_5: Value<std___cpp2rust_deque_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_4 = Rc::new(RefCell::new(
                    ({ std_deque_int__std_allocator_int__::end_23(LvalueRef::bind((a).clone()),) })
                ))
            );
            operator_eq_21(
                LvalueRef::bind(i.as_pointer()),
                LvalueRef::bind(__tmp_4.as_pointer()),
            )
        }) && ({
            temporary!(
                __tmp_5 = Rc::new(RefCell::new(
                    ({ std_deque_int__std_allocator_int__::end_23(LvalueRef::bind((b).clone()),) })
                ))
            );
            operator_eq_21(
                LvalueRef::bind(j.as_pointer()),
                LvalueRef::bind(__tmp_5.as_pointer()),
            )
        })
    };
}
pub fn __cpp2rust_less_22(
    a: LvalueRef<Const<std_deque_int__std_allocator_int__>>,
    b: LvalueRef<Const<std_deque_int__std_allocator_int__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    let i: Value<std___cpp2rust_deque_iterator_int__true_> = Rc::new(RefCell::new(
        ({ std_deque_int__std_allocator_int__::begin_20(LvalueRef::bind((a).clone())) }),
    ));
    let j: Value<std___cpp2rust_deque_iterator_int__true_> = Rc::new(RefCell::new(
        ({ std_deque_int__std_allocator_int__::begin_20(LvalueRef::bind((b).clone())) }),
    ));
    'loop_: while {
        temporary!(__tmp_6: Value<std___cpp2rust_deque_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_7: Value<std___cpp2rust_deque_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_6 = Rc::new(RefCell::new(
                    ({ std_deque_int__std_allocator_int__::end_23(LvalueRef::bind((a).clone()),) })
                ))
            );
            operator_ne_20(
                LvalueRef::bind(i.as_pointer()),
                LvalueRef::bind(__tmp_6.as_pointer()),
            )
        }) && ({
            temporary!(
                __tmp_7 = Rc::new(RefCell::new(
                    ({ std_deque_int__std_allocator_int__::end_23(LvalueRef::bind((b).clone()),) })
                ))
            );
            operator_ne_20(
                LvalueRef::bind(j.as_pointer()),
                LvalueRef::bind(__tmp_7.as_pointer()),
            )
        })
    } {
        if ((({
            std___cpp2rust_deque_iterator_int__true_::operator_deref(LvalueRef::bind(
                i.as_pointer(),
            ))
        })
        .const_cast()
        .read())
            < (({
                std___cpp2rust_deque_iterator_int__true_::operator_deref(LvalueRef::bind(
                    j.as_pointer(),
                ))
            })
            .const_cast()
            .read()))
        {
            return true;
        }
        if ((({
            std___cpp2rust_deque_iterator_int__true_::operator_deref(LvalueRef::bind(
                j.as_pointer(),
            ))
        })
        .const_cast()
        .read())
            < (({
                std___cpp2rust_deque_iterator_int__true_::operator_deref(LvalueRef::bind(
                    i.as_pointer(),
                ))
            })
            .const_cast()
            .read()))
        {
            return false;
        }
        std___cpp2rust_deque_iterator_int__true_::operator_inc_7(LvalueRef::bind(i.as_pointer()));
        std___cpp2rust_deque_iterator_int__true_::operator_inc_7(LvalueRef::bind(j.as_pointer()));
    }
    return {
        temporary!(__tmp_8: Value<std___cpp2rust_deque_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_9: Value<std___cpp2rust_deque_iterator_int__true_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_8 = Rc::new(RefCell::new(
                    ({ std_deque_int__std_allocator_int__::end_23(LvalueRef::bind((a).clone()),) })
                ))
            );
            operator_eq_21(
                LvalueRef::bind(i.as_pointer()),
                LvalueRef::bind(__tmp_8.as_pointer()),
            )
        }) && ({
            temporary!(
                __tmp_9 = Rc::new(RefCell::new(
                    ({ std_deque_int__std_allocator_int__::end_23(LvalueRef::bind((b).clone()),) })
                ))
            );
            operator_ne_20(
                LvalueRef::bind(j.as_pointer()),
                LvalueRef::bind(__tmp_9.as_pointer()),
            )
        })
    };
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
impl std___cpp2rust_deque_iterator_int__false_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        mut slots: Ptr<Ptr<i32>>,
        mut mask: usize,
        mut position: usize,
    ) {
        field!(this, __slots_).write((slots).clone());
        field!(this, __mask_).write(mask);
        field!(this, __position_).write(position);
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.const_cast();
        return LvalueRef::bind(
            (elem!(
                this.with(|__s| __s.__slots_.clone()),
                (this.with(|__s| __s.__position_) & this.with(|__s| __s.__mask_))
            )
            .read()),
        );
    }
    pub fn operator_index(this: LvalueRef<Const<Self>>, mut n: isize) -> LvalueRef<i32> {
        let this = this.const_cast();
        return LvalueRef::bind(
            (elem!(
                this.with(|__s| __s.__slots_.clone()),
                (((this.with(|__s| __s.__position_)).wrapping_add((n as usize)))
                    & this.with(|__s| __s.__mask_))
            )
            .read()),
        );
    }
    pub fn operator_inc_7(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_deque_iterator_int__false_> {
        let this = this.as_pointer();
        field!(this, __position_).with_mut(|__v| {
            __v.prefix_inc();
        });
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_8(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_deque_iterator_int__false_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_deque_iterator_int__false_ = (*this.upgrade().deref()).clone();
        field!(this, __position_).with_mut(|__v| {
            __v.prefix_inc();
        });
        return old;
    }
    pub fn operator_dec_9(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_deque_iterator_int__false_> {
        let this = this.as_pointer();
        field!(this, __position_).with_mut(|__v| {
            __v.prefix_dec();
        });
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_dec_10(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std___cpp2rust_deque_iterator_int__false_ {
        let this = this.as_pointer();
        let mut old: std___cpp2rust_deque_iterator_int__false_ = (*this.upgrade().deref()).clone();
        field!(this, __position_).with_mut(|__v| {
            __v.prefix_dec();
        });
        return old;
    }
    pub fn operator_add_assign(
        this: LvalueRef<Self>,
        mut n: isize,
    ) -> LvalueRef<std___cpp2rust_deque_iterator_int__false_> {
        let this = this.as_pointer();
        field!(this, __position_)
            .write({ (this.with(|__s| __s.__position_)).wrapping_add((n as usize)) });
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_sub_assign(
        this: LvalueRef<Self>,
        mut n: isize,
    ) -> LvalueRef<std___cpp2rust_deque_iterator_int__false_> {
        let this = this.as_pointer();
        field!(this, __position_)
            .write({ (this.with(|__s| __s.__position_)).wrapping_sub((n as usize)) });
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_add(
        this: LvalueRef<Const<Self>>,
        mut n: isize,
    ) -> std___cpp2rust_deque_iterator_int__false_ {
        let this = this.const_cast();
        return {
            let __v: Value<std___cpp2rust_deque_iterator_int__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_deque_iterator_int__false_::constructor_2(
                __v.as_pointer(),
                this.with(|__s| __s.__slots_.clone()),
                this.with(|__s| __s.__mask_),
                (this.with(|__s| __s.__position_)).wrapping_add((n as usize)),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn operator_sub(
        this: LvalueRef<Const<Self>>,
        mut n: isize,
    ) -> std___cpp2rust_deque_iterator_int__false_ {
        let this = this.const_cast();
        return {
            let __v: Value<std___cpp2rust_deque_iterator_int__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_deque_iterator_int__false_::constructor_2(
                __v.as_pointer(),
                this.with(|__s| __s.__slots_.clone()),
                this.with(|__s| __s.__mask_),
                (this.with(|__s| __s.__position_)).wrapping_sub((n as usize)),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
}
impl IteratorTraits for std___cpp2rust_deque_iterator_int__false_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = RandomAccessIteratorTag;
}
impl Default for std___cpp2rust_deque_iterator_int__false_ {
    fn default() -> Self {
        {
            std___cpp2rust_deque_iterator_int__false_ {
                __slots_: Ptr::<Ptr<i32>>::null(),
                __mask_: 0_usize,
                __position_: 0_usize,
            }
        }
    }
}
impl std___cpp2rust_deque_iterator_int__true_ {
    pub fn constructor_3_1(
        this: Ptr<Self>,
        other: LvalueRef<Const<std___cpp2rust_deque_iterator_int__false_>>,
    ) {
        let other = other.const_cast();
        field!(this, __slots_).write(other.with(|__s| __s.__slots_.clone()));
        field!(this, __mask_).write(other.with(|__s| __s.__mask_));
        field!(this, __position_).write(other.with(|__s| __s.__position_));
    }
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
impl std___cpp2rust_deque_iterator_int__true_ {
    pub fn constructor_2(
        this: Ptr<Self>,
        mut slots: Ptr<Ptr<i32>>,
        mut mask: usize,
        mut position: usize,
    ) {
        field!(this, __slots_).write((slots).clone());
        field!(this, __mask_).write(mask);
        field!(this, __position_).write(position);
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            (elem!(
                this.with(|__s| __s.__slots_.clone()),
                (this.with(|__s| __s.__position_) & this.with(|__s| __s.__mask_))
            )
            .read()),
        );
    }
    pub fn operator_inc_7(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_deque_iterator_int__true_> {
        let this = this.as_pointer();
        field!(this, __position_).with_mut(|__v| {
            __v.prefix_inc();
        });
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_add(
        this: LvalueRef<Const<Self>>,
        mut n: isize,
    ) -> std___cpp2rust_deque_iterator_int__true_ {
        let this = this.const_cast();
        return {
            let __v: Value<std___cpp2rust_deque_iterator_int__true_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_deque_iterator_int__true_::constructor_2(
                __v.as_pointer(),
                this.with(|__s| __s.__slots_.clone()),
                this.with(|__s| __s.__mask_),
                (this.with(|__s| __s.__position_)).wrapping_add((n as usize)),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
}
impl IteratorTraits for std___cpp2rust_deque_iterator_int__true_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_deque_iterator_std_basic_string_char___false_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __slots_: Ptr<Ptr<Vec<i8>>>,
    #[offset(8)]
    pub __mask_: usize,
    #[offset(16)]
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_std_basic_string_char___false_ {
    pub fn constructor_2(
        this: Ptr<Self>,
        mut slots: Ptr<Ptr<Vec<i8>>>,
        mut mask: usize,
        mut position: usize,
    ) {
        field!(this, __slots_).write((slots).clone());
        field!(this, __mask_).write(mask);
        field!(this, __position_).write(position);
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Vec<i8>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            (elem!(
                this.with(|__s| __s.__slots_.clone()),
                (this.with(|__s| __s.__position_) & this.with(|__s| __s.__mask_))
            )
            .read()),
        );
    }
    pub fn operator_inc_7(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std___cpp2rust_deque_iterator_std_basic_string_char___false_> {
        let this = this.as_pointer();
        field!(this, __position_).with_mut(|__v| {
            __v.prefix_inc();
        });
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits for std___cpp2rust_deque_iterator_std_basic_string_char___false_ {
    type DifferenceType = isize;
    type ValueType = Vec<i8>;
    type Pointer = Ptr<Vec<i8>>;
    type Reference = LvalueRef<Vec<i8>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std___cpp2rust_deque_iterator_std_basic_string_char___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __slots_: Ptr<Ptr<Vec<i8>>>,
    #[offset(8)]
    pub __mask_: usize,
    #[offset(16)]
    pub __position_: usize,
}
impl std___cpp2rust_deque_iterator_std_basic_string_char___true_ {}
impl IteratorTraits for std___cpp2rust_deque_iterator_std_basic_string_char___true_ {
    type DifferenceType = isize;
    type ValueType = Vec<i8>;
    type Pointer = Ptr<Vec<i8>>;
    type Reference = LvalueRef<Const<Vec<i8>>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
pub fn operator_sub_23(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_int__false_>>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_int__false_>>,
) -> isize {
    let a = a.const_cast();
    let b = b.const_cast();
    return (((a.with(|__s| __s.__position_)).wrapping_sub(b.with(|__s| __s.__position_)))
        as isize);
}
pub fn operator_eq_24(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_int__false_>>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_int__false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__position_) } == { b.with(|__s| __s.__position_) });
}
pub fn operator_eq_21(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_int__true_>>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_int__true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__position_) } == { b.with(|__s| __s.__position_) });
}
pub fn operator_ne_1(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_int__false_>>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_int__false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__position_) } != { b.with(|__s| __s.__position_) });
}
pub fn operator_ne_25(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_std_basic_string_char___false_>>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_std_basic_string_char___false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__position_) } != { b.with(|__s| __s.__position_) });
}
pub fn operator_ne_20(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_int__true_>>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_int__true_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ a.with(|__s| __s.__position_) } != { b.with(|__s| __s.__position_) });
}
pub fn operator_lt_26(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_int__false_>>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_int__false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return (({ operator_sub_23(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) })
        < 0_isize);
}
pub fn operator_gt_27(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_int__false_>>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_int__false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return (({ operator_sub_23(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) })
        > 0_isize);
}
pub fn operator_le_28(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_int__false_>>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_int__false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return (({ operator_sub_23(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) })
        <= 0_isize);
}
pub fn operator_ge_29(
    a: LvalueRef<Const<std___cpp2rust_deque_iterator_int__false_>>,
    b: LvalueRef<Const<std___cpp2rust_deque_iterator_int__false_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return (({ operator_sub_23(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) })
        >= 0_isize);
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
    pub fn constructor_6(
        this: Ptr<Self>,
        values: ParameterObject<CxxInitializerList<i32>>,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let values = values.as_pointer();
        let allocator = allocator.const_cast();
        field!(this, slots_).write(Ptr::<Ptr<i32>>::null());
        field!(this, capacity_).write(0_usize);
        field!(this, first_).write(0_usize);
        field!(this, size_).write(0_usize);
        field!(this, allocator_).write(Default::default());
        ({
            std_deque_int__std_allocator_int__::__append_70_const_int_ptr(
                LvalueRef::bind(this.clone()),
                ({ (*values.upgrade().deref()).begin() }),
                ({ (*values.upgrade().deref()).end() }),
            )
        });
    }
    pub fn constructor_7(
        this: Ptr<Self>,
        other: LvalueRef<Const<std_deque_int__std_allocator_int__>>,
    ) {
        let other = other.const_cast();
        field!(this, slots_).write(Ptr::<Ptr<i32>>::null());
        field!(this, capacity_).write(0_usize);
        field!(this, first_).write(0_usize);
        field!(this, size_).write(0_usize);
        ({
            __cpp2rust_copied_15(
                field_ptr!(this, allocator_),
                LvalueRef::bind(field_ptr!(other, allocator_)),
            )
        });
        ({
            std_deque_int__std_allocator_int__::__append_70_class_std___cpp2rust_deque_iterator_int__true_ ( LvalueRef::bind(this.clone()) , ( { std_deque_int__std_allocator_int__::begin_20 ( LvalueRef::bind((other ).clone()) , ) } ) , ( { std_deque_int__std_allocator_int__::end_23 ( LvalueRef::bind((other ).clone()) , ) } ) , )
        });
    }
    pub fn begin_19(this: LvalueRef<Self>) -> std___cpp2rust_deque_iterator_int__false_ {
        let this = this.as_pointer();
        return ({
            std_deque_int__std_allocator_int__::__iterator(LvalueRef::bind(this.clone()), 0_usize)
        });
    }
    pub fn begin_20(this: LvalueRef<Const<Self>>) -> std___cpp2rust_deque_iterator_int__true_ {
        let this = this.const_cast();
        return ({
            std_deque_int__std_allocator_int__::__const_iterator(
                LvalueRef::bind(this.clone()),
                0_usize,
            )
        });
    }
    pub fn end_22(this: LvalueRef<Self>) -> std___cpp2rust_deque_iterator_int__false_ {
        let this = this.as_pointer();
        return ({
            std_deque_int__std_allocator_int__::__iterator(
                LvalueRef::bind(this.clone()),
                this.with(|__s| __s.size_),
            )
        });
    }
    pub fn end_23(this: LvalueRef<Const<Self>>) -> std___cpp2rust_deque_iterator_int__true_ {
        let this = this.const_cast();
        return ({
            std_deque_int__std_allocator_int__::__const_iterator(
                LvalueRef::bind(this.clone()),
                this.with(|__s| __s.size_),
            )
        });
    }
    pub fn rbegin_25(
        this: LvalueRef<Self>,
    ) -> std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__ {
        let this = this.as_pointer();
        return {
            let __v: Value<std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__::constructor_2(
                __v.as_pointer(),
                ({ std_deque_int__std_allocator_int__::end_22(LvalueRef::bind(this.clone())) }),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn rend_28(
        this: LvalueRef<Self>,
    ) -> std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__ {
        let this = this.as_pointer();
        return {
            let __v: Value<std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__::constructor_2(
                __v.as_pointer(),
                ({ std_deque_int__std_allocator_int__::begin_19(LvalueRef::bind(this.clone())) }),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return this.with(|__s| __s.size_);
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
    pub fn push_back_45(this: LvalueRef<Self>, value: LvalueRef<Const<i32>>) {
        let this = this.as_pointer();
        let value = value.const_cast();
        ({
            std_deque_int__std_allocator_int__::__link_back(
                LvalueRef::bind(this.clone()),
                ({
                    std_deque_int__std_allocator_int__::__new_63_const_int_ref(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((value).clone()),
                    )
                }),
            )
        });
    }
    pub fn push_back_46(this: LvalueRef<Self>, value: RvalueRef<i32>) {
        let this = this.as_pointer();
        let value = value.as_pointer();
        ({
            std_deque_int__std_allocator_int__::__link_back(
                LvalueRef::bind(this.clone()),
                ({
                    std_deque_int__std_allocator_int__::__new_63_int(
                        LvalueRef::bind(this.clone()),
                        RvalueRef::bind((value).clone()),
                    )
                }),
            )
        });
    }
    pub fn push_front_49(this: LvalueRef<Self>, value: RvalueRef<i32>) {
        let this = this.as_pointer();
        let value = value.as_pointer();
        ({
            std_deque_int__std_allocator_int__::__link_front(
                LvalueRef::bind(this.clone()),
                ({
                    std_deque_int__std_allocator_int__::__new_63_int(
                        LvalueRef::bind(this.clone()),
                        RvalueRef::bind((value).clone()),
                    )
                }),
            )
        });
    }
    pub fn pop_back(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, size_).with_mut(|__v| {
            __v.prefix_dec();
        });
        ({
            std_deque_int__std_allocator_int__::__delete(
                LvalueRef::bind(this.clone()),
                (elem!(
                    this.with(|__s| __s.slots_.clone()),
                    (((this.with(|__s| __s.first_)).wrapping_add(this.with(|__s| __s.size_)))
                        & ((this.with(|__s| __s.capacity_)).wrapping_sub(1_usize)))
                )
                .read()),
            )
        });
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
    pub fn insert_58(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_deque_iterator_int__true_,
        values: ParameterObject<CxxInitializerList<i32>>,
    ) -> std___cpp2rust_deque_iterator_int__false_ {
        let values = values.as_pointer();
        let this = this.as_pointer();
        return ({
            std_deque_int__std_allocator_int__::insert_57_const_int_ptr_0(
                LvalueRef::bind(this.clone()),
                position,
                ({ (*values.upgrade().deref()).begin() }),
                ({ (*values.upgrade().deref()).end() }),
            )
        });
    }
    pub fn erase_59(
        this: LvalueRef<Self>,
        position: std___cpp2rust_deque_iterator_int__true_,
    ) -> std___cpp2rust_deque_iterator_int__false_ {
        let this = this.as_pointer();
        let position: Value<std___cpp2rust_deque_iterator_int__true_> =
            Rc::new(RefCell::new(position));
        return ({
            std_deque_int__std_allocator_int__::erase_60(
                LvalueRef::bind(this.clone()),
                { (*position.borrow()).clone() },
                ({
                    std___cpp2rust_deque_iterator_int__true_::operator_add(
                        LvalueRef::bind(position.as_pointer()),
                        1_isize,
                    )
                }),
            )
        });
    }
    pub fn erase_60(
        this: LvalueRef<Self>,
        mut first: std___cpp2rust_deque_iterator_int__true_,
        mut last: std___cpp2rust_deque_iterator_int__true_,
    ) -> std___cpp2rust_deque_iterator_int__false_ {
        let this = this.as_pointer();
        let mut from: usize = ({
            std_deque_int__std_allocator_int__::__index(
                LvalueRef::bind(this.clone()),
                (first).clone(),
            )
        });
        let mut to: usize = ({
            std_deque_int__std_allocator_int__::__index(
                LvalueRef::bind(this.clone()),
                (last).clone(),
            )
        });
        let mut count: usize = (to).wrapping_sub(from);
        if (count == 0_usize) {
            return ({
                std_deque_int__std_allocator_int__::__iterator(LvalueRef::bind(this.clone()), from)
            });
        }
        if (from < (this.with(|__s| __s.size_)).wrapping_sub(to)) {
            {
                let mut i: usize = from;
                'loop_: while (i > 0_usize) {
                    'for_body: {
                        let __rhs = (({
                            std_deque_int__std_allocator_int__::operator_index_37(
                                LvalueRef::bind((this).clone()),
                                (i).wrapping_sub(1_usize),
                            )
                        })
                        .as_pointer()
                        .read());
                        ({
                            std_deque_int__std_allocator_int__::operator_index_37(
                                LvalueRef::bind((this).clone()),
                                ((i).wrapping_add(count)).wrapping_sub(1_usize),
                            )
                        })
                        .as_pointer()
                        .write(__rhs);
                    }
                    i.prefix_dec();
                }
            }
            'loop_: while (count > 0_usize) {
                'for_body: {
                    ({
                        std_deque_int__std_allocator_int__::pop_front(LvalueRef::bind(this.clone()))
                    });
                }
                count.prefix_dec();
            }
        } else {
            {
                let mut i: usize = to;
                'loop_: while (i < this.with(|__s| __s.size_)) {
                    'for_body: {
                        let __rhs = (({
                            std_deque_int__std_allocator_int__::operator_index_37(
                                LvalueRef::bind((this).clone()),
                                i,
                            )
                        })
                        .as_pointer()
                        .read());
                        ({
                            std_deque_int__std_allocator_int__::operator_index_37(
                                LvalueRef::bind((this).clone()),
                                (i).wrapping_sub(count),
                            )
                        })
                        .as_pointer()
                        .write(__rhs);
                    }
                    i.prefix_inc();
                }
            }
            'loop_: while (count > 0_usize) {
                'for_body: {
                    ({
                        std_deque_int__std_allocator_int__::pop_back(LvalueRef::bind(this.clone()))
                    });
                }
                count.prefix_dec();
            }
        }
        return ({
            std_deque_int__std_allocator_int__::__iterator(LvalueRef::bind(this.clone()), from)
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
            __cpp2rust_delete_13(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                (value).clone(),
            )
        });
    }
    fn __swap(this: LvalueRef<Self>, other: LvalueRef<std_deque_int__std_allocator_int__>) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        swap(
            (field_ptr!(this, slots_)).bind_lvalue(),
            (field_ptr!(other, slots_)).bind_lvalue(),
        );
        swap(
            ((field_ptr!(this, capacity_)).reinterpret_cast::<u64>()).bind_lvalue(),
            ((field_ptr!(other, capacity_)).reinterpret_cast::<u64>()).bind_lvalue(),
        );
        swap(
            ((field_ptr!(this, first_)).reinterpret_cast::<u64>()).bind_lvalue(),
            ((field_ptr!(other, first_)).reinterpret_cast::<u64>()).bind_lvalue(),
        );
        swap(
            ((field_ptr!(this, size_)).reinterpret_cast::<u64>()).bind_lvalue(),
            ((field_ptr!(other, size_)).reinterpret_cast::<u64>()).bind_lvalue(),
        );
    }
    fn __take(this: LvalueRef<Self>, other: LvalueRef<std_deque_int__std_allocator_int__>) {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if ({
            __cpp2rust_same_allocator_16(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                LvalueRef::bind(field_ptr!(other, allocator_)),
            )
        }) {
            ({
                std_deque_int__std_allocator_int__::__swap(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((other).clone()),
                )
            });
        } else {
            {
                let position: Value<std___cpp2rust_deque_iterator_int__false_> =
                    Rc::new(RefCell::new(
                        ({
                            std_deque_int__std_allocator_int__::begin_19(LvalueRef::bind(
                                (other).clone(),
                            ))
                        }),
                    ));
                'loop_: while {
                    temporary!(__tmp_10: Value<std___cpp2rust_deque_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    ({
                        temporary!(
                            __tmp_10 = Rc::new(RefCell::new(
                                ({
                                    std_deque_int__std_allocator_int__::end_22(LvalueRef::bind(
                                        (other).clone(),
                                    ))
                                })
                            ))
                        );
                        operator_ne_1(
                            LvalueRef::bind(position.as_pointer()),
                            LvalueRef::bind(__tmp_10.as_pointer()),
                        )
                    })
                } {
                    'for_body: {
                        ({
                            std_deque_int__std_allocator_int__::push_back_46(
                                LvalueRef::bind(this.clone()),
                                RvalueRef::bind(
                                    ({
                                        std___cpp2rust_deque_iterator_int__false_::operator_deref(
                                            LvalueRef::bind(position.as_pointer()),
                                        )
                                    })
                                    .as_pointer(),
                                ),
                            )
                        });
                    }
                    std___cpp2rust_deque_iterator_int__false_::operator_inc_7(LvalueRef::bind(
                        position.as_pointer(),
                    ));
                }
            }
            ({ std_deque_int__std_allocator_int__::clear(LvalueRef::bind((other).clone())) });
        }
    }
    fn __iterator(
        this: LvalueRef<Const<Self>>,
        mut index: usize,
    ) -> std___cpp2rust_deque_iterator_int__false_ {
        let this = this.const_cast();
        return {
            let __v: Value<std___cpp2rust_deque_iterator_int__false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_deque_iterator_int__false_::constructor_2(
                __v.as_pointer(),
                this.with(|__s| __s.slots_.clone()),
                (this.with(|__s| __s.capacity_)).wrapping_sub(1_usize),
                (this.with(|__s| __s.first_)).wrapping_add(index),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn __const_iterator(
        this: LvalueRef<Const<Self>>,
        mut index: usize,
    ) -> std___cpp2rust_deque_iterator_int__true_ {
        let this = this.const_cast();
        return {
            let __v: Value<std___cpp2rust_deque_iterator_int__true_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_deque_iterator_int__true_::constructor_2(
                __v.as_pointer(),
                this.with(|__s| __s.slots_.clone()),
                (this.with(|__s| __s.capacity_)).wrapping_sub(1_usize),
                (this.with(|__s| __s.first_)).wrapping_add(index),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    fn __index(
        this: LvalueRef<Const<Self>>,
        mut position: std___cpp2rust_deque_iterator_int__true_,
    ) -> usize {
        let this = this.const_cast();
        return (position.__position_).wrapping_sub(this.with(|__s| __s.first_));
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
    fn __link_front(this: LvalueRef<Self>, mut value: Ptr<i32>) {
        let this = this.as_pointer();
        ({ std_deque_int__std_allocator_int__::__reserve_one(LvalueRef::bind(this.clone())) });
        field!(this, first_).with_mut(|__v| {
            __v.prefix_dec();
        });
        elem!(
            this.with(|__s| __s.slots_.clone()),
            (this.with(|__s| __s.first_)
                & ((this.with(|__s| __s.capacity_)).wrapping_sub(1_usize)))
        )
        .write((value).clone());
        field!(this, size_).with_mut(|__v| {
            __v.prefix_inc();
        });
    }
    fn __rotate(this: LvalueRef<Self>, mut first: usize, mut middle: usize) {
        let this = this.as_pointer();
        if (first == middle) || (middle == this.with(|__s| __s.size_)) {
            return;
        }
        ({
            std_deque_int__std_allocator_int__::__reverse(
                LvalueRef::bind(this.clone()),
                first,
                middle,
            )
        });
        ({
            std_deque_int__std_allocator_int__::__reverse(
                LvalueRef::bind(this.clone()),
                middle,
                this.with(|__s| __s.size_),
            )
        });
        ({
            std_deque_int__std_allocator_int__::__reverse(
                LvalueRef::bind(this.clone()),
                first,
                this.with(|__s| __s.size_),
            )
        });
    }
    fn __reverse(this: LvalueRef<Self>, mut first: usize, mut last: usize) {
        let this = this.as_pointer();
        'loop_: while ((first).wrapping_add(1_usize) < last) {
            last.prefix_dec();
            swap(
                (this.with(|__s| __s.slots_.clone()).offset(
                    (((this.with(|__s| __s.first_)).wrapping_add(first))
                        & ((this.with(|__s| __s.capacity_)).wrapping_sub(1_usize)))
                        as isize,
                ))
                .bind_lvalue(),
                (this.with(|__s| __s.slots_.clone()).offset(
                    (((this.with(|__s| __s.first_)).wrapping_add(last))
                        & ((this.with(|__s| __s.capacity_)).wrapping_sub(1_usize)))
                        as isize,
                ))
                .bind_lvalue(),
            );
            first.prefix_inc();
        }
    }
    pub fn insert_57_const_int_ptr_0(
        this: LvalueRef<Self>,
        mut position: std___cpp2rust_deque_iterator_int__true_,
        mut first: Ptr<i32>,
        mut last: Ptr<i32>,
    ) -> std___cpp2rust_deque_iterator_int__false_ {
        let this = this.as_pointer();
        let mut index: usize = ({
            std_deque_int__std_allocator_int__::__index(
                LvalueRef::bind(this.clone()),
                (position).clone(),
            )
        });
        let mut old_size: usize = this.with(|__s| __s.size_);
        ({
            std_deque_int__std_allocator_int__::__append_70_const_int_ptr(
                LvalueRef::bind(this.clone()),
                (first).clone(),
                (last).clone(),
            )
        });
        ({
            std_deque_int__std_allocator_int__::__rotate(
                LvalueRef::bind(this.clone()),
                index,
                old_size,
            )
        });
        return ({
            std_deque_int__std_allocator_int__::__iterator(LvalueRef::bind(this.clone()), index)
        });
    }
    fn __new_63_const_int_ref(this: LvalueRef<Self>, args: LvalueRef<Const<i32>>) -> Ptr<i32> {
        let this = this.as_pointer();
        let args = args.const_cast();
        return ({
            __cpp2rust_new_element_8(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                LvalueRef::bind((args).clone()),
            )
        });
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
    fn __append_70_const_int_ptr(this: LvalueRef<Self>, mut first: Ptr<i32>, mut last: Ptr<i32>) {
        let this = this.as_pointer();
        'loop_: while ({ (first).clone() } != { (last).clone() }) {
            ({
                std_deque_int__std_allocator_int__::push_back_45(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((first).clone()),
                )
            });
            first.prefix_inc();
        }
    }
    fn __append_70_class_std___cpp2rust_deque_iterator_int__true_(
        this: LvalueRef<Self>,
        first: std___cpp2rust_deque_iterator_int__true_,
        last: std___cpp2rust_deque_iterator_int__true_,
    ) {
        let this = this.as_pointer();
        let first: Value<std___cpp2rust_deque_iterator_int__true_> = Rc::new(RefCell::new(first));
        let last: Value<std___cpp2rust_deque_iterator_int__true_> = Rc::new(RefCell::new(last));
        'loop_: while ({
            operator_ne_20(
                LvalueRef::bind(first.as_pointer()),
                LvalueRef::bind(last.as_pointer()),
            )
        }) {
            ({
                std_deque_int__std_allocator_int__::push_back_45(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind(
                        ({
                            std___cpp2rust_deque_iterator_int__true_::operator_deref(
                                LvalueRef::bind(first.as_pointer()),
                            )
                        })
                        .const_cast(),
                    ),
                )
            });
            std___cpp2rust_deque_iterator_int__true_::operator_inc_7(LvalueRef::bind(
                first.as_pointer(),
            ));
        }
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
impl MoveAssignable for std_deque_int__std_allocator_int__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_deque_int__std_allocator_int__>,
    ) -> LvalueRef<std_deque_int__std_allocator_int__> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        if (this != (other)) {
            ({ std_deque_int__std_allocator_int__::clear(LvalueRef::bind(this.clone())) });
            if ({
                __cpp2rust_takes_memory_17(
                    LvalueRef::bind(field_ptr!(this, allocator_)),
                    LvalueRef::bind(field_ptr!(other, allocator_)),
                )
            }) {
                ({
                    __cpp2rust_move_allocator_18(
                        LvalueRef::bind(field_ptr!(this, allocator_)),
                        LvalueRef::bind(field_ptr!(other, allocator_)),
                    )
                });
                ({
                    std_deque_int__std_allocator_int__::__swap(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                });
            } else {
                ({
                    std_deque_int__std_allocator_int__::__take(
                        LvalueRef::bind(this.clone()),
                        LvalueRef::bind((other).clone()),
                    )
                });
            }
        }
        return LvalueRef::bind((this).clone());
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(40)]
pub struct std_deque_std_basic_string_char___std_allocator_std_basic_string_char___ {
    #[offset(0)]
    #[byte_size(8)]
    slots_: Ptr<Ptr<Vec<i8>>>,
    #[offset(8)]
    capacity_: usize,
    #[offset(16)]
    first_: usize,
    #[offset(24)]
    size_: usize,
    #[offset(32)]
    #[byte_size(1)]
    allocator_: CxxAllocator<Vec<i8>>,
}
impl std_deque_std_basic_string_char___std_allocator_std_basic_string_char___ {
    pub fn constructor_4(
        this: Ptr<Self>,
        mut count: usize,
        value: LvalueRef<Const<Vec<i8>>>,
        allocator: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    ) {
        let value = value.const_cast();
        let allocator = allocator.const_cast();
        field!(this, slots_).write(Ptr::<Ptr<Vec<i8>>>::null());
        field!(this, capacity_).write(0_usize);
        field!(this, first_).write(0_usize);
        field!(this, size_).write(0_usize);
        field!(this, allocator_).write(Default::default());
        ({
            std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::resize_36(
                LvalueRef::bind(this.clone()),
                count,
                LvalueRef::bind((value).clone()),
            )
        });
    }
    pub fn begin_19(
        this: LvalueRef<Self>,
    ) -> std___cpp2rust_deque_iterator_std_basic_string_char___false_ {
        let this = this.as_pointer();
        return ({
            std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::__iterator(
                LvalueRef::bind(this.clone()),
                0_usize,
            )
        });
    }
    pub fn end_22(
        this: LvalueRef<Self>,
    ) -> std___cpp2rust_deque_iterator_std_basic_string_char___false_ {
        let this = this.as_pointer();
        return ({
            std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::__iterator(
                LvalueRef::bind(this.clone()),
                this.with(|__s| __s.size_),
            )
        });
    }
    pub fn resize_35(this: LvalueRef<Self>, mut count: usize) {
        let this = this.as_pointer();
        'loop_: while (this.with(|__s| __s.size_) > count) {
            ({
                std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::pop_back(
                    LvalueRef::bind(this.clone()),
                )
            });
        }
        'loop_: while (this.with(|__s| __s.size_) < count) {
            ({
                std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::emplace_back_47 ( LvalueRef::bind(this.clone()) , )
            });
        }
    }
    pub fn resize_36(this: LvalueRef<Self>, mut count: usize, value: LvalueRef<Const<Vec<i8>>>) {
        let this = this.as_pointer();
        let value = value.const_cast();
        'loop_: while (this.with(|__s| __s.size_) > count) {
            ({
                std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::pop_back(
                    LvalueRef::bind(this.clone()),
                )
            });
        }
        'loop_: while (this.with(|__s| __s.size_) < count) {
            ({
                std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::push_back_45 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (value ).clone() ) , )
            });
        }
    }
    pub fn operator_index_37(this: LvalueRef<Self>, mut i: usize) -> LvalueRef<Vec<i8>> {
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
    pub fn front_41(this: LvalueRef<Self>) -> LvalueRef<Vec<i8>> {
        let this = this.as_pointer();
        return LvalueRef ::bind ( (( { std_deque_std_basic_string_char___std_allocator_std_basic_string_char___ :: operator_index_37 ( LvalueRef::bind((( this ) ).clone()) , 0_usize , ) } ) ).as_pointer() ) ;
    }
    pub fn back_43(this: LvalueRef<Self>) -> LvalueRef<Vec<i8>> {
        let this = this.as_pointer();
        return LvalueRef ::bind ( (( { std_deque_std_basic_string_char___std_allocator_std_basic_string_char___ :: operator_index_37 ( LvalueRef::bind((( this ) ).clone()) , ( this .with(|__s| __s . size_ ) ) . wrapping_sub ( 1_usize ) , ) } ) ).as_pointer() ) ;
    }
    pub fn push_back_45(this: LvalueRef<Self>, value: LvalueRef<Const<Vec<i8>>>) {
        let this = this.as_pointer();
        let value = value.const_cast();
        ({
            std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::__link_back(
                LvalueRef::bind(this.clone()),
                ({
                    std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::__new_63_const_class_std_basic_string_char__ref ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (value ).clone() ) , )
                }),
            )
        });
    }
    pub fn pop_back(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        field!(this, size_).with_mut(|__v| {
            __v.prefix_dec();
        });
        ({
            std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::__delete(
                LvalueRef::bind(this.clone()),
                (elem!(
                    this.with(|__s| __s.slots_.clone()),
                    (((this.with(|__s| __s.first_)).wrapping_add(this.with(|__s| __s.size_)))
                        & ((this.with(|__s| __s.capacity_)).wrapping_sub(1_usize)))
                )
                .read()),
            )
        });
    }
    pub fn pop_front(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({
            std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::__delete(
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
            ({
                std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::pop_front(
                    LvalueRef::bind(this.clone()),
                )
            });
        }
    }
    fn __delete(this: LvalueRef<Self>, mut value: Ptr<Vec<i8>>) {
        let this = this.as_pointer();
        ({
            __cpp2rust_delete_14(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                (value).clone(),
            )
        });
    }
    fn __iterator(
        this: LvalueRef<Const<Self>>,
        mut index: usize,
    ) -> std___cpp2rust_deque_iterator_std_basic_string_char___false_ {
        let this = this.const_cast();
        return {
            let __v: Value<std___cpp2rust_deque_iterator_std_basic_string_char___false_> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std___cpp2rust_deque_iterator_std_basic_string_char___false_::constructor_2(
                __v.as_pointer(),
                this.with(|__s| __s.slots_.clone()),
                (this.with(|__s| __s.capacity_)).wrapping_sub(1_usize),
                (this.with(|__s| __s.first_)).wrapping_add(index),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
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
        let mut slots: Ptr<Ptr<Vec<i8>>> = Ptr::alloc_array(
            (0..capacity)
                .map(|_| Ptr::<Vec<i8>>::null())
                .collect::<Box<[Ptr<Vec<i8>>]>>(),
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
    fn __link_back(this: LvalueRef<Self>, mut value: Ptr<Vec<i8>>) {
        let this = this.as_pointer();
        ({
            std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::__reserve_one(
                LvalueRef::bind(this.clone()),
            )
        });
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
    fn __link_front(this: LvalueRef<Self>, mut value: Ptr<Vec<i8>>) {
        let this = this.as_pointer();
        ({
            std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::__reserve_one(
                LvalueRef::bind(this.clone()),
            )
        });
        field!(this, first_).with_mut(|__v| {
            __v.prefix_dec();
        });
        elem!(
            this.with(|__s| __s.slots_.clone()),
            (this.with(|__s| __s.first_)
                & ((this.with(|__s| __s.capacity_)).wrapping_sub(1_usize)))
        )
        .write((value).clone());
        field!(this, size_).with_mut(|__v| {
            __v.prefix_inc();
        });
    }
    pub fn emplace_back_47(this: LvalueRef<Self>) -> LvalueRef<Vec<i8>> {
        let this = this.as_pointer();
        ({
            std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::__link_back(
                LvalueRef::bind(this.clone()),
                ({
                    std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::__new_63 ( LvalueRef::bind(this.clone()) , )
                }),
            )
        });
        return LvalueRef::bind(
            ({
                std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::back_43(
                    LvalueRef::bind(this.clone()),
                )
            })
            .as_pointer(),
        );
    }
    pub fn emplace_front_50_const_char__ref_arr2arr(
        this: LvalueRef<Self>,
        args: Ptr<i8>,
    ) -> LvalueRef<Vec<i8>> {
        let this = this.as_pointer();
        ({
            std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::__link_front(
                LvalueRef::bind(this.clone()),
                ({
                    std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::__new_63_const_char__ref_arr2arr ( LvalueRef::bind(this.clone()) , (args ).clone() , )
                }),
            )
        });
        return LvalueRef::bind(
            ({
                std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::front_41(
                    LvalueRef::bind(this.clone()),
                )
            })
            .as_pointer(),
        );
    }
    fn __new_63_const_class_std_basic_string_char__ref(
        this: LvalueRef<Self>,
        args: LvalueRef<Const<Vec<i8>>>,
    ) -> Ptr<Vec<i8>> {
        let this = this.as_pointer();
        let args = args.const_cast();
        return ({
            __cpp2rust_new_element_10(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                LvalueRef::bind((args).clone()),
            )
        });
    }
    fn __new_63_const_char__ref_arr2arr(this: LvalueRef<Self>, args: Ptr<i8>) -> Ptr<Vec<i8>> {
        let this = this.as_pointer();
        return ({
            __cpp2rust_new_element_11(
                LvalueRef::bind(field_ptr!(this, allocator_)),
                (args).clone(),
            )
        });
    }
    fn __new_63(this: LvalueRef<Self>) -> Ptr<Vec<i8>> {
        let this = this.as_pointer();
        return ({ __cpp2rust_new_element_12(LvalueRef::bind(field_ptr!(this, allocator_))) });
    }
}
impl Destructible for std_deque_std_basic_string_char___std_allocator_std_basic_string_char___ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({
            std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::clear(
                LvalueRef::bind(this.clone()),
            )
        });
        this.with(|__s| __s.slots_.clone()).delete();
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
    }
}
pub fn operator_eq_30(
    a: LvalueRef<Const<std_deque_int__std_allocator_int__>>,
    b: LvalueRef<Const<std_deque_int__std_allocator_int__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ ({ std_deque_int__std_allocator_int__::size(LvalueRef::bind((a).clone())) }) } == {
        ({ std_deque_int__std_allocator_int__::size(LvalueRef::bind((b).clone())) })
    }) && ({
        __cpp2rust_equal_19(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone()))
    });
}
pub fn operator_lt_31(
    a: LvalueRef<Const<std_deque_int__std_allocator_int__>>,
    b: LvalueRef<Const<std_deque_int__std_allocator_int__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ __cpp2rust_less_22(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) });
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
pub fn pr_32(d: LvalueRef<Const<std_deque_int__std_allocator_int__>>) {
    let d = d.const_cast();
    {
        let __begin0: Value<std___cpp2rust_deque_iterator_int__true_> = Rc::new(RefCell::new(
            ({ std_deque_int__std_allocator_int__::begin_20(LvalueRef::bind((d).clone())) }),
        ));
        let __end0: Value<std___cpp2rust_deque_iterator_int__true_> = Rc::new(RefCell::new(
            ({ std_deque_int__std_allocator_int__::end_23(LvalueRef::bind((d).clone())) }),
        ));
        'loop_: while ({
            operator_ne_20(
                LvalueRef::bind(__begin0.as_pointer()),
                LvalueRef::bind(__end0.as_pointer()),
            )
        }) {
            'for_body: {
                let x: Ptr<i32> = ({
                    std___cpp2rust_deque_iterator_int__true_::operator_deref(LvalueRef::bind(
                        __begin0.as_pointer(),
                    ))
                })
                .const_cast();
                printf!(b"%d ", (x.read()));
            }
            std___cpp2rust_deque_iterator_int__true_::operator_inc_7(LvalueRef::bind(
                __begin0.as_pointer(),
            ));
        }
    }
    printf!(
        b"(%zu)\n",
        ({ std_deque_int__std_allocator_int__::size(LvalueRef::bind((d).clone()),) })
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct S {
    #[offset(0)]
    pub v: i32,
}
impl S {
    pub fn get(this: LvalueRef<Const<Self>>, mut k: i32) -> i32 {
        let this = this.const_cast();
        return (this.with(|__s| __s.v) + k);
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(d, (std_deque_int__std_allocator_int__), |d| {
        temporary!(__tmp_12: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_11: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_13: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_deque_int__std_allocator_int__::constructor_6(
            d.clone(),
            ParameterObject::bind(temporary!(
                __tmp_11 = Rc::new(RefCell::new(CxxInitializerList::new(
                    (temporary!(__tmp_12 = Rc::new(RefCell::new(Box::<[_]>::from([3, 1, 2,]))))
                        .decay()),
                    3
                )))
            )),
            LvalueRef::bind(temporary!(
                __tmp_13 = Rc::new(RefCell::new(CxxAllocator::zero_init()))
            )),
        )
    });
    let r: Ptr<i32> =
        ({ std_deque_int__std_allocator_int__::front_41(LvalueRef::bind(d.as_pointer())) })
            .as_pointer();
    {
        let i: Value<i32> = Rc::new(RefCell::new(0));
        'loop_: while ((*i.borrow()) < 20) {
            'for_body: {
                ({
                    std_deque_int__std_allocator_int__::push_back_45(
                        LvalueRef::bind(d.as_pointer()),
                        LvalueRef::bind(i.as_pointer()),
                    )
                });
                {
                    temporary!(__tmp_14: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    ({
                        temporary!(__tmp_14 = Rc::new(RefCell::new(-(*i.borrow()))));
                        std_deque_int__std_allocator_int__::push_front_49(
                            LvalueRef::bind(d.as_pointer()),
                            RvalueRef::bind(__tmp_14.as_pointer()),
                        )
                    })
                };
            }
            (*i.borrow_mut()).postfix_inc();
        }
    }
    r.write(99);
    ({ pr_32(LvalueRef::bind(d.as_pointer())) });
    {
        temporary!(__tmp_15: Value<std___cpp2rust_deque_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_16: Value<std___cpp2rust_deque_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __first = (temporary!(
                __tmp_15 = Rc::new(RefCell::new(
                    ({
                        std_deque_int__std_allocator_int__::begin_19(LvalueRef::bind(
                            d.as_pointer(),
                        ))
                    })
                ))
            ))
            .bind_parameter_object();
            let __last = (temporary!(
                __tmp_16 = Rc::new(RefCell::new(
                    ({
                        std_deque_int__std_allocator_int__::end_22(LvalueRef::bind(d.as_pointer()))
                    })
                ))
            ))
            .bind_parameter_object();
            let __distance: Value<isize> = Rc::new(RefCell::new(0));
            Subtraction::subtraction(
                __distance.as_pointer(),
                __last.as_pointer().bind_lvalue_const(),
                __first.as_pointer().bind_lvalue_const(),
            );
            let __n: isize = __distance.as_pointer().read();
            let __at = |__i: isize| -> Ptr<i32> {
                let __index: Value<isize> = Rc::new(RefCell::new(__i));
                Subscripting::subscripting(
                    __first.as_pointer().bind_lvalue_const(),
                    __index.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            };
            let mut __order: Vec<isize> = (0..__n).collect();
            __order.sort_by(|&__x, &__y| cpp_cmp(&__at(__x).into(), &__at(__y).into()));
            reorder(__order, __at);
        }
    };
    ({ pr_32(LvalueRef::bind(d.as_pointer())) });
    {
        temporary!(__tmp_18: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_17: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_20: Value<std___cpp2rust_deque_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_19: Value<std___cpp2rust_deque_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_17 = Rc::new(RefCell::new(CxxInitializerList::new(
                    (temporary!(__tmp_18 = Rc::new(RefCell::new(Box::<[_]>::from([7, 8, 9,]))))
                        .decay()),
                    3
                )))
            );
            std_deque_int__std_allocator_int__::insert_58(
                LvalueRef::bind(d.as_pointer()),
                {
                    let __v: Value<std___cpp2rust_deque_iterator_int__true_> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std___cpp2rust_deque_iterator_int__true_::constructor_3_1(
                        __v.as_pointer(),
                        LvalueRef::bind(temporary!(
                            __tmp_19 = Rc::new(RefCell::new(
                                ({
                                    std___cpp2rust_deque_iterator_int__false_::operator_add(
                                        LvalueRef::bind(temporary!(
                                            __tmp_20 = Rc::new(RefCell::new(
                                                ({
                                                    std_deque_int__std_allocator_int__::begin_19(
                                                        LvalueRef::bind(d.as_pointer()),
                                                    )
                                                })
                                            ))
                                        )),
                                        3_isize,
                                    )
                                })
                            ))
                        )),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                ParameterObject::bind(__tmp_17.as_pointer()),
            )
        })
    };
    {
        temporary!(__tmp_22: Value<std___cpp2rust_deque_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_21: Value<std___cpp2rust_deque_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_24: Value<std___cpp2rust_deque_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_23: Value<std___cpp2rust_deque_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            std_deque_int__std_allocator_int__::erase_60(
                LvalueRef::bind(d.as_pointer()),
                {
                    let __v: Value<std___cpp2rust_deque_iterator_int__true_> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std___cpp2rust_deque_iterator_int__true_::constructor_3_1(
                        __v.as_pointer(),
                        LvalueRef::bind(temporary!(
                            __tmp_21 = Rc::new(RefCell::new(
                                ({
                                    std___cpp2rust_deque_iterator_int__false_::operator_add(
                                        LvalueRef::bind(temporary!(
                                            __tmp_22 = Rc::new(RefCell::new(
                                                ({
                                                    std_deque_int__std_allocator_int__::begin_19(
                                                        LvalueRef::bind(d.as_pointer()),
                                                    )
                                                })
                                            ))
                                        )),
                                        10_isize,
                                    )
                                })
                            ))
                        )),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                {
                    let __v: Value<std___cpp2rust_deque_iterator_int__true_> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std___cpp2rust_deque_iterator_int__true_::constructor_3_1(
                        __v.as_pointer(),
                        LvalueRef::bind(temporary!(
                            __tmp_23 = Rc::new(RefCell::new(
                                ({
                                    std___cpp2rust_deque_iterator_int__false_::operator_add(
                                        LvalueRef::bind(temporary!(
                                            __tmp_24 = Rc::new(RefCell::new(
                                                ({
                                                    std_deque_int__std_allocator_int__::begin_19(
                                                        LvalueRef::bind(d.as_pointer()),
                                                    )
                                                })
                                            ))
                                        )),
                                        20_isize,
                                    )
                                })
                            ))
                        )),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
            )
        })
    };
    {
        temporary!(__tmp_26: Value<std___cpp2rust_deque_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_25: Value<std___cpp2rust_deque_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            std_deque_int__std_allocator_int__::erase_59(LvalueRef::bind(d.as_pointer()), {
                let __v: Value<std___cpp2rust_deque_iterator_int__true_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std___cpp2rust_deque_iterator_int__true_::constructor_3_1(
                    __v.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_25 = Rc::new(RefCell::new(
                            ({
                                std___cpp2rust_deque_iterator_int__false_::operator_add(
                                    LvalueRef::bind(temporary!(
                                        __tmp_26 = Rc::new(RefCell::new(
                                            ({
                                                std_deque_int__std_allocator_int__::begin_19(
                                                    LvalueRef::bind(d.as_pointer()),
                                                )
                                            })
                                        ))
                                    )),
                                    1_isize,
                                )
                            })
                        ))
                    )),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            })
        })
    };
    ({ pr_32(LvalueRef::bind(d.as_pointer())) });
    printf!(
        b"%d %d\n",
        (({
            std_deque_int__std_allocator_int__::operator_index_37(
                LvalueRef::bind(d.as_pointer()),
                4_usize,
            )
        })
        .as_pointer()
        .read()),
        ({
            accumulate_33(
                ({ std_deque_int__std_allocator_int__::begin_19(LvalueRef::bind(d.as_pointer())) }),
                ({ std_deque_int__std_allocator_int__::end_22(LvalueRef::bind(d.as_pointer())) }),
                0,
            )
        })
    );
    {
        let i: Value<std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__> =
            Rc::new(RefCell::new(
                ({
                    std_deque_int__std_allocator_int__::rbegin_25(LvalueRef::bind(d.as_pointer()))
                }),
            ));
        'loop_: while {
            temporary!(__tmp_27: Value<std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_27 = Rc::new(RefCell::new(
                        ({
                            std_deque_int__std_allocator_int__::rend_28(LvalueRef::bind(
                                d.as_pointer(),
                            ))
                        })
                    ))
                );
                operator_ne_0(
                    LvalueRef::bind(i.as_pointer()),
                    LvalueRef::bind(__tmp_27.as_pointer()),
                )
            })
        } {
            'for_body: {
                printf!( b"%d " , ((( { std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__ :: operator_deref ( LvalueRef::bind(i .as_pointer() ) , ) } ) ).as_pointer().read()) );
            }
            std_reverse_iterator_std___cpp2rust_deque_iterator_int__false__::operator_inc_8(
                LvalueRef::bind(i.as_pointer()),
            );
        }
    }
    printf!(b"\n");
    object!(
        e,
        std_deque_int__std_allocator_int__::constructor_7(LvalueRef::bind(d.as_pointer()))
    );
    ({ std_deque_int__std_allocator_int__::pop_front(LvalueRef::bind(e.as_pointer())) });
    printf!(
        b"%d%d\n",
        (({
            operator_eq_30(
                LvalueRef::bind(e.as_pointer()),
                LvalueRef::bind(d.as_pointer()),
            )
        }) as i32),
        (({
            operator_lt_31(
                LvalueRef::bind(e.as_pointer()),
                LvalueRef::bind(d.as_pointer()),
            )
        }) as i32)
    );
    object!(mut v, (CxxVector<i32>), |v| CxxVector::construct_range(
        (v),
        ((Rc::new(RefCell::new(
            ({ std_deque_int__std_allocator_int__::begin_19(LvalueRef::bind(d.as_pointer()),) })
        )))
        .as_pointer())
        .bind_parameter_object(),
        ((Rc::new(RefCell::new(
            ({ std_deque_int__std_allocator_int__::end_22(LvalueRef::bind(d.as_pointer()),) })
        )))
        .as_pointer())
        .bind_parameter_object(),
        ()
    ));
    {
        temporary!(__tmp_28: Value<std___cpp2rust_deque_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_29: Value<std___cpp2rust_deque_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%zu %d\n",
            (v).size(),
            (({
                temporary!(
                    __tmp_28 = Rc::new(RefCell::new(
                        ({
                            std_deque_int__std_allocator_int__::end_22(LvalueRef::bind(
                                d.as_pointer(),
                            ))
                        })
                    ))
                );
                temporary!(
                    __tmp_29 = Rc::new(RefCell::new(
                        ({
                            std_deque_int__std_allocator_int__::begin_19(LvalueRef::bind(
                                d.as_pointer(),
                            ))
                        })
                    ))
                );
                operator_sub_23(
                    LvalueRef::bind(__tmp_28.as_pointer()),
                    LvalueRef::bind(__tmp_29.as_pointer()),
                )
            }) as i32)
        )
    };
    assign!(e = RvalueRef(d));
    ({
        reverse_34(
            ({ std_deque_int__std_allocator_int__::begin_19(LvalueRef::bind(e.as_pointer())) }),
            ({ std_deque_int__std_allocator_int__::end_22(LvalueRef::bind(e.as_pointer())) }),
        )
    });
    ({ pr_32(LvalueRef::bind(e.as_pointer())) });
    object!(
        s,
        (std_deque_std_basic_string_char___std_allocator_std_basic_string_char___),
        |s| {
            temporary!(__tmp_30: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_31: Value<CxxAllocator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::constructor_4(
                s.clone(),
                3_usize,
                LvalueRef::bind(temporary!(
                    __tmp_30 = Rc::new(RefCell::new({
                        let mut __bytes = (Ptr::<i8>::from_string_literal(b"q")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                )),
                LvalueRef::bind(temporary!(
                    __tmp_31 = Rc::new(RefCell::new(CxxAllocator::zero_init()))
                )),
            )
        }
    );
    ({
        std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::emplace_front_50_const_char__ref_arr2arr ( LvalueRef::bind(s .as_pointer() ) , Ptr::<i8 >::from_string_literal(b"z" ) , )
    });
    ({
        std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::resize_35(
            LvalueRef::bind(s.as_pointer()),
            5_usize,
        )
    });
    {
        let __begin1: Value<std___cpp2rust_deque_iterator_std_basic_string_char___false_> = Rc::new(
            RefCell::new(
                ({
                    std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::begin_19 ( LvalueRef::bind(s .as_pointer() ) , )
                }),
            ),
        );
        let __end1: Value<std___cpp2rust_deque_iterator_std_basic_string_char___false_> = Rc::new(
            RefCell::new(
                ({
                    std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::end_22(
                        LvalueRef::bind(s.as_pointer()),
                    )
                }),
            ),
        );
        'loop_: while ({
            operator_ne_25(
                LvalueRef::bind(__begin1.as_pointer()),
                LvalueRef::bind(__end1.as_pointer()),
            )
        }) {
            'for_body: {
                let x: Ptr<Vec<i8>> = ({
                    std___cpp2rust_deque_iterator_std_basic_string_char___false_::operator_deref(
                        LvalueRef::bind(__begin1.as_pointer()),
                    )
                })
                .as_pointer();
                printf!(b"[%s]", (x.decay()));
            }
            std___cpp2rust_deque_iterator_std_basic_string_char___false_::operator_inc_7(
                LvalueRef::bind(__begin1.as_pointer()),
            );
        }
    }
    object!(it, (std___cpp2rust_deque_iterator_int__false_), |it| {
        temporary!(__tmp_32: Value<std___cpp2rust_deque_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_33: Value<std___cpp2rust_deque_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_34: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_34 = Rc::new(RefCell::new(99)));
            {
                let __it = (temporary!(
                    __tmp_32 = Rc::new(RefCell::new(
                        ({
                            std_deque_int__std_allocator_int__::begin_19(LvalueRef::bind(
                                e.as_pointer(),
                            ))
                        })
                    ))
                ))
                .bind_parameter_object();
                let __last = (temporary!(
                    __tmp_33 = Rc::new(RefCell::new(
                        ({
                            std_deque_int__std_allocator_int__::end_22(LvalueRef::bind(
                                e.as_pointer(),
                            ))
                        })
                    ))
                ))
                .bind_parameter_object();
                let __value = <i32>::reference_from((__tmp_34.as_pointer()).bind_lvalue_const());
                while NotEqualComparable::is_not_equal(
                    __it.as_pointer().bind_lvalue_const(),
                    __last.as_pointer().bind_lvalue_const(),
                ) && !Cpp17EqualityComparable::is_equal(
                    Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                    __value.clone(),
                ) {
                    PrefixIncrement::prefix_increment(__it.as_pointer().bind_lvalue());
                }
                Constructor::construct((it.clone()), (__it.as_pointer().bind_rvalue(),));
            }
        })
    });
    {
        temporary!(__tmp_35: Value<std___cpp2rust_deque_iterator_int__false_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d\n",
            (({
                temporary!(
                    __tmp_35 = Rc::new(RefCell::new(
                        ({
                            std_deque_int__std_allocator_int__::begin_19(LvalueRef::bind(
                                e.as_pointer(),
                            ))
                        })
                    ))
                );
                operator_sub_23(
                    LvalueRef::bind(it.as_pointer()),
                    LvalueRef::bind(__tmp_35.as_pointer()),
                )
            }) as i32)
        )
    };
    {
        temporary!(__tmp_36: Value<FnPtr<fn(i32 ,) -> i32 > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_37: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d\n",
            ({
                temporary!(
                    __tmp_36 = Rc::new(RefCell::new(FnPtr::<fn(i32) -> i32>::new(
                        |mut a: i32| -> i32 {
                            {
                                return (a * 2);
                            }
                        }
                    )))
                );
                temporary!(__tmp_37 = Rc::new(RefCell::new(4)));
                invoke_35(
                    RvalueRef::bind(__tmp_36.as_pointer()),
                    RvalueRef::bind(__tmp_37.as_pointer()),
                )
            })
        )
    };
    return 0;
}
pub fn invoke_35(f: RvalueRef<FnPtr<fn(i32) -> i32>>, args: RvalueRef<i32>) -> i32 {
    let f = f.as_pointer();
    let args = args.as_pointer();
    return ({
        __invoke_2(
            RvalueRef::bind((f).clone()),
            RvalueRef::bind((args).clone()),
        )
    });
}
pub fn iter_swap_36(
    a: std___cpp2rust_deque_iterator_int__false_,
    b: std___cpp2rust_deque_iterator_int__false_,
) {
    let a: Value<std___cpp2rust_deque_iterator_int__false_> = Rc::new(RefCell::new(a));
    let b: Value<std___cpp2rust_deque_iterator_int__false_> = Rc::new(RefCell::new(b));
    swap(
        (({
            std___cpp2rust_deque_iterator_int__false_::operator_deref(LvalueRef::bind(
                a.as_pointer(),
            ))
        })
        .as_pointer())
        .bind_lvalue(),
        (({
            std___cpp2rust_deque_iterator_int__false_::operator_deref(LvalueRef::bind(
                b.as_pointer(),
            ))
        })
        .as_pointer())
        .bind_lvalue(),
    );
}
pub fn reverse_34(
    first: std___cpp2rust_deque_iterator_int__false_,
    last: std___cpp2rust_deque_iterator_int__false_,
) {
    let first: Value<std___cpp2rust_deque_iterator_int__false_> = Rc::new(RefCell::new(first));
    let last: Value<std___cpp2rust_deque_iterator_int__false_> = Rc::new(RefCell::new(last));
    'loop_: while ({
        operator_ne_1(
            LvalueRef::bind(first.as_pointer()),
            LvalueRef::bind(last.as_pointer()),
        )
    }) {
        std___cpp2rust_deque_iterator_int__false_::operator_dec_9(LvalueRef::bind(
            last.as_pointer(),
        ));
        if ({
            operator_eq_24(
                LvalueRef::bind(first.as_pointer()),
                LvalueRef::bind(last.as_pointer()),
            )
        }) {
            return;
        }
        ({ iter_swap_36({ (*first.borrow()).clone() }, { (*last.borrow()).clone() }) });
        std___cpp2rust_deque_iterator_int__false_::operator_inc_7(LvalueRef::bind(
            first.as_pointer(),
        ));
    }
}
pub fn accumulate_33(
    first: std___cpp2rust_deque_iterator_int__false_,
    last: std___cpp2rust_deque_iterator_int__false_,
    mut init: i32,
) -> i32 {
    let first: Value<std___cpp2rust_deque_iterator_int__false_> = Rc::new(RefCell::new(first));
    let last: Value<std___cpp2rust_deque_iterator_int__false_> = Rc::new(RefCell::new(last));
    'loop_: while ({
        operator_ne_1(
            LvalueRef::bind(first.as_pointer()),
            LvalueRef::bind(last.as_pointer()),
        )
    }) {
        'for_body: {
            init = (init
                + (({
                    std___cpp2rust_deque_iterator_int__false_::operator_deref(LvalueRef::bind(
                        first.as_pointer(),
                    ))
                })
                .as_pointer()
                .read()));
        }
        std___cpp2rust_deque_iterator_int__false_::operator_inc_7(LvalueRef::bind(
            first.as_pointer(),
        ));
    }
    return init;
}
impl AdditionAssignment<isize, LvalueRef<Self>, LvalueRef<Const<isize>>>
    for std___cpp2rust_deque_iterator_int__false_
{
    type AdditionAssignmentResult = LvalueRef<Self>;
    fn addition_assignment(a: LvalueRef<Self>, b: LvalueRef<Const<isize>>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        let b = b.const_cast();
        LvalueRef::bind(
            ({ Self::operator_add_assign(LvalueRef::bind((a).clone()), ((b.read()) as isize)) })
                .as_pointer(),
        )
    }
}
impl SubtractionAssignment<isize, LvalueRef<Self>, LvalueRef<Const<isize>>>
    for std___cpp2rust_deque_iterator_int__false_
{
    type SubtractionAssignmentResult = LvalueRef<Self>;
    fn subtraction_assignment(a: LvalueRef<Self>, b: LvalueRef<Const<isize>>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        let b = b.const_cast();
        LvalueRef::bind(
            ({ Self::operator_sub_assign(LvalueRef::bind((a).clone()), ((b.read()) as isize)) })
                .as_pointer(),
        )
    }
}
impl Addition<isize, LvalueRef<Const<Self>>, LvalueRef<Const<isize>>>
    for std___cpp2rust_deque_iterator_int__false_
{
    type AdditionResult = Self;
    fn addition(__return: Ptr<Self>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<isize>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return
            .write(({ Self::operator_add(LvalueRef::bind((a).clone()), ((b.read()) as isize)) }));
    }
}
impl Subtraction<isize, LvalueRef<Const<Self>>, LvalueRef<Const<isize>>>
    for std___cpp2rust_deque_iterator_int__false_
{
    type SubtractionResult = Self;
    fn subtraction(__return: Ptr<Self>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<isize>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return
            .write(({ Self::operator_sub(LvalueRef::bind((a).clone()), ((b.read()) as isize)) }));
    }
}
impl Subtraction<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std___cpp2rust_deque_iterator_int__false_
{
    type SubtractionResult = isize;
    fn subtraction(__return: Ptr<isize>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return.write(
            ({ operator_sub_23(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        );
    }
}
impl Subscripting<isize, LvalueRef<Const<Self>>, LvalueRef<Const<isize>>>
    for std___cpp2rust_deque_iterator_int__false_
{
    type SubscriptingResult = LvalueRef<i32>;
    fn subscripting(a: LvalueRef<Const<Self>>, b: LvalueRef<Const<isize>>) -> LvalueRef<i32> {
        let a = a.const_cast();
        let b = b.const_cast();
        LvalueRef::bind(
            ({ Self::operator_index(LvalueRef::bind((a).clone()), ((b.read()) as isize)) })
                .as_pointer(),
        )
    }
}
impl PrefixDecrement<LvalueRef<Self>> for std___cpp2rust_deque_iterator_int__false_ {
    type PrefixDecrementResult = LvalueRef<Self>;
    fn prefix_decrement(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_dec_9(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixDecrement<LvalueRef<Self>> for std___cpp2rust_deque_iterator_int__false_ {
    type PostfixDecrementResult = Self;
    fn postfix_decrement(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write(({ Self::operator_post_dec_10(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl Swappable for std___cpp2rust_deque_iterator_int__false_ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std___cpp2rust_deque_iterator_int__false_ {
    type IndirectionResult = LvalueRef<i32>;
    fn indirection(a: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let a = a.const_cast();
        LvalueRef::bind(({ Self::operator_deref(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std___cpp2rust_deque_iterator_int__false_ {
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_7(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std___cpp2rust_deque_iterator_int__false_ {
    type PostfixIncrementResult = Self;
    fn postfix_increment(__return: Ptr<Self>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write(({ Self::operator_post_inc_8(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl LessThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std___cpp2rust_deque_iterator_int__false_
{
    type Result = bool;
    fn less(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return.write(
            ({ operator_lt_26(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        );
    }
}
impl GreaterThanComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std___cpp2rust_deque_iterator_int__false_
{
    type GreaterResult = bool;
    fn greater(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return.write(
            ({ operator_gt_27(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        );
    }
}
impl LessEqualComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std___cpp2rust_deque_iterator_int__false_
{
    type LessEqualResult = bool;
    fn less_equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return.write(
            ({ operator_le_28(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        );
    }
}
impl GreaterEqualComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std___cpp2rust_deque_iterator_int__false_
{
    type GreaterEqualResult = bool;
    fn greater_equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return.write(
            ({ operator_ge_29(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        );
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for std___cpp2rust_deque_iterator_int__false_ {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Cpp17EqualityComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std___cpp2rust_deque_iterator_int__false_
{
    type EqualResult = bool;
    fn equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return.write(
            ({ operator_eq_24(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }),
        );
    }
}
impl NotEqualComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std___cpp2rust_deque_iterator_int__false_
{
    type NotEqualResult = bool;
    fn not_equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return
            .write(({ operator_ne_1(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }));
    }
}
impl Constructor<()> for std___cpp2rust_deque_iterator_int__false_ {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Constructor<(RvalueRef<Self>,)> for std___cpp2rust_deque_iterator_int__false_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
impl CopyAssignable for std_deque_int__std_allocator_int__ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!("std_deque_int__std_allocator_int__::copy_assign is never defined")
    }
}
impl CopyAssignable for std_deque_std_basic_string_char___std_allocator_std_basic_string_char___ {
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::copy_assign is never defined"
        )
    }
}
impl MoveAssignable for std_deque_std_basic_string_char___std_allocator_std_basic_string_char___ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_deque_std_basic_string_char___std_allocator_std_basic_string_char___::move_assign is never defined"
        )
    }
}
pub fn __cpp2rust_init_globals() {}
