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
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct Node {
    #[offset(0)]
    pub value: i32,
    #[offset(8)]
    #[byte_size(24)]
    pub children: CxxVector<Node>,
}
impl Node {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Node>) {
        let _a0 = _a0.as_pointer();
        field!(this, value).write({ (*_a0.upgrade().deref()).value });
        CxxVector::construct(
            field_ptr!(this, children),
            ((field_ptr!(_a0, children)).bind_rvalue(),),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, value).write(0);
        CxxVector::construct(field_ptr!(this, children), ());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct Even {
    #[offset(0)]
    #[byte_size(24)]
    pub next: CxxVector<Odd>,
}
impl Even {
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Even>>) {
        let _a0 = _a0.const_cast();
        CxxVector::construct(
            field_ptr!(this, next),
            ((field_ptr!(_a0, next)).bind_lvalue_const(),),
        );
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Even>) {
        let _a0 = _a0.as_pointer();
        CxxVector::construct(
            field_ptr!(this, next),
            ((field_ptr!(_a0, next)).bind_rvalue(),),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        CxxVector::construct(field_ptr!(this, next), ());
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(32)]
pub struct Odd {
    #[offset(0)]
    pub copies: i32,
    #[offset(8)]
    #[byte_size(24)]
    pub next: CxxVector<Even>,
}
impl Odd {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, copies).write(0);
        CxxVector::construct(field_ptr!(this, next), ());
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<Odd>>) {
        let o = o.const_cast();
        field!(this, copies).write(field!(o, copies).read() + 1);
        CxxVector::construct(
            field_ptr!(this, next),
            ((field_ptr!(o, next)).bind_lvalue_const(),),
        );
    }
}
pub fn sum_0(node: LvalueRef<Const<Node>>) -> i32 {
    let node = node.const_cast();
    let mut result: i32 = field!(node, value).read();
    {
        let __begin1: Value<RandomAccessIterator<Node>> =
            Rc::new(RefCell::new(((*node.upgrade().deref()).children).begin()));
        let __end1: Value<RandomAccessIterator<Node>> =
            Rc::new(RefCell::new(((*node.upgrade().deref()).children).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let child: Ptr<Node> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .const_cast();
            result += { sum_0(LvalueRef::bind((child).clone())) };
        }
    }
    return result;
}
pub fn recursive_types_1() {
    object!(child, Node::constructor_1());
    (*child.borrow_mut()).value = 2;
    {
        temporary!(__tmp_0: Value<Node > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back(
            (field_ptr!(child.as_pointer(), children)).bind_lvalue(),
            (temporary!(__tmp_0, Node::constructor_1(__tmp_0.as_pointer()))).bind_rvalue(),
        )
    };
    field!({ ((*child.borrow()).children).element(0_usize) }, value).write(5);
    object!(root, Node::constructor_1());
    CxxVector::push_back(
        (field_ptr!(root.as_pointer(), children)).bind_lvalue(),
        (child.as_pointer()).bind_lvalue_const(),
    );
    CxxVector::push_back(
        (field_ptr!(root.as_pointer(), children)).bind_lvalue(),
        (child.as_pointer()).bind_lvalue_const(),
    );
    let copy: Value<Node> = Rc::new(RefCell::new((*root.borrow()).clone()));
    let _dtor_copy = DestroyGuard::new(&copy);
    field!(
        {
            ((*({ ((*copy.borrow()).children).element(1_usize) })
                .upgrade()
                .deref())
            .children)
                .element(0_usize)
        },
        value
    )
    .write(10);
    assert!(
        (({ sum_0(LvalueRef::bind(root.as_pointer()),) }) == 14)
            && (({ sum_0(LvalueRef::bind(copy.as_pointer()),) }) == 19)
    );
    object!(even, Even::constructor_1());
    {
        temporary!(__tmp_1: Value<Odd > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back(
            (field_ptr!(even.as_pointer(), next)).bind_lvalue(),
            (temporary!(__tmp_1, Odd::constructor_1(__tmp_1.as_pointer()))).bind_rvalue(),
        )
    };
    assert!(field!({ ((*even.borrow()).next).element(0_usize) }, copies).read() == 1);
    object!(
        other,
        Even::constructor_2(LvalueRef::bind(even.as_pointer()))
    );
    assert!(
        (field!({ ((*other.borrow()).next).element(0_usize) }, copies).read() == 2)
            && (field!({ ((*even.borrow()).next).element(0_usize) }, copies).read() == 1)
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(
        mut v1,
        CxxVector<CxxVector<i32>>,
        |v1| CxxVector::construct(v1, ())
    );
    object!(v2, CxxVector<i32>, |v2| CxxVector::construct(
        v2.clone(),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([1,])))).decay(),
            1
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    CxxVector::push_back(&mut v1, (v2.as_pointer()).bind_lvalue_const());
    assert!((({ (*(v1).back().upgrade().deref()).at(0_usize) }).read()) == 1);
    {
        recursive_types_1()
    };
    return 0;
}
pub fn allocator_allocate_2(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<i32> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_allocate_3(
    self_: LvalueRef<CxxAllocator<Node>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<Node> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<Node> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_allocate_4(
    self_: LvalueRef<CxxAllocator<Odd>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<Odd> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<Odd> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_allocate_5(
    self_: LvalueRef<CxxAllocator<Even>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<Even> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<Even> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_allocate_6(
    self_: LvalueRef<CxxAllocator<CxxVector<i32>>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<CxxVector<i32>> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<CxxVector<i32>> as Cpp17Allocator>::allocate(
        ((self_).clone()).bind_lvalue(),
        n,
    );
}
pub fn allocator_max_size_7(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub fn allocator_max_size_8(_a0: LvalueRef<Const<CxxAllocator<Node>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(32usize as u64)
        as usize;
}
pub fn allocator_max_size_9(_a0: LvalueRef<Const<CxxAllocator<Odd>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(32usize as u64)
        as usize;
}
pub fn allocator_max_size_10(_a0: LvalueRef<Const<CxxAllocator<Even>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(24usize as u64)
        as usize;
}
pub fn allocator_max_size_11(_a0: LvalueRef<Const<CxxAllocator<CxxVector<i32>>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(24usize as u64)
        as usize;
}
pub fn allocator_construct_12(
    _a0: LvalueRef<CxxAllocator<Node>>,
    mut object: Ptr<Node>,
    args: LvalueRef<Const<Node>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Node>();
        (__p.clone()).write({ (*args.upgrade().deref()).clone() });
        __p
    };
}
pub fn allocator_construct_13(
    _a0: LvalueRef<CxxAllocator<Odd>>,
    mut object: Ptr<Odd>,
    args: LvalueRef<Const<Odd>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Odd>();
        Odd::constructor_2(__p.clone(), LvalueRef::bind((args).clone()));
        __p
    };
}
pub fn allocator_construct_14(
    _a0: LvalueRef<CxxAllocator<Even>>,
    mut object: Ptr<Even>,
    args: LvalueRef<Const<Even>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Even>();
        Even::constructor_2(__p.clone(), LvalueRef::bind((args).clone()));
        __p
    };
}
pub fn allocator_construct_15(
    _a0: LvalueRef<CxxAllocator<Node>>,
    mut object: Ptr<Node>,
    args: RvalueRef<Node>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Node>();
        Node::constructor_3(__p.clone(), RvalueRef::bind((args).clone()));
        __p
    };
}
pub fn allocator_construct_16(
    _a0: LvalueRef<CxxAllocator<Odd>>,
    mut object: Ptr<Odd>,
    args: RvalueRef<Odd>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Odd>();
        Odd::constructor_2(__p.clone(), LvalueRef::bind((args).clone()));
        __p
    };
}
pub fn allocator_construct_17(
    _a0: LvalueRef<CxxAllocator<i32>>,
    mut object: Ptr<i32>,
    args: LvalueRef<Const<i32>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<i32>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_construct_18(
    _a0: LvalueRef<CxxAllocator<CxxVector<i32>>>,
    mut object: Ptr<CxxVector<i32>>,
    args: LvalueRef<Const<CxxVector<i32>>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<CxxVector<i32>>();
        CxxVector::construct(__p.clone(), (((args).clone()).bind_lvalue_const(),));
        __p
    };
}
pub fn allocator_construct_19(
    _a0: LvalueRef<CxxAllocator<Even>>,
    mut object: Ptr<Even>,
    args: RvalueRef<Even>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Even>();
        Even::constructor_3(__p.clone(), RvalueRef::bind((args).clone()));
        __p
    };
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
    _a0: LvalueRef<CxxAllocator<CxxVector<i32>>>,
    mut object: Ptr<CxxVector<i32>>,
    args: RvalueRef<CxxVector<i32>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<CxxVector<i32>>();
        CxxVector::construct(__p.clone(), (((args).clone()).bind_rvalue(),));
        __p
    };
}
pub fn allocator_destroy_22(_a0: LvalueRef<CxxAllocator<i32>>, mut object: Ptr<i32>) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_23(_a0: LvalueRef<CxxAllocator<Node>>, mut object: Ptr<Node>) {
    let _a0 = _a0.as_pointer();
    Destructible::destroy(ReferenceBinding::bind_lvalue((object).clone()));
}
pub fn allocator_destroy_24(_a0: LvalueRef<CxxAllocator<Odd>>, mut object: Ptr<Odd>) {
    let _a0 = _a0.as_pointer();
    Destructible::destroy(ReferenceBinding::bind_lvalue((object).clone()));
}
pub fn allocator_destroy_25(_a0: LvalueRef<CxxAllocator<Even>>, mut object: Ptr<Even>) {
    let _a0 = _a0.as_pointer();
    Destructible::destroy(ReferenceBinding::bind_lvalue((object).clone()));
}
pub fn allocator_destroy_26(
    _a0: LvalueRef<CxxAllocator<CxxVector<i32>>>,
    mut object: Ptr<CxxVector<i32>>,
) {
    let _a0 = _a0.as_pointer();
    Destructible::destroy(ReferenceBinding::bind_lvalue((object).clone()));
}
pub fn allocator_operator_EqualEqual_27(
    _a0: LvalueRef<Const<CxxAllocator<Node>>>,
    _a1: LvalueRef<Const<CxxAllocator<Node>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
pub fn allocator_operator_EqualEqual_28(
    _a0: LvalueRef<Const<CxxAllocator<Odd>>>,
    _a1: LvalueRef<Const<CxxAllocator<Odd>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
pub fn allocator_operator_EqualEqual_29(
    _a0: LvalueRef<Const<CxxAllocator<Even>>>,
    _a1: LvalueRef<Const<CxxAllocator<Even>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Node {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write({ (*args.upgrade().deref()).clone() });
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Odd {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        Odd::constructor_2(__return.clone(), LvalueRef::bind((args).clone()));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Even {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        Even::constructor_2(__return.clone(), LvalueRef::bind((args).clone()));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Node {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        Node::constructor_3(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Odd {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        Odd::constructor_2(__return.clone(), LvalueRef::bind((args).clone()));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Even {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        Even::constructor_3(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
pub fn __cpp2rust_init_globals() {}
