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
pub fn begin_0(arr_: Ptr<i32>) -> Ptr<i32> {
    return (arr_).clone();
}
impl V_intarr3arr_ {
    pub fn constructor_1_1(this: Ptr<Self>, t: Ptr<i32>) {
        field!(this, r).write((t.to_array(3)));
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
        return ({ begin_0(this.with(|__s| __s.r.clone()).decay()) });
    }
    pub fn base(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return this.with(|__s| __s.r.clone()).decay();
    }
}
pub fn test_aa_1() {
    let a: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3])));
    let mut p: Ptr<Box<[i32]>> = (a.as_pointer());
    index!(p, 1).write(7);
    printf!(b"%d ", (*a.borrow())[(1) as usize]);
    let mut q: Ptr<Box<[i32]>> = (a.as_pointer());
    index!(q, 2).write(8);
    object!(v, V_intarr3arr_::constructor_1_1(a.decay()));
    printf!(
        b"%d %d\n",
        ((({ V_intarr3arr_::begin(LvalueRef::bind(v.as_pointer()),) }).offset((1) as isize))
            .read()),
        (elem!(
            ({ V_intarr3arr_::base(LvalueRef::bind(v.as_pointer()),) }),
            2
        )
        .read())
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ test_aa_1() });
    return 0;
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {}
