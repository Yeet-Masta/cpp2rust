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
        (2_usize,)
    ));
    assert!(
        (field!((v).element(0_usize), v).read() == 0)
            && (field!((v).element(0_usize), w).read() == 7)
    );
    assert!(
        (field!((v).element(1_usize), v).read() == 0)
            && (field!((v).element(1_usize), w).read() == 7)
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        test_0()
    };
    return 0;
}
pub fn allocator_allocate_1(
    self_: LvalueRef<CxxAllocator<Foo>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<Foo> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<Foo> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_max_size_2(_a0: LvalueRef<Const<CxxAllocator<Foo>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(8usize as u64)
        as usize;
}
pub fn allocator_construct_3(_a0: LvalueRef<CxxAllocator<Foo>>, mut object: Ptr<Foo>) {
    let _a0 = _a0.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Foo>();
        (__p.clone()).write(<Foo>::default());
        __p
    };
}
pub fn allocator_destroy_4(_a0: LvalueRef<CxxAllocator<Foo>>, mut object: Ptr<Foo>) {
    let _a0 = _a0.as_pointer();
}
impl Constructor<()> for Foo {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
pub fn __cpp2rust_init_globals() {}
