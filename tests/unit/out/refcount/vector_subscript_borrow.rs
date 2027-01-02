extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static next_0: Value<i32> = Rc::new(RefCell::new(0));
);
pub fn bump_1(mut v: Ptr<CxxVector<i32>>, mut x: i32) -> i32 {
    let __rhs = x;
    {
        ({ (*v.upgrade().deref()).element(0_usize) }).with_mut(|__v| *__v = *__v + __rhs)
    };
    return (*next_0.with(Value::clone).borrow_mut()).postfix_inc();
}
pub fn push_and_size_2(v: LvalueRef<CxxVector<i32>>) -> i32 {
    let v = v.as_pointer();
    CxxVector::push_back(((v).clone()).bind_lvalue(), 42);
    return ((*v.upgrade().deref()).size()) as i32;
}
pub fn at_after_push_3(mut v: Ptr<CxxVector<i32>>) -> i32 {
    return {
        let mut __tmp_0 = { (({ push_and_size_2(LvalueRef::bind((v).clone())) }) - 1) as usize };
        { (*v.upgrade().deref()).at(__tmp_0) }
    }
    .read();
}
pub fn conditional_receiver_4(mut first: bool) {
    object!(a, CxxVector<i32>, |a| CxxVector::construct(
        a.clone(),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3,])))).decay(),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    object!(b, CxxVector<i32>, |b| CxxVector::construct(
        b.clone(),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([4, 5,])))).decay(),
            2
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    assert!({
        (*if first {
            a.as_pointer()
        } else {
            b.as_pointer()
        }
        .upgrade()
        .deref())
        .size()
            == ((if first { 3 } else { 2 }) as usize)
    });
    ({
        (*if first {
            a.as_pointer()
        } else {
            b.as_pointer()
        }
        .upgrade()
        .deref())
        .at(0_usize)
    })
    .with_mut(|__v| __v.postfix_inc());
    ({
        (*if first {
            a.as_pointer()
        } else {
            b.as_pointer()
        }
        .upgrade()
        .deref())
        .back()
    })
    .write(9);
    assert!(
        ((({ (*a.borrow()).element(0_usize) }).read()) == (if first { 2 } else { 1 }))
            && ((({ (*b.borrow()).element(1_usize) }).read()) == (if first { 5 } else { 9 }))
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(v, CxxVector<i32>, |v| CxxVector::construct(
        v.clone(),
        (4_usize, 1)
    ));
    object!(mut items, CxxVector<u32>, |items| CxxVector::construct(
        items,
        (3_usize,)
    ));
    {
        let mut i: u32 = 0_u32;
        'loop_: while (i as usize) < (items).size() {
            'for_body: {
                let __rhs = (i).wrapping_mul(2_u32);
                (items).element(i as usize).write(__rhs);
            }
            i.prefix_inc();
        }
    }
    {
        match ({ 5_u32 }, { (items).element(1_usize) }) {
            (__tmp_1, __tmp_2) => __tmp_2.with_mut(|__tmp_2| {
                (*__tmp_2) = (*__tmp_2).wrapping_add(__tmp_1);
            }),
        }
    };
    (items).element(2_usize).with_mut(|__v| __v.postfix_inc());
    assert!(
        (((items).element(0_usize).read()) == 0_u32)
            && (((items).element(1_usize).read()) == 7_u32)
            && (((items).element(2_usize).read()) == 5_u32)
    );
    {
        let mut __tmp_3 = { (({ (*v.borrow()).element(0_usize) }).read()) as usize };
        { (*v.borrow()).element(__tmp_3) }
    }
    .write(3);
    let __rhs = (({ (*v.borrow()).element(1_usize) }).read()) + 4;
    {
        let mut __tmp_4 = { (({ (*v.borrow()).element(1_usize) }).read()) as usize };
        { (*v.borrow()).element(__tmp_4) }
    }
    .write(__rhs);
    assert!(
        ((({ (*v.borrow()).element(1_usize) }).read()) == 3)
            && ((({ (*v.borrow()).element(3_usize) }).read()) == 7)
    );
    let mut p: Ptr<i32> = { (*v.borrow()).element(0_usize) };
    ({ (*v.borrow()).element((p.read()) as usize) }).write(9);
    assert!((({ (*v.borrow()).element(1_usize) }).read()) == 9);
    {
        let mut __tmp_5 = { ({ bump_1(v.as_pointer(), 10) }) as usize };
        { (*v.borrow()).element(__tmp_5) }
    }
    .write(2);
    assert!((({ (*v.borrow()).element(0_usize) }).read()) == 2);
    assert!(
        (({ bump_1(v.as_pointer(), ({ (*v.borrow()).element(2_usize) }).read(),) }) == 1)
            && ((({ (*v.borrow()).element(0_usize) }).read()) == 3)
    );
    object!(pushed, CxxVector<i32>, |pushed| CxxVector::construct(
        pushed.clone(),
        ()
    ));
    assert!(({ at_after_push_3(pushed.as_pointer(),) }) == 42);
    assert!({
        (({
            let mut __tmp_6 =
                { (({ push_and_size_2(LvalueRef::bind(pushed.as_pointer())) }) - 2) as usize };
            { (*pushed.borrow()).at(__tmp_6) }
        }
        .read())
            == 42)
            && ((*pushed.borrow()).size() == 2_usize)
    });
    {
        conditional_receiver_4(true)
    };
    {
        conditional_receiver_4(false)
    };
    return 0;
}
pub fn allocator_allocate_5(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<i32> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_allocate_6(
    self_: LvalueRef<CxxAllocator<u32>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<u32> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<u32> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_max_size_7(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub fn allocator_max_size_8(_a0: LvalueRef<Const<CxxAllocator<u32>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<u32>() as u64) as usize;
}
pub fn allocator_construct_9(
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
pub fn allocator_construct_10(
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
pub fn allocator_construct_11(_a0: LvalueRef<CxxAllocator<u32>>, mut object: Ptr<u32>) {
    let _a0 = _a0.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<u32>();
        (__p.clone()).write(0_u32);
        __p
    };
}
pub fn allocator_destroy_12(_a0: LvalueRef<CxxAllocator<i32>>, mut object: Ptr<i32>) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_13(_a0: LvalueRef<CxxAllocator<u32>>, mut object: Ptr<u32>) {
    let _a0 = _a0.as_pointer();
}
pub fn __cpp2rust_init_globals() {
    let _ = next_0.with(|_| ());
}
