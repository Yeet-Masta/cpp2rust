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
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct Foo {
    #[offset(0)]
    pub v: i32,
    #[offset(4)]
    pub w: i32,
}
impl Foo {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Foo {
    fn default() -> Self {
        { Foo { v: 0_i32, w: 7 } }
    }
}
pub fn test_0() {
    object!(mut v, CxxVector<Foo>, |v| CxxVector::construct(
        v,
        (1_usize,)
    ));
    field!((v).element(0_usize), v).write(5);
    field!((v).element(0_usize), w).write(9);
    CxxVector::resize(&mut v, 0_usize);
    CxxVector::resize(&mut v, 2_usize);
    assert!(
        (field!((v).element(0_usize), v).read() == 0)
            && (field!((v).element(0_usize), w).read() == 7)
    );
    assert!(
        (field!((v).element(1_usize), v).read() == 0)
            && (field!((v).element(1_usize), w).read() == 7)
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Clone, CppRecord, VaArg, TriviallyDefaultConstructible, Destructible, TriviallyDestructible,
)]
#[byte_size(4)]
pub struct p18_copy_insertable_only_Fixed {
    #[offset(0)]
    pub v: i32,
}
impl p18_copy_insertable_only_Fixed {
    pub fn copy_assign(
        this: LvalueRef<Self>,
        _a0: LvalueRef<Const<p18_copy_insertable_only_Fixed>>,
    ) {
        let this = this.as_pointer();
        let _a0 = _a0.const_cast();
        assert!(false);
    }
}
impl CopyAssignable for p18_copy_insertable_only_Fixed {
    fn copy_assign(this: LvalueRef<Self>, src: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        p18_copy_insertable_only_Fixed::copy_assign(
            this.clone(),
            LvalueRef::bind(src.const_cast()),
        );
        this
    }
}
impl MoveAssignable for p18_copy_insertable_only_Fixed {
    fn move_assign(this: LvalueRef<Self>, src: RvalueRef<Self>) -> LvalueRef<Self> {
        p18_copy_insertable_only_Fixed::copy_assign(
            this.clone(),
            LvalueRef::bind(src.as_pointer()),
        );
        this
    }
}
pub fn test_1() {
    object!(v, CxxVector<p18_copy_insertable_only_Fixed>, |v| {
        CxxVector::construct(
            v.clone(),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                (Rc::new(RefCell::new(Box::<[_]>::from([
                    p18_copy_insertable_only_Fixed { v: 1 },
                ]))))
                .decay(),
                1,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        )
    });
    CxxVector::resize_value(
        (v.as_pointer()).bind_lvalue(),
        4_usize,
        ({ (*v.borrow()).element(0_usize) }).bind_lvalue_const(),
    );
    assert!({ (*v.borrow()).size() == 4_usize });
    {
        let __begin1: Value<RandomAccessIterator<p18_copy_insertable_only_Fixed>> =
            Rc::new(RefCell::new((*v.borrow()).begin()));
        let __end1: Value<RandomAccessIterator<p18_copy_insertable_only_Fixed>> =
            Rc::new(RefCell::new((*v.borrow()).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let f: Ptr<p18_copy_insertable_only_Fixed> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            assert!(field!(f, v).read() == 1);
        }
    }
    CxxVector::resize_value(
        (v.as_pointer()).bind_lvalue(),
        2_usize,
        ((Rc::new(RefCell::new(p18_copy_insertable_only_Fixed { v: 9 }))).as_pointer())
            .bind_lvalue_const(),
    );
    assert!({
        ((*v.borrow()).size() == 2_usize)
            && (field!({ (*v.borrow()).element(1_usize) }, v).read() == 1)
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
    return 0;
}
pub fn allocator_allocate_2(
    self_: LvalueRef<CxxAllocator<Foo>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<Foo> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<Foo> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_allocate_3(
    self_: LvalueRef<CxxAllocator<p18_copy_insertable_only_Fixed>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<p18_copy_insertable_only_Fixed> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<p18_copy_insertable_only_Fixed> as Cpp17Allocator>::allocate(
        ((self_).clone()).bind_lvalue(),
        n,
    );
}
pub fn allocator_max_size_4(_a0: LvalueRef<Const<CxxAllocator<Foo>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(8usize as u64)
        as usize;
}
pub fn allocator_max_size_5(
    _a0: LvalueRef<Const<CxxAllocator<p18_copy_insertable_only_Fixed>>>,
) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(4usize as u64)
        as usize;
}
pub fn allocator_construct_6(_a0: LvalueRef<CxxAllocator<Foo>>, mut object: Ptr<Foo>) {
    let _a0 = _a0.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Foo>();
        (__p.clone()).write(<Foo>::default());
        __p
    };
}
pub fn allocator_construct_7(
    _a0: LvalueRef<CxxAllocator<Foo>>,
    mut object: Ptr<Foo>,
    args: RvalueRef<Foo>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Foo>();
        (__p.clone()).write(*args.upgrade().deref());
        __p
    };
}
pub fn allocator_construct_8(
    _a0: LvalueRef<CxxAllocator<p18_copy_insertable_only_Fixed>>,
    mut object: Ptr<p18_copy_insertable_only_Fixed>,
    args: LvalueRef<Const<p18_copy_insertable_only_Fixed>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<p18_copy_insertable_only_Fixed>();
        (__p.clone()).write((*args.upgrade().deref()).clone());
        __p
    };
}
pub fn allocator_construct_9(
    _a0: LvalueRef<CxxAllocator<p18_copy_insertable_only_Fixed>>,
    mut object: Ptr<p18_copy_insertable_only_Fixed>,
    args: RvalueRef<p18_copy_insertable_only_Fixed>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<p18_copy_insertable_only_Fixed>();
        (__p.clone()).write((*args.upgrade().deref()).clone());
        __p
    };
}
pub fn allocator_destroy_10(_a0: LvalueRef<CxxAllocator<Foo>>, mut object: Ptr<Foo>) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_11(
    _a0: LvalueRef<CxxAllocator<p18_copy_insertable_only_Fixed>>,
    mut object: Ptr<p18_copy_insertable_only_Fixed>,
) {
    let _a0 = _a0.as_pointer();
}
impl Constructor<()> for Foo {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Constructor<(RvalueRef<Self>,)> for Foo {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for p18_copy_insertable_only_Fixed {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write((*args.upgrade().deref()).clone());
    }
}
impl Constructor<(RvalueRef<Self>,)> for p18_copy_insertable_only_Fixed {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write((*args.upgrade().deref()).clone());
    }
}
pub fn __cpp2rust_init_globals() {}
