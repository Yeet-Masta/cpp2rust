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
    object!(x, CxxVector<bool>, |x| CxxVector::construct(
        x.clone(),
        (3_usize,)
    ));
    {
        temporary!(__tmp_1: Value<Ptr<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(
            __tmp_1 = Rc::new(RefCell::new({ (*x.borrow()).front() }))
        ),)
        {
            (__tmp_0,) => {
                (*__tmp_0.upgrade().deref()).write(true);
                { (*__tmp_0.upgrade().deref()).clone() }
            }
        }
    };
    {
        temporary!(__tmp_3: Value<Ptr<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(
            __tmp_3 = Rc::new(RefCell::new({ (*x.borrow()).back() }))
        ),)
        {
            (__tmp_2,) => {
                (*__tmp_2.upgrade().deref()).write(true);
                { (*__tmp_2.upgrade().deref()).clone() }
            }
        }
    };
    let mut r: Ptr<bool> = { (*x.borrow()).back() };
    let mut q: Ptr<bool> = { (*x.borrow()).front() };
    {
        (q).write(false);
        (q).clone()
    };
    let c: Ptr<CxxVector<bool>> = x.as_pointer();
    printf!(
        b"%d%d%d %d %d %d\n",
        (({ (*x.borrow()).element(0_usize) }).read()) as i32,
        (({ (*x.borrow()).element(1_usize) }).read()) as i32,
        (({ (*x.borrow()).element(2_usize) }).read()) as i32,
        if (*c.upgrade().deref()).front().read() {
            1
        } else {
            0
        },
        if (*c.upgrade().deref()).back().read() {
            1
        } else {
            0
        },
        if (r).read() { 1 } else { 0 }
    );
    if ({ (*x.borrow()).back() }).read() {
        {
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"yes")).to_c_u8_bytes();
            __bytes.push(b'\n');
            match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                true => __bytes.len() as i32,
                false => -1,
            }
        };
    }
    let mut b: bool = ({ (*x.borrow()).front() }).read();
    printf!(
        b"%d\n",
        ((b) || (!(({ (*x.borrow()).back() }).read()))) as i32
    );
    0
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
pub fn allocator_construct_2(_a0: LvalueRef<CxxAllocator<bool>>, mut object: Ptr<bool>) {
    let _a0 = _a0.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<bool>();
        (__p.clone()).write(false);
        __p
    };
}
pub fn allocator_destroy_3(_a0: LvalueRef<CxxAllocator<bool>>, mut object: Ptr<bool>) {
    let _a0 = _a0.as_pointer();
}
pub fn __cpp2rust_init_globals() {}
