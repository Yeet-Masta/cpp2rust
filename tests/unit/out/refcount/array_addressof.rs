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
pub fn begin_1(arr_: Ptr<i32>) -> Ptr<i32> {
    return (arr_).clone();
}
impl V_intarr3arr_ {
    pub fn constructor_1_1(this: Ptr<Self>, t: Ptr<i32>) {
        field!(this, r).write(t.to_array(3));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct V_intarr3arr_ {
    #[offset(0)]
    #[byte_size(8)]
    pub r: Ptr<Box<[i32]>>,
}
impl V_intarr3arr_ {
    pub fn begin(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return { begin_1(field!(this, r).cloned().decay()) };
    }
    pub fn base(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return field!(this, r).cloned().decay();
    }
}
pub fn test_aa_2() {
    let a: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3])));
    let mut p: Ptr<Box<[i32]>> = a.as_pointer();
    index!(p, 1).write(7);
    printf!(b"%d ", (*a.borrow())[(1) as usize]);
    let mut q: Ptr<Box<[i32]>> = a.as_pointer();
    index!(q, 2).write(8);
    object!(v, V_intarr3arr_::constructor_1_1(a.decay()));
    printf!(
        b"%d %d\n",
        (({ V_intarr3arr_::begin(LvalueRef::bind(v.as_pointer()),) }).offset((1) as isize)).read(),
        elem!({ V_intarr3arr_::base(LvalueRef::bind(v.as_pointer()),) }, 2).read()
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        test_aa_2()
    };
    return 0;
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
