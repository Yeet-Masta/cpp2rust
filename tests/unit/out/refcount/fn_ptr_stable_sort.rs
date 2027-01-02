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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Item {
    #[offset(0)]
    pub key: i32,
    #[offset(4)]
    pub value: i32,
}
pub fn Compare_0(a: LvalueRef<Const<Item>>, b: LvalueRef<Const<Item>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, key).read() } < { field!(b, key).read() };
}
pub fn CompareDesc_1(a: LvalueRef<Const<Item>>, b: LvalueRef<Const<Item>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, key).read() } > { field!(b, key).read() };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(mut v, CxxVector<Item>, |v| CxxVector::construct(v, ()));
    CxxVector::push_back(&mut v, Item { key: 3, value: 30 });
    CxxVector::push_back(&mut v, Item { key: 1, value: 10 });
    CxxVector::push_back(&mut v, Item { key: 2, value: 20 });
    stable_sort(
        ((Rc::new(RefCell::new((v).begin()))).as_pointer()).bind_parameter_object(),
        ((Rc::new(RefCell::new((v).end()))).as_pointer()).bind_parameter_object(),
        ((Rc::new(RefCell::new(FnPtr::<
            fn(LvalueRef<Const<Item>>, LvalueRef<Const<Item>>) -> bool,
        >::new(Compare_0))))
        .as_pointer())
        .bind_parameter_object(),
    );
    assert!(field!((v).element(0_usize), key).read() == 1);
    assert!(field!((v).element(1_usize), key).read() == 2);
    assert!(field!((v).element(2_usize), key).read() == 3);
    stable_sort(
        ((Rc::new(RefCell::new((v).begin()))).as_pointer()).bind_parameter_object(),
        ((Rc::new(RefCell::new((v).end()))).as_pointer()).bind_parameter_object(),
        ((Rc::new(RefCell::new(FnPtr::<
            fn(LvalueRef<Const<Item>>, LvalueRef<Const<Item>>) -> bool,
        >::new(CompareDesc_1))))
        .as_pointer())
        .bind_parameter_object(),
    );
    assert!(field!((v).element(0_usize), key).read() == 3);
    assert!(field!((v).element(1_usize), key).read() == 2);
    assert!(field!((v).element(2_usize), key).read() == 1);
    assert!({
        (Compare_0)(
            LvalueRef::bind((v).element(2_usize)),
            LvalueRef::bind((v).element(0_usize)),
        )
    });
    return 0;
}
pub fn allocator_allocate_2(
    self_: LvalueRef<CxxAllocator<Item>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<Item> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<Item> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_max_size_3(_a0: LvalueRef<Const<CxxAllocator<Item>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(8usize as u64)
        as usize;
}
pub fn allocator_construct_4(
    _a0: LvalueRef<CxxAllocator<Item>>,
    mut object: Ptr<Item>,
    args: RvalueRef<Item>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Item>();
        (__p.clone()).write(*args.upgrade().deref());
        __p
    };
}
pub fn allocator_destroy_5(_a0: LvalueRef<CxxAllocator<Item>>, mut object: Ptr<Item>) {
    let _a0 = _a0.as_pointer();
}
impl Constructor<(RvalueRef<Self>,)> for Item {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
pub fn __cpp2rust_init_globals() {}
