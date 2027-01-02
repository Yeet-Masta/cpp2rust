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
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(12)]
pub struct p2_push_back_nothrow_move_Element {
    #[offset(0)]
    pub value: i32,
    #[offset(4)]
    pub moves: i32,
    #[offset(8)]
    pub copies: i32,
}
impl p2_push_back_nothrow_move_Element {
    pub fn constructor_1(this: Ptr<Self>, mut value: i32) {
        field!(this, value).write(value);
        field!(this, moves).write(0);
        field!(this, copies).write(0);
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        other: LvalueRef<Const<p2_push_back_nothrow_move_Element>>,
    ) {
        let other = other.const_cast();
        field!(this, value).write(field!(other, value).read());
        field!(this, moves).write(field!(other, moves).read());
        field!(this, copies).write(field!(other, copies).read() + 1);
    }
    pub fn constructor_3(this: Ptr<Self>, other: RvalueRef<p2_push_back_nothrow_move_Element>) {
        let other = other.as_pointer();
        field!(this, value).write(field!(other, value).read());
        field!(this, moves).write(field!(other, moves).read() + 1);
        field!(this, copies).write(field!(other, copies).read());
    }
}
pub fn test_0() {
    object!(mut v, CxxVector<p2_push_back_nothrow_move_Element>, |v| {
        CxxVector::construct(v, ())
    });
    {
        temporary!(__tmp_0: Value<p2_push_back_nothrow_move_Element > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back(
            &mut v,
            (temporary!(
                __tmp_0,
                p2_push_back_nothrow_move_Element::constructor_1(__tmp_0.as_pointer(), 1)
            ))
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_1: Value<p2_push_back_nothrow_move_Element > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back(
            &mut v,
            (temporary!(
                __tmp_1,
                p2_push_back_nothrow_move_Element::constructor_1(__tmp_1.as_pointer(), 2)
            ))
            .bind_rvalue(),
        )
    };
    assert!(
        (field!((v).element(0_usize), value).read() == 1)
            && (field!((v).element(0_usize), moves).read() == 2)
            && (field!((v).element(0_usize), copies).read() == 0)
    );
    assert!(
        (field!((v).element(1_usize), value).read() == 2)
            && (field!((v).element(1_usize), moves).read() == 1)
            && (field!((v).element(1_usize), copies).read() == 0)
    );
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(12)]
pub struct p2_push_back_throwing_move_copyable_Element {
    #[offset(0)]
    pub value: i32,
    #[offset(4)]
    pub moves: i32,
    #[offset(8)]
    pub copies: i32,
}
impl p2_push_back_throwing_move_copyable_Element {
    pub fn constructor_1(this: Ptr<Self>, mut value: i32) {
        field!(this, value).write(value);
        field!(this, moves).write(0);
        field!(this, copies).write(0);
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        other: LvalueRef<Const<p2_push_back_throwing_move_copyable_Element>>,
    ) {
        let other = other.const_cast();
        field!(this, value).write(field!(other, value).read());
        field!(this, moves).write(field!(other, moves).read());
        field!(this, copies).write(field!(other, copies).read() + 1);
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        other: RvalueRef<p2_push_back_throwing_move_copyable_Element>,
    ) {
        let other = other.as_pointer();
        field!(this, value).write(field!(other, value).read());
        field!(this, moves).write(field!(other, moves).read() + 1);
        field!(this, copies).write(field!(other, copies).read());
    }
}
pub fn test_1() {
    object!(
        mut v,
        CxxVector<p2_push_back_throwing_move_copyable_Element>,
        |v| CxxVector::construct(v, ())
    );
    {
        temporary!(__tmp_2: Value<p2_push_back_throwing_move_copyable_Element > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back(
            &mut v,
            (temporary!(
                __tmp_2,
                p2_push_back_throwing_move_copyable_Element::constructor_1(__tmp_2.as_pointer(), 1)
            ))
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_3: Value<p2_push_back_throwing_move_copyable_Element > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back(
            &mut v,
            (temporary!(
                __tmp_3,
                p2_push_back_throwing_move_copyable_Element::constructor_1(__tmp_3.as_pointer(), 2)
            ))
            .bind_rvalue(),
        )
    };
    assert!(
        (field!((v).element(0_usize), value).read() == 1)
            && (field!((v).element(0_usize), moves).read() == 1)
            && (field!((v).element(0_usize), copies).read() == 1)
    );
    assert!(
        (field!((v).element(1_usize), value).read() == 2)
            && (field!((v).element(1_usize), moves).read() == 1)
            && (field!((v).element(1_usize), copies).read() == 0)
    );
}
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct p2_push_back_throwing_move_not_copyable_Element {
    #[offset(0)]
    pub value: i32,
    #[offset(4)]
    pub moves: i32,
}
impl p2_push_back_throwing_move_not_copyable_Element {
    pub fn constructor_1(this: Ptr<Self>, mut value: i32) {
        field!(this, value).write(value);
        field!(this, moves).write(0);
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        other: RvalueRef<p2_push_back_throwing_move_not_copyable_Element>,
    ) {
        let other = other.as_pointer();
        field!(this, value).write(field!(other, value).read());
        field!(this, moves).write(field!(other, moves).read() + 1);
    }
}
pub fn test_2() {
    object!(
        mut v,
        CxxVector<p2_push_back_throwing_move_not_copyable_Element>,
        |v| CxxVector::construct(v, ())
    );
    {
        temporary!(__tmp_4: Value<p2_push_back_throwing_move_not_copyable_Element > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back(
            &mut v,
            (temporary!(
                __tmp_4,
                p2_push_back_throwing_move_not_copyable_Element::constructor_1(
                    __tmp_4.as_pointer(),
                    1
                )
            ))
            .bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_5: Value<p2_push_back_throwing_move_not_copyable_Element > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back(
            &mut v,
            (temporary!(
                __tmp_5,
                p2_push_back_throwing_move_not_copyable_Element::constructor_1(
                    __tmp_5.as_pointer(),
                    2
                )
            ))
            .bind_rvalue(),
        )
    };
    assert!(
        (field!((v).element(0_usize), value).read() == 1)
            && (field!((v).element(0_usize), moves).read() == 2)
    );
    assert!(
        (field!((v).element(1_usize), value).read() == 2)
            && (field!((v).element(1_usize), moves).read() == 1)
    );
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(4)]
pub struct p2_push_back_vector_of_vectors_Element {
    #[offset(0)]
    pub copies: i32,
}
impl p2_push_back_vector_of_vectors_Element {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(
        this: Ptr<Self>,
        other: LvalueRef<Const<p2_push_back_vector_of_vectors_Element>>,
    ) {
        let other = other.const_cast();
        field!(this, copies).write(field!(other, copies).read() + 1);
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        other: RvalueRef<p2_push_back_vector_of_vectors_Element>,
    ) {
        let other = other.as_pointer();
        field!(this, copies).write(field!(other, copies).read());
    }
}
impl Default for p2_push_back_vector_of_vectors_Element {
    fn default() -> Self {
        { p2_push_back_vector_of_vectors_Element { copies: 0 } }
    }
}
pub fn test_3() {
    object!(
        inner,
        CxxVector<p2_push_back_vector_of_vectors_Element>,
        |inner| CxxVector::construct(inner.clone(), (1_usize,))
    );
    object!(
        mut v,
        CxxVector<CxxVector<p2_push_back_vector_of_vectors_Element>>,
        |v| CxxVector::construct(v, ())
    );
    CxxVector::push_back(&mut v, (inner.as_pointer()).bind_lvalue_const());
    CxxVector::push_back(&mut v, (inner.as_pointer()).bind_lvalue_const());
    assert!(
        field!(
            { (*(v).element(0_usize).upgrade().deref()).element(0_usize) },
            copies
        )
        .read()
            == 1
    );
    assert!(
        field!(
            { (*(v).element(1_usize).upgrade().deref()).element(0_usize) },
            copies
        )
        .read()
            == 1
    );
}
thread_local!(
    pub static destructions_4: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static assignments_5: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, MoveAssignable)]
#[byte_size(4)]
pub struct p5_erase_range_counts_Element {
    #[offset(0)]
    pub value: i32,
}
impl p5_erase_range_counts_Element {
    pub fn constructor_1(this: Ptr<Self>, mut value: i32) {
        field!(this, value).write(value);
    }
    pub fn constructor_2(this: Ptr<Self>, other: LvalueRef<Const<p5_erase_range_counts_Element>>) {
        let other = other.const_cast();
        field!(this, value).write(field!(other, value).read());
    }
}
impl CopyAssignable for p5_erase_range_counts_Element {
    fn copy_assign(
        this: LvalueRef<Self>,
        other: LvalueRef<Const<p5_erase_range_counts_Element>>,
    ) -> LvalueRef<p5_erase_range_counts_Element> {
        let this = this.as_pointer();
        let other = other.const_cast();
        field!(this, value).write(field!(other, value).read());
        (*assignments_5.with(Value::clone).borrow_mut()).prefix_inc();
        return LvalueRef::bind((this).clone());
    }
}
impl Destructible for p5_erase_range_counts_Element {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        (*destructions_4.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
pub fn test_6() {
    object!(v, CxxVector<p5_erase_range_counts_Element>, |v| {
        CxxVector::construct(v.clone(), ())
    });
    CxxVector::reserve((v.as_pointer()).bind_lvalue(), 5_usize);
    {
        let mut i: i32 = 0;
        'loop_: while i < 5 {
            'for_body: {
                {
                    temporary!(__tmp_6: Value<p5_erase_range_counts_Element > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    CxxVector::push_back(
                        (v.as_pointer()).bind_lvalue(),
                        (temporary!(
                            __tmp_6,
                            p5_erase_range_counts_Element::constructor_1(__tmp_6.as_pointer(), i)
                        ))
                        .bind_rvalue(),
                    )
                };
            }
            i.prefix_inc();
        }
    }
    destructions_4.with(|rc| *rc.borrow_mut() = 0);
    assignments_5.with(|rc| *rc.borrow_mut() = 0);
    {
        temporary!(__tmp_9: Value<RandomAccessIterator<p5_erase_range_counts_Element> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_8: Value<RandomAccessIterator<p5_erase_range_counts_Element> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_7: Value<RandomAccessIterator<p5_erase_range_counts_Element> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_12: Value<RandomAccessIterator<p5_erase_range_counts_Element> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_11: Value<RandomAccessIterator<p5_erase_range_counts_Element> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_10: Value<RandomAccessIterator<p5_erase_range_counts_Element> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::erase_range(
            (v.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_7,
                Constructor::construct(
                    __tmp_7.as_pointer(),
                    ((temporary!(__tmp_8, {
                        let __n: Value<isize> = Rc::new(RefCell::new(1_isize));
                        Addition::addition(
                            __tmp_8.as_pointer(),
                            (temporary!(__tmp_9 = Rc::new(RefCell::new((*v.borrow()).begin()))))
                                .bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                    }))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
            (temporary!(
                __tmp_10,
                Constructor::construct(
                    __tmp_10.as_pointer(),
                    ((temporary!(__tmp_11, {
                        let __n: Value<isize> = Rc::new(RefCell::new(3_isize));
                        Addition::addition(
                            __tmp_11.as_pointer(),
                            (temporary!(__tmp_12 = Rc::new(RefCell::new((*v.borrow()).begin()))))
                                .bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                    }))
                    .bind_lvalue_const(),)
                )
            ))
            .bind_parameter_object(),
        )
    };
    assert!(destructions_4.with(|rc| *rc.borrow()) == 2);
    assert!(assignments_5.with(|rc| *rc.borrow()) == 2);
    assert!({
        ((*v.borrow()).size() == 3_usize)
            && (field!({ (*v.borrow()).element(0_usize) }, value).read() == 0)
            && (field!({ (*v.borrow()).element(1_usize) }, value).read() == 3)
            && (field!({ (*v.borrow()).element(2_usize) }, value).read() == 4)
    });
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        test_0()
    };
    {
        test_1()
    };
    {
        test_2()
    };
    {
        test_3()
    };
    {
        test_6()
    };
    return 0;
}
pub fn allocator_allocate_7(
    self_: LvalueRef<CxxAllocator<p2_push_back_vector_of_vectors_Element>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<p2_push_back_vector_of_vectors_Element> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<p2_push_back_vector_of_vectors_Element> as Cpp17Allocator>::allocate(
        ((self_).clone()).bind_lvalue(),
        n,
    );
}
pub fn allocator_allocate_8(
    self_: LvalueRef<CxxAllocator<p2_push_back_nothrow_move_Element>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<p2_push_back_nothrow_move_Element> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<p2_push_back_nothrow_move_Element> as Cpp17Allocator>::allocate(
        ((self_).clone()).bind_lvalue(),
        n,
    );
}
pub fn allocator_allocate_9(
    self_: LvalueRef<CxxAllocator<p2_push_back_throwing_move_copyable_Element>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<p2_push_back_throwing_move_copyable_Element> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<p2_push_back_throwing_move_copyable_Element> as Cpp17Allocator>::allocate(
        ((self_).clone()).bind_lvalue(),
        n,
    );
}
pub fn allocator_allocate_10(
    self_: LvalueRef<CxxAllocator<p2_push_back_throwing_move_not_copyable_Element>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<p2_push_back_throwing_move_not_copyable_Element> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<p2_push_back_throwing_move_not_copyable_Element > as Cpp17Allocator>::allocate(((self_ ).clone()).bind_lvalue(),  n  ) ;
}
pub fn allocator_allocate_11(
    self_: LvalueRef<CxxAllocator<CxxVector<p2_push_back_vector_of_vectors_Element>>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<CxxVector<p2_push_back_vector_of_vectors_Element>> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<CxxVector<p2_push_back_vector_of_vectors_Element> > as Cpp17Allocator>::allocate(((self_ ).clone()).bind_lvalue(),  n  ) ;
}
pub fn allocator_allocate_12(
    self_: LvalueRef<CxxAllocator<p5_erase_range_counts_Element>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<p5_erase_range_counts_Element> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<p5_erase_range_counts_Element> as Cpp17Allocator>::allocate(
        ((self_).clone()).bind_lvalue(),
        n,
    );
}
pub fn allocator_max_size_13(
    _a0: LvalueRef<Const<CxxAllocator<p2_push_back_vector_of_vectors_Element>>>,
) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(4usize as u64)
        as usize;
}
pub fn allocator_max_size_14(
    _a0: LvalueRef<Const<CxxAllocator<p2_push_back_nothrow_move_Element>>>,
) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(12usize as u64)
        as usize;
}
pub fn allocator_max_size_15(
    _a0: LvalueRef<Const<CxxAllocator<p2_push_back_throwing_move_copyable_Element>>>,
) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(12usize as u64)
        as usize;
}
pub fn allocator_max_size_16(
    _a0: LvalueRef<Const<CxxAllocator<p2_push_back_throwing_move_not_copyable_Element>>>,
) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(8usize as u64)
        as usize;
}
pub fn allocator_max_size_17(
    _a0: LvalueRef<Const<CxxAllocator<CxxVector<p2_push_back_vector_of_vectors_Element>>>>,
) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(24usize as u64)
        as usize;
}
pub fn allocator_max_size_18(
    _a0: LvalueRef<Const<CxxAllocator<p5_erase_range_counts_Element>>>,
) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(4usize as u64)
        as usize;
}
pub fn allocator_construct_19(
    _a0: LvalueRef<CxxAllocator<p2_push_back_nothrow_move_Element>>,
    mut object: Ptr<p2_push_back_nothrow_move_Element>,
    args: RvalueRef<p2_push_back_nothrow_move_Element>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<p2_push_back_nothrow_move_Element>();
        p2_push_back_nothrow_move_Element::constructor_3(
            __p.clone(),
            RvalueRef::bind((args).clone()),
        );
        __p
    };
}
pub fn allocator_construct_20(
    _a0: LvalueRef<CxxAllocator<p2_push_back_throwing_move_copyable_Element>>,
    mut object: Ptr<p2_push_back_throwing_move_copyable_Element>,
    args: RvalueRef<p2_push_back_throwing_move_copyable_Element>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p =
            ((object).to_any()).reinterpret_cast::<p2_push_back_throwing_move_copyable_Element>();
        p2_push_back_throwing_move_copyable_Element::constructor_3(
            __p.clone(),
            RvalueRef::bind((args).clone()),
        );
        __p
    };
}
pub fn allocator_construct_21(
    _a0: LvalueRef<CxxAllocator<p2_push_back_throwing_move_copyable_Element>>,
    mut object: Ptr<p2_push_back_throwing_move_copyable_Element>,
    args: LvalueRef<Const<p2_push_back_throwing_move_copyable_Element>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p =
            ((object).to_any()).reinterpret_cast::<p2_push_back_throwing_move_copyable_Element>();
        p2_push_back_throwing_move_copyable_Element::constructor_2(
            __p.clone(),
            LvalueRef::bind((args).clone()),
        );
        __p
    };
}
pub fn allocator_construct_22(
    _a0: LvalueRef<CxxAllocator<p2_push_back_throwing_move_not_copyable_Element>>,
    mut object: Ptr<p2_push_back_throwing_move_not_copyable_Element>,
    args: RvalueRef<p2_push_back_throwing_move_not_copyable_Element>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any())
            .reinterpret_cast::<p2_push_back_throwing_move_not_copyable_Element>();
        p2_push_back_throwing_move_not_copyable_Element::constructor_3(
            __p.clone(),
            RvalueRef::bind((args).clone()),
        );
        __p
    };
}
pub fn allocator_construct_23(
    _a0: LvalueRef<CxxAllocator<p2_push_back_vector_of_vectors_Element>>,
    mut object: Ptr<p2_push_back_vector_of_vectors_Element>,
) {
    let _a0 = _a0.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<p2_push_back_vector_of_vectors_Element>();
        (__p.clone()).write(<p2_push_back_vector_of_vectors_Element>::default());
        __p
    };
}
pub fn allocator_construct_24(
    _a0: LvalueRef<CxxAllocator<CxxVector<p2_push_back_vector_of_vectors_Element>>>,
    mut object: Ptr<CxxVector<p2_push_back_vector_of_vectors_Element>>,
    args: LvalueRef<Const<CxxVector<p2_push_back_vector_of_vectors_Element>>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any())
            .reinterpret_cast::<CxxVector<p2_push_back_vector_of_vectors_Element>>();
        CxxVector::construct(__p.clone(), (((args).clone()).bind_lvalue_const(),));
        __p
    };
}
pub fn allocator_construct_25(
    _a0: LvalueRef<CxxAllocator<p5_erase_range_counts_Element>>,
    mut object: Ptr<p5_erase_range_counts_Element>,
    args: RvalueRef<p5_erase_range_counts_Element>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<p5_erase_range_counts_Element>();
        p5_erase_range_counts_Element::constructor_2(__p.clone(), LvalueRef::bind((args).clone()));
        __p
    };
}
pub fn allocator_construct_26(
    _a0: LvalueRef<CxxAllocator<p5_erase_range_counts_Element>>,
    mut object: Ptr<p5_erase_range_counts_Element>,
    args: LvalueRef<Const<p5_erase_range_counts_Element>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<p5_erase_range_counts_Element>();
        p5_erase_range_counts_Element::constructor_2(__p.clone(), LvalueRef::bind((args).clone()));
        __p
    };
}
pub fn allocator_construct_27(
    _a0: LvalueRef<CxxAllocator<CxxVector<p2_push_back_vector_of_vectors_Element>>>,
    mut object: Ptr<CxxVector<p2_push_back_vector_of_vectors_Element>>,
    args: RvalueRef<CxxVector<p2_push_back_vector_of_vectors_Element>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any())
            .reinterpret_cast::<CxxVector<p2_push_back_vector_of_vectors_Element>>();
        CxxVector::construct(__p.clone(), (((args).clone()).bind_rvalue(),));
        __p
    };
}
pub fn allocator_construct_28(
    _a0: LvalueRef<CxxAllocator<p2_push_back_vector_of_vectors_Element>>,
    mut object: Ptr<p2_push_back_vector_of_vectors_Element>,
    args: LvalueRef<Const<p2_push_back_vector_of_vectors_Element>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<p2_push_back_vector_of_vectors_Element>();
        p2_push_back_vector_of_vectors_Element::constructor_2(
            __p.clone(),
            LvalueRef::bind((args).clone()),
        );
        __p
    };
}
pub fn allocator_construct_29(
    _a0: LvalueRef<CxxAllocator<p2_push_back_vector_of_vectors_Element>>,
    mut object: Ptr<p2_push_back_vector_of_vectors_Element>,
    args: RvalueRef<p2_push_back_vector_of_vectors_Element>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<p2_push_back_vector_of_vectors_Element>();
        p2_push_back_vector_of_vectors_Element::constructor_3(
            __p.clone(),
            RvalueRef::bind((args).clone()),
        );
        __p
    };
}
pub fn allocator_destroy_30(
    _a0: LvalueRef<CxxAllocator<p2_push_back_vector_of_vectors_Element>>,
    mut object: Ptr<p2_push_back_vector_of_vectors_Element>,
) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_31(
    _a0: LvalueRef<CxxAllocator<p2_push_back_nothrow_move_Element>>,
    mut object: Ptr<p2_push_back_nothrow_move_Element>,
) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_32(
    _a0: LvalueRef<CxxAllocator<p2_push_back_throwing_move_copyable_Element>>,
    mut object: Ptr<p2_push_back_throwing_move_copyable_Element>,
) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_33(
    _a0: LvalueRef<CxxAllocator<p2_push_back_throwing_move_not_copyable_Element>>,
    mut object: Ptr<p2_push_back_throwing_move_not_copyable_Element>,
) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_34(
    _a0: LvalueRef<CxxAllocator<CxxVector<p2_push_back_vector_of_vectors_Element>>>,
    mut object: Ptr<CxxVector<p2_push_back_vector_of_vectors_Element>>,
) {
    let _a0 = _a0.as_pointer();
    Destructible::destroy(ReferenceBinding::bind_lvalue((object).clone()));
}
pub fn allocator_destroy_35(
    _a0: LvalueRef<CxxAllocator<p5_erase_range_counts_Element>>,
    mut object: Ptr<p5_erase_range_counts_Element>,
) {
    let _a0 = _a0.as_pointer();
    {
        <p5_erase_range_counts_Element as Destructible>::destroy(LvalueRef::bind((object).clone()))
    };
}
impl Constructor<(RvalueRef<Self>,)> for p2_push_back_nothrow_move_Element {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        p2_push_back_nothrow_move_Element::constructor_3(
            __return.clone(),
            RvalueRef::bind((args).clone()),
        );
    }
}
impl Constructor<(RvalueRef<Self>,)> for p2_push_back_throwing_move_copyable_Element {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        p2_push_back_throwing_move_copyable_Element::constructor_3(
            __return.clone(),
            RvalueRef::bind((args).clone()),
        );
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for p2_push_back_throwing_move_copyable_Element {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        p2_push_back_throwing_move_copyable_Element::constructor_2(
            __return.clone(),
            LvalueRef::bind((args).clone()),
        );
    }
}
impl Constructor<(RvalueRef<Self>,)> for p2_push_back_throwing_move_not_copyable_Element {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        p2_push_back_throwing_move_not_copyable_Element::constructor_3(
            __return.clone(),
            RvalueRef::bind((args).clone()),
        );
    }
}
impl Constructor<()> for p2_push_back_vector_of_vectors_Element {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Constructor<(RvalueRef<Self>,)> for p5_erase_range_counts_Element {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        p5_erase_range_counts_Element::constructor_2(
            __return.clone(),
            LvalueRef::bind((args).clone()),
        );
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for p5_erase_range_counts_Element {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        p5_erase_range_counts_Element::constructor_2(
            __return.clone(),
            LvalueRef::bind((args).clone()),
        );
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for p2_push_back_vector_of_vectors_Element {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        p2_push_back_vector_of_vectors_Element::constructor_2(
            __return.clone(),
            LvalueRef::bind((args).clone()),
        );
    }
}
impl Constructor<(RvalueRef<Self>,)> for p2_push_back_vector_of_vectors_Element {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        p2_push_back_vector_of_vectors_Element::constructor_3(
            __return.clone(),
            RvalueRef::bind((args).clone()),
        );
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = destructions_4.with(|_| ());
    let _ = assignments_5.with(|_| ());
}
