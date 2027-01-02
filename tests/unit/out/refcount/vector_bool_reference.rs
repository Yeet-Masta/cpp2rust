extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(mut v1, CxxVector<bool>, |v1| CxxVector::construct(
        v1,
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([true,])))).decay(),
            1
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    let mut r1: Ptr<bool> = (v1).element(0_usize);
    assert!((((v1).element(0_usize)).read()) && ((r1).read()));
    {
        (r1).write(false);
        (r1).clone()
    };
    assert!(!(((v1).element(0_usize)).read()));
    let it: Value<RandomAccessIterator<bool>> = Rc::new(RefCell::new((v1).begin()));
    let mut r2: Ptr<bool> =
        Indirection::indirection((it.as_pointer()).bind_lvalue_const()).as_pointer();
    {
        (r2).write(true);
        (r2).clone()
    };
    assert!(((v1).element(0_usize)).read());
    {
        temporary!(__tmp_1: Value<Ptr<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(
            __tmp_1 = Rc::new(RefCell::new((v1).element(0_usize)))
        ),)
        {
            (__tmp_0,) => {
                (*__tmp_0.upgrade().deref()).write(false);
                { (*__tmp_0.upgrade().deref()).clone() }
            }
        }
    };
    assert!(!(((v1).element(0_usize)).read()));
    {
        object!(mut v, CxxVector<bool>, |v| CxxVector::construct(
            v,
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                (Rc::new(RefCell::new(Box::<[_]>::from([false, false, false,])))).decay(),
                3
            ))))
            .as_pointer())
            .bind_parameter_object(),)
        ));
        let mut i: i32 = 0;
        let mut b: bool =
            (match ((Rc::new(RefCell::new((v).element(i.postfix_inc() as usize)))).as_pointer(),) {
                (__tmp_2,) => {
                    (*__tmp_2.upgrade().deref()).write(true);
                    { (*__tmp_2.upgrade().deref()).clone() }
                }
            })
            .read();
        assert!((b) && (i == 1));
    }
    return 0;
}
pub fn allocator_allocate_0(
    self_: LvalueRef<CxxAllocator<bool>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<bool> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<bool> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_max_size_1(_a0: LvalueRef<Const<CxxAllocator<bool>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<bool>() as u64) as usize;
}
pub fn allocator_construct_2(
    _a0: LvalueRef<CxxAllocator<bool>>,
    mut object: Ptr<bool>,
    args: LvalueRef<Const<bool>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<bool>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_construct_3(
    _a0: LvalueRef<CxxAllocator<bool>>,
    mut object: Ptr<bool>,
    args: RvalueRef<bool>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<bool>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_destroy_4(_a0: LvalueRef<CxxAllocator<bool>>, mut object: Ptr<bool>) {
    let _a0 = _a0.as_pointer();
}
pub fn __cpp2rust_init_globals() {}
