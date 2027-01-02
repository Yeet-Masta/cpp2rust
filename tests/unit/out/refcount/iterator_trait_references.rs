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
    let s: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"abcde")).to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_s = DestroyGuard::new(&s);
    object!(ci, RandomAccessIterator<i8>, |ci| Constructor::construct(
        ci.clone(),
        (
            ((Rc::new(RefCell::new(RandomAccessIterator::Vec(s.decay())))).as_pointer())
                .bind_lvalue_const(),
        )
    ));
    let r1: Ptr<i8> = {
        let __n: Value<isize> = Rc::new(RefCell::new(1_isize));
        Subscripting::subscripting(
            (ci.as_pointer()).bind_lvalue_const(),
            __n.as_pointer().bind_lvalue_const(),
        )
        .as_pointer()
    };
    let r2: Ptr<i8> = {
        let __n: Value<isize> = Rc::new(RefCell::new(2_isize));
        Subscripting::subscripting(
            (ci.as_pointer()).bind_lvalue_const(),
            __n.as_pointer().bind_lvalue_const(),
        )
        .as_pointer()
    };
    let r3: Ptr<i8> = {
        let __n: Value<isize> = Rc::new(RefCell::new(3_isize));
        Subscripting::subscripting(
            (ci.as_pointer()).bind_lvalue_const(),
            __n.as_pointer().bind_lvalue_const(),
        )
        .as_pointer()
    };
    object!(mut v, CxxVector<i32>, |v| CxxVector::construct(
        v,
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3,])))).decay(),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    object!(cv, RandomAccessIterator<i32>, |cv| Constructor::construct(
        cv.clone(),
        (((Rc::new(RefCell::new((v).begin()))).as_pointer()).bind_lvalue_const(),)
    ));
    let q: Ptr<i32> = {
        let __n: Value<isize> = Rc::new(RefCell::new(1_isize));
        Subscripting::subscripting(
            (cv.as_pointer()).bind_lvalue_const(),
            __n.as_pointer().bind_lvalue_const(),
        )
        .as_pointer()
    };
    let mut p: Ptr<i32> = {
        let __n: Value<isize> = Rc::new(RefCell::new(2_isize));
        Subscripting::subscripting(
            (cv.as_pointer()).bind_lvalue_const(),
            __n.as_pointer().bind_lvalue_const(),
        )
        .as_pointer()
    };
    (*s.borrow_mut())[1_usize] = 'B' as i8;
    (v).element(1_usize).write(20);
    printf!(
        b"%c %c %c %d %d\n",
        (r1.read()) as i32,
        (r2.read()) as i32,
        (r3.read()) as i32,
        q.read(),
        p.read()
    );
    0
}
pub fn allocator_allocate_0(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<i32> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_max_size_1(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub fn allocator_construct_2(
    _a0: LvalueRef<CxxAllocator<i32>>,
    mut object: Ptr<i32>,
    args: LvalueRef<Const<i32>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<i32>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_construct_3(
    _a0: LvalueRef<CxxAllocator<i32>>,
    mut object: Ptr<i32>,
    args: RvalueRef<i32>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<i32>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_destroy_4(_a0: LvalueRef<CxxAllocator<i32>>, mut object: Ptr<i32>) {
    let _a0 = _a0.as_pointer();
}
pub fn __cpp2rust_init_globals() {}
