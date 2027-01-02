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
#[derive(Clone, VaArg, CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Node {
    pub value: i32,
    pub children: CxxVector<Node>,
}
impl Node {
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Node>) {
        let _a0 = _a0.as_ptr() as *mut Node;
        (&raw mut (*this).value).write((*_a0).value);
        Constructor::construct(
            &raw mut (*this).children,
            ((&mut (*_a0).children).bind_rvalue(),),
        );
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).value).write(0);
        Constructor::construct(&raw mut (*this).children, ());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
pub struct Even {
    pub next: CxxVector<Odd>,
}
impl Even {
    pub unsafe fn constructor_2(this: *mut Self, _a0: LvalueRef<Const<Even>>) {
        let _a0 = _a0.as_ptr() as *const Even;
        Constructor::construct(&raw mut (*this).next, ((&(*_a0).next).bind_lvalue_const(),));
    }
    pub unsafe fn constructor_3(this: *mut Self, _a0: RvalueRef<Even>) {
        let _a0 = _a0.as_ptr() as *mut Even;
        Constructor::construct(&raw mut (*this).next, ((&mut (*_a0).next).bind_rvalue(),));
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        Constructor::construct(&raw mut (*this).next, ());
    }
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct Odd {
    pub copies: i32,
    pub next: CxxVector<Even>,
}
impl Odd {
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).copies).write(0);
        Constructor::construct(&raw mut (*this).next, ());
    }
    pub unsafe fn constructor_2(this: *mut Self, o: LvalueRef<Const<Odd>>) {
        let o = o.as_ptr() as *const Odd;
        (&raw mut (*this).copies).write(((*o).copies) + (1));
        Constructor::construct(&raw mut (*this).next, ((&(*o).next).bind_lvalue_const(),));
    }
}
pub unsafe fn sum_0(node: LvalueRef<Const<Node>>) -> i32 {
    let node = node.as_ptr() as *const Node;
    let mut result: i32 = (*node).value;
    {
        let mut __begin1: RandomAccessIterator<Node> = ((*node).children).begin();
        let mut __end1: RandomAccessIterator<Node> = ((*node).children).end();
        'loop_: for _ in Iterator::new(
            (&mut __begin1).bind_lvalue(),
            (&mut __end1).bind_lvalue_const(),
        ) {
            let child: *const Node =
                &(*((Indirection::indirection((&mut __begin1).bind_lvalue_const())).as_ptr()
                    as *const Node));
            result += sum_0(LvalueRef::bind(child));
        }
    }
    return result;
}
pub unsafe fn recursive_types_1() {
    object!(child, Node::constructor_1());
    child.value = 2;
    {
        temporary!(__tmp_0: Node = ZeroInitialization::zero_init());
        CxxVector::push_back(
            (&mut child.children).bind_lvalue(),
            (temporary!(__tmp_0, Node::constructor_1(&raw mut __tmp_0))).bind_rvalue(),
        )
    };
    (*(child.children).element(0_usize)).value = 5;
    object!(root, Node::constructor_1());
    CxxVector::push_back(
        (&mut root.children).bind_lvalue(),
        (&mut child).bind_lvalue_const(),
    );
    CxxVector::push_back(
        (&mut root.children).bind_lvalue(),
        (&mut child).bind_lvalue_const(),
    );
    let mut copy: Node = root.clone();
    let _dtor_copy = DestroyGuard::new(&raw mut copy);
    (*((*(copy.children).element(1_usize)).children).element(0_usize)).value = 10;
    assert!(
        ((sum_0(LvalueRef::bind(&root),)) == (14)) && ((sum_0(LvalueRef::bind(&copy),)) == (19))
    );
    object!(even, Even::constructor_1());
    {
        temporary!(__tmp_1: Odd = ZeroInitialization::zero_init());
        CxxVector::push_back(
            (&mut even.next).bind_lvalue(),
            (temporary!(__tmp_1, Odd::constructor_1(&raw mut __tmp_1))).bind_rvalue(),
        )
    };
    assert!(((*(even.next).element(0_usize)).copies) == (1));
    object!(other, Even::constructor_2(LvalueRef::bind(&even)));
    assert!(
        (((*(other.next).element(0_usize)).copies) == (2))
            && (((*(even.next).element(0_usize)).copies) == (1))
    );
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    object!(v1, CxxVector<CxxVector<i32>>, |v1| Constructor::construct(
        v1,
        ()
    ));
    object!(v2, CxxVector<i32>, |v2| Constructor::construct(
        v2,
        ((&mut (CxxInitializerList::new(&mut ([1,]) as *const i32, 1))).bind_parameter_object(),)
    ));
    CxxVector::push_back((&mut v1).bind_lvalue(), (&mut v2).bind_lvalue_const());
    assert!((*(*(v1).back()).at(0_usize)) == (1));
    recursive_types_1();
    return 0;
}
pub unsafe fn allocator_allocate_2(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut i32 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<i32>;
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_3(
    self_: LvalueRef<CxxAllocator<Node>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut Node {
    let self_ = self_.as_ptr() as *mut CxxAllocator<Node>;
    return <CxxAllocator<Node> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_4(
    self_: LvalueRef<CxxAllocator<Odd>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut Odd {
    let self_ = self_.as_ptr() as *mut CxxAllocator<Odd>;
    return <CxxAllocator<Odd> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_5(
    self_: LvalueRef<CxxAllocator<Even>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut Even {
    let self_ = self_.as_ptr() as *mut CxxAllocator<Even>;
    return <CxxAllocator<Even> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_6(
    self_: LvalueRef<CxxAllocator<CxxVector<i32>>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut CxxVector<i32> {
    let self_ = self_.as_ptr() as *mut CxxAllocator<CxxVector<i32>>;
    return <CxxAllocator<CxxVector<i32>> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_7(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub unsafe fn allocator_max_size_8(_a0: LvalueRef<Const<CxxAllocator<Node>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<Node>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<Node>() as u64) as usize;
}
pub unsafe fn allocator_max_size_9(_a0: LvalueRef<Const<CxxAllocator<Odd>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<Odd>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<Odd>() as u64) as usize;
}
pub unsafe fn allocator_max_size_10(_a0: LvalueRef<Const<CxxAllocator<Even>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<Even>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<Even>() as u64) as usize;
}
pub unsafe fn allocator_max_size_11(_a0: LvalueRef<Const<CxxAllocator<CxxVector<i32>>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<CxxVector<i32>>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<CxxVector<i32>>() as u64) as usize;
}
pub unsafe fn allocator_construct_12(
    _a0: LvalueRef<CxxAllocator<Node>>,
    mut object: *mut Node,
    args: LvalueRef<Const<Node>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Node>;
    let args = args.as_ptr() as *const Node;
    {
        let __p: *mut Node = (object as *mut ::libc::c_void).cast();
        (__p).write((*args).clone());
        __p
    };
}
pub unsafe fn allocator_construct_13(
    _a0: LvalueRef<CxxAllocator<Odd>>,
    mut object: *mut Odd,
    args: LvalueRef<Const<Odd>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Odd>;
    let args = args.as_ptr() as *const Odd;
    {
        let __p: *mut Odd = (object as *mut ::libc::c_void).cast();
        Odd::constructor_2(__p, LvalueRef::bind(args));
        __p
    };
}
pub unsafe fn allocator_construct_14(
    _a0: LvalueRef<CxxAllocator<Even>>,
    mut object: *mut Even,
    args: LvalueRef<Const<Even>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Even>;
    let args = args.as_ptr() as *const Even;
    {
        let __p: *mut Even = (object as *mut ::libc::c_void).cast();
        Even::constructor_2(__p, LvalueRef::bind(args));
        __p
    };
}
pub unsafe fn allocator_construct_15(
    _a0: LvalueRef<CxxAllocator<Node>>,
    mut object: *mut Node,
    args: RvalueRef<Node>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Node>;
    let args = args.as_ptr() as *mut Node;
    {
        let __p: *mut Node = (object as *mut ::libc::c_void).cast();
        Node::constructor_3(__p, RvalueRef::bind(args));
        __p
    };
}
pub unsafe fn allocator_construct_16(
    _a0: LvalueRef<CxxAllocator<Odd>>,
    mut object: *mut Odd,
    args: RvalueRef<Odd>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Odd>;
    let args = args.as_ptr() as *mut Odd;
    {
        let __p: *mut Odd = (object as *mut ::libc::c_void).cast();
        Odd::constructor_2(__p, LvalueRef::bind(args));
        __p
    };
}
pub unsafe fn allocator_construct_17(
    _a0: LvalueRef<CxxAllocator<i32>>,
    mut object: *mut i32,
    args: LvalueRef<Const<i32>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
    let args = args.as_ptr() as *const i32;
    {
        let __p: *mut i32 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_18(
    _a0: LvalueRef<CxxAllocator<CxxVector<i32>>>,
    mut object: *mut CxxVector<i32>,
    args: LvalueRef<Const<CxxVector<i32>>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<CxxVector<i32>>;
    let args = args.as_ptr() as *const CxxVector<i32>;
    {
        let __p: *mut CxxVector<i32> = (object as *mut ::libc::c_void).cast();
        Constructor::construct(__p, ((args).bind_lvalue_const(),));
        __p
    };
}
pub unsafe fn allocator_construct_19(
    _a0: LvalueRef<CxxAllocator<Even>>,
    mut object: *mut Even,
    args: RvalueRef<Even>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Even>;
    let args = args.as_ptr() as *mut Even;
    {
        let __p: *mut Even = (object as *mut ::libc::c_void).cast();
        Even::constructor_3(__p, RvalueRef::bind(args));
        __p
    };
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
    _a0: LvalueRef<CxxAllocator<CxxVector<i32>>>,
    mut object: *mut CxxVector<i32>,
    args: RvalueRef<CxxVector<i32>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<CxxVector<i32>>;
    let args = args.as_ptr() as *mut CxxVector<i32>;
    {
        let __p: *mut CxxVector<i32> = (object as *mut ::libc::c_void).cast();
        Constructor::construct(__p, ((args).bind_rvalue(),));
        __p
    };
}
pub unsafe fn allocator_destroy_22(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
}
pub unsafe fn allocator_destroy_23(_a0: LvalueRef<CxxAllocator<Node>>, mut object: *mut Node) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Node>;
    Destructible::destroy(ReferenceBinding::bind_lvalue(object));
}
pub unsafe fn allocator_destroy_24(_a0: LvalueRef<CxxAllocator<Odd>>, mut object: *mut Odd) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Odd>;
    Destructible::destroy(ReferenceBinding::bind_lvalue(object));
}
pub unsafe fn allocator_destroy_25(_a0: LvalueRef<CxxAllocator<Even>>, mut object: *mut Even) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<Even>;
    Destructible::destroy(ReferenceBinding::bind_lvalue(object));
}
pub unsafe fn allocator_destroy_26(
    _a0: LvalueRef<CxxAllocator<CxxVector<i32>>>,
    mut object: *mut CxxVector<i32>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<CxxVector<i32>>;
    Destructible::destroy(ReferenceBinding::bind_lvalue(object));
}
pub unsafe fn allocator_operator_EqualEqual_27(
    _a0: LvalueRef<Const<CxxAllocator<Node>>>,
    _a1: LvalueRef<Const<CxxAllocator<Node>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<Node>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<Node>;
    return true;
}
pub unsafe fn allocator_operator_EqualEqual_28(
    _a0: LvalueRef<Const<CxxAllocator<Odd>>>,
    _a1: LvalueRef<Const<CxxAllocator<Odd>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<Odd>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<Odd>;
    return true;
}
pub unsafe fn allocator_operator_EqualEqual_29(
    _a0: LvalueRef<Const<CxxAllocator<Even>>>,
    _a1: LvalueRef<Const<CxxAllocator<Even>>>,
) -> bool {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<Even>;
    let _a1 = _a1.as_ptr() as *const CxxAllocator<Even>;
    return true;
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Node {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        __return.write((*args).clone());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Odd {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        Odd::constructor_2(__return, LvalueRef::bind(args));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Even {
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *const Self;
        Even::constructor_2(__return, LvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Node {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        Node::constructor_3(__return, RvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Odd {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        Odd::constructor_2(__return, LvalueRef::bind(args));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Even {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_ptr() as *mut Self;
        Even::constructor_3(__return, RvalueRef::bind(args));
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
