extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static in_place_index_0: Value<std_in_place_index_t_0_> =
        Rc::new(RefCell::new(<std_in_place_index_t_0_>::default()));
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let c: Value<CxxAllocator<i32>> = Rc::new(RefCell::new(CxxAllocator::zero_init()));
    let _dtor_c = DestroyGuard::new(&c);
    printf!(
        b"%d\n",
        ((({ allocator_max_size_1(LvalueRef::bind(c.as_pointer()),) }) as usize)
            == <CxxAllocator<i32> as AllocatorTraits>::max_size(
                (c.as_pointer()).bind_lvalue_const()
            )) as i32
    );
    let a: Value<CxxAllocator<Vec<i8>>> = Rc::new(RefCell::new(CxxAllocator::zero_init()));
    let _dtor_a = DestroyGuard::new(&a);
    let mut p: Ptr<Vec<i8>> = <CxxAllocator<Vec<i8>> as Cpp17Allocator>::allocate(
        (a.as_pointer()).bind_lvalue(),
        2_usize,
    );
    {
        allocator_construct_2(
            LvalueRef::bind(a.as_pointer()),
            (p).clone(),
            Ptr::<i8>::from_string_literal(b"text"),
        )
    };
    {
        allocator_construct_3(
            LvalueRef::bind(a.as_pointer()),
            p.offset((1) as isize),
            LvalueRef::bind((p).clone()),
        )
    };
    printf!(
        b"%s %s %d\n",
        p.decay(),
        p.offset((1) as isize).decay(),
        ({
            {
                allocator_address_4(
                    LvalueRef::bind(a.as_pointer()),
                    LvalueRef::bind((p).clone()),
                )
            }
        } == { (p).clone() }) as i32
    );
    {
        allocator_destroy_5(LvalueRef::bind(a.as_pointer()), (p).clone())
    };
    {
        allocator_destroy_5(LvalueRef::bind(a.as_pointer()), p.offset((1) as isize))
    };
    <CxxAllocator<Vec<i8>> as Cpp17Allocator>::deallocate(
        (a.as_pointer()).bind_lvalue(),
        (p).clone(),
        2_usize,
    );
    let i: Value<i32> = Rc::new(RefCell::new(4));
    let b: Value<CxxAllocator<i32>> = Rc::new(RefCell::new(CxxAllocator::zero_init()));
    let _dtor_b = DestroyGuard::new(&b);
    printf!(
        b"%d\n",
        (({
            allocator_address_6(
                LvalueRef::bind(b.as_pointer()),
                LvalueRef::bind(i.as_pointer()),
            )
        }) == (i.as_pointer())) as i32
    );
    0
}
pub fn allocator_max_size_1(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub fn allocator_address_4(
    _a0: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    object: LvalueRef<Vec<i8>>,
) -> Ptr<Vec<i8>> {
    let _a0 = _a0.const_cast();
    let object = object.as_pointer();
    return (object).clone();
}
pub fn allocator_address_6(
    _a0: LvalueRef<Const<CxxAllocator<i32>>>,
    object: LvalueRef<Const<i32>>,
) -> Ptr<i32> {
    let _a0 = _a0.const_cast();
    let object = object.const_cast();
    return (object).clone();
}
pub fn allocator_construct_2(
    _a0: LvalueRef<CxxAllocator<Vec<i8>>>,
    mut object: Ptr<Vec<i8>>,
    args: Ptr<i8>,
) {
    let _a0 = _a0.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Vec<i8>>();
        (__p.clone()).write({
            let mut __bytes = (args).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
        __p
    };
}
pub fn allocator_construct_3(
    _a0: LvalueRef<CxxAllocator<Vec<i8>>>,
    mut object: Ptr<Vec<i8>>,
    args: LvalueRef<Vec<i8>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Vec<i8>>();
        (__p.clone()).write({ (*args.upgrade().deref()).clone() });
        __p
    };
}
pub fn allocator_destroy_5(_a0: LvalueRef<CxxAllocator<Vec<i8>>>, mut object: Ptr<Vec<i8>>) {
    let _a0 = _a0.as_pointer();
    Destructible::destroy(ReferenceBinding::bind_lvalue((object).clone()));
}
#[derive(
    Clone,
    Copy,
    Default,
    ByteRepr,
    VaArg,
    FnPtrArg,
    ZeroInitialization,
    Destructible,
    TriviallyDestructible,
)]
#[byte_size(1)]
pub struct std_in_place_index_t_0_;
pub fn __cpp2rust_init_globals() {
    let _ = in_place_index_0.with(|_| ());
}
