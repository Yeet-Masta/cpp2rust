extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static destroyed_0: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyDefaultConstructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct Counted {
    #[offset(0)]
    pub v: i32,
}
impl Destructible for Counted {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        (*destroyed_0.with(Value::clone).borrow_mut()).postfix_inc();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct Holder {
    #[offset(0)]
    #[byte_size(24)]
    pub items: CxxVector<Counted>,
}
impl Holder {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Holder>) {
        let _a0 = _a0.as_pointer();
        CxxVector::construct(
            field_ptr!(this, items),
            ((field_ptr!(_a0, items)).bind_rvalue(),),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        CxxVector::construct(field_ptr!(this, items), ());
    }
}
pub fn test_1() {
    destroyed_0.with(|rc| *rc.borrow_mut() = 0);
    {
        object!(mut v, CxxVector<Counted>, |v| CxxVector::construct(
            v,
            (3_usize,)
        ));
        assert!(destroyed_0.with(|rc| *rc.borrow()) == 0);
    }
    assert!(destroyed_0.with(|rc| *rc.borrow()) == 3);
}
pub fn test_2() {
    {
        object!(h, Holder, |h| {
            CxxVector::construct(field_ptr!(h.clone(), items), (2_usize,));
        });
        destroyed_0.with(|rc| *rc.borrow_mut() = 0);
    }
    assert!(destroyed_0.with(|rc| *rc.borrow()) == 2);
}
pub fn test_3() {
    destroyed_0.with(|rc| *rc.borrow_mut() = 0);
    let mut p: Ptr<CxxVector<Counted>> = {
        let __p = Ptr::alloc(<CxxVector<Counted> as ZeroInitialization>::zero_init());
        CxxVector::construct(__p.clone(), (4_usize,));
        __p
    };
    assert!(destroyed_0.with(|rc| *rc.borrow()) == 0);
    Destructible::destroy(ReferenceBinding::bind_lvalue((p).clone()));
    assert!(destroyed_0.with(|rc| *rc.borrow()) == 4);
    libcc2rs::c_free((p).to_any());
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        test_1()
    };
    {
        test_2()
    };
    {
        test_3()
    };
    return 0;
}
pub fn allocator_allocate_4(
    self_: LvalueRef<CxxAllocator<Counted>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<Counted> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<Counted> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_max_size_5(_a0: LvalueRef<Const<CxxAllocator<Counted>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(4usize as u64)
        as usize;
}
pub fn allocator_construct_6(
    _a0: LvalueRef<CxxAllocator<Counted>>,
    mut object: Ptr<Counted>,
    args: LvalueRef<Const<Counted>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Counted>();
        (__p.clone()).write((*args.upgrade().deref()).clone());
        __p
    };
}
pub fn allocator_construct_7(_a0: LvalueRef<CxxAllocator<Counted>>, mut object: Ptr<Counted>) {
    let _a0 = _a0.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Counted>();
        (__p.clone()).write(<Counted>::default());
        __p
    };
}
pub fn allocator_construct_8(
    _a0: LvalueRef<CxxAllocator<Counted>>,
    mut object: Ptr<Counted>,
    args: RvalueRef<Counted>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Counted>();
        (__p.clone()).write((*args.upgrade().deref()).clone());
        __p
    };
}
pub fn allocator_destroy_9(_a0: LvalueRef<CxxAllocator<Counted>>, mut object: Ptr<Counted>) {
    let _a0 = _a0.as_pointer();
    {
        <Counted as Destructible>::destroy(LvalueRef::bind((object).clone()))
    };
}
pub fn allocator_operator_EqualEqual_10(
    _a0: LvalueRef<Const<CxxAllocator<Counted>>>,
    _a1: LvalueRef<Const<CxxAllocator<Counted>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Counted {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write((*args.upgrade().deref()).clone());
    }
}
impl Constructor<()> for Counted {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
impl Constructor<(RvalueRef<Self>,)> for Counted {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write((*args.upgrade().deref()).clone());
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = destroyed_0.with(|_| ());
}
