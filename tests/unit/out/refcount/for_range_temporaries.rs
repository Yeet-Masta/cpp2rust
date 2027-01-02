extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn sum_0(l: ParameterObject<CxxInitializerList<i32>>) -> i32 {
    let l = l.as_pointer();
    let mut s: i32 = 0;
    {
        let __begin1: Value<Ptr<i32>> = Rc::new(RefCell::new({ (*l.upgrade().deref()).begin() }));
        let __end1: Value<Ptr<i32>> = Rc::new(RefCell::new({ (*l.upgrade().deref()).end() }));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut x: i32 = (*__begin1.borrow()).read();
            s += x;
        }
    }
    return s;
}
pub fn mk_1(__return: Ptr<CxxVector<i32>>) {
    CxxVector::construct(
        __return.clone(),
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([4, 5])))).decay(),
            2,
        ))))
        .as_pointer())
        .bind_parameter_object(),),
    );
    return;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        temporary!(__tmp_1: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_0: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1: Ptr<CxxInitializerList<i32>> = temporary!(
            __tmp_0 = Rc::new(RefCell::new(CxxInitializerList::new(
                temporary!(__tmp_1 = Rc::new(RefCell::new(Box::<[_]>::from([5, 2, 8,])))).decay(),
                3
            )))
        );
        let __begin1: Value<Ptr<i32>> =
            Rc::new(RefCell::new({ (*__range1.upgrade().deref()).begin() }));
        let __end1: Value<Ptr<i32>> =
            Rc::new(RefCell::new({ (*__range1.upgrade().deref()).end() }));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut k: i32 = (*__begin1.borrow()).read();
            printf!(b"%d ", k);
        }
    }
    {
        temporary!(__tmp_3: Value<Box<[ Vec<i8> ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_2: Value<CxxInitializerList<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1: Ptr<CxxInitializerList<Vec<i8>>> = temporary!(
            __tmp_2 = Rc::new(RefCell::new(CxxInitializerList::new(
                temporary!(
                    __tmp_3 = Rc::new(RefCell::new(Box::<[_]>::from([
                        {
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"a")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        },
                        {
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"b")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        },
                    ])))
                )
                .decay(),
                2
            )))
        );
        let __begin1: Value<Ptr<Vec<i8>>> =
            Rc::new(RefCell::new({ (*__range1.upgrade().deref()).begin() }));
        let __end1: Value<Ptr<Vec<i8>>> =
            Rc::new(RefCell::new({ (*__range1.upgrade().deref()).end() }));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let s: Ptr<Vec<i8>> = (*__begin1.borrow()).clone();
            printf!(b"%s ", s.decay());
        }
    }
    {
        temporary!(__tmp_5: Value<Box<[ Ptr< i8 > ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_4: Value<CxxInitializerList<Ptr< i8 >> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1: Ptr<CxxInitializerList<Ptr<i8>>> = temporary!(
            __tmp_4 = Rc::new(RefCell::new(CxxInitializerList::new(
                temporary!(
                    __tmp_5 = Rc::new(RefCell::new(Box::<[_]>::from([
                        Ptr::<i8>::from_string_literal(b"x"),
                        Ptr::<i8>::from_string_literal(b"y"),
                    ])))
                )
                .decay(),
                2
            )))
        );
        let __begin1: Value<Ptr<Ptr<i8>>> =
            Rc::new(RefCell::new({ (*__range1.upgrade().deref()).begin() }));
        let __end1: Value<Ptr<Ptr<i8>>> =
            Rc::new(RefCell::new({ (*__range1.upgrade().deref()).end() }));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut s: Ptr<i8> = (*__begin1.borrow()).read();
            printf!(b"%s ", (s).clone());
        }
    }
    {
        temporary!(__tmp_6: Value<CxxVector<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1: Ptr<CxxVector<i32>> = temporary!(__tmp_6, { mk_1(__tmp_6.as_pointer(),) });
        let __begin1: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new((*__range1.upgrade().deref()).begin()));
        let __end1: Value<RandomAccessIterator<i32>> =
            Rc::new(RefCell::new((*__range1.upgrade().deref()).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut x: i32 =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer()
                    .read();
            printf!(b"%d ", x);
        }
    }
    temporary!(__tmp_7: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));
    let l: Value<CxxInitializerList<i32>> = Rc::new(RefCell::new(CxxInitializerList::new(
        temporary!(__tmp_7 = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3,])))).decay(),
        3,
    )));
    {
        let __begin1: Value<Ptr<i32>> = Rc::new(RefCell::new({ (*l.borrow()).begin() }));
        let __end1: Value<Ptr<i32>> = Rc::new(RefCell::new({ (*l.borrow()).end() }));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut i: i32 = (*__begin1.borrow()).read();
            printf!(b"%d ", i);
        }
    }
    {
        temporary!(__tmp_9: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_8: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_10: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d %d\n",
            {
                temporary!(
                    __tmp_8 = Rc::new(RefCell::new(CxxInitializerList::new(
                        temporary!(__tmp_9 = Rc::new(RefCell::new(Box::<[_]>::from([1, 2,]))))
                            .decay(),
                        2
                    )))
                );
                sum_0(ParameterObject::bind(__tmp_8.as_pointer()))
            },
            {
                temporary!(__tmp_10 = Rc::new(RefCell::new((*l.borrow()).clone())));
                sum_0(ParameterObject::bind(__tmp_10.as_pointer()))
            }
        )
    };
    temporary!(__tmp_12: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
    temporary!(__tmp_11: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
    let r: Ptr<CxxInitializerList<i32>> = temporary!(
        __tmp_11 = Rc::new(RefCell::new(CxxInitializerList::new(
            temporary!(__tmp_12 = Rc::new(RefCell::new(Box::<[_]>::from([7, 8,])))).decay(),
            2
        )))
    );
    {
        let __begin1: Value<Ptr<i32>> = Rc::new(RefCell::new({ (*r.upgrade().deref()).begin() }));
        let __end1: Value<Ptr<i32>> = Rc::new(RefCell::new({ (*r.upgrade().deref()).end() }));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut i: i32 = (*__begin1.borrow()).read();
            printf!(b"%d ", i);
        }
    }
    temporary!(__tmp_13: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
    let m: Ptr<i32> = temporary!(__tmp_13 = Rc::new(RefCell::new(3 + 4)));
    printf!(b"%d\n", m.read());
    0
}
pub fn allocator_allocate_2(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<i32> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_max_size_3(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub fn allocator_construct_4(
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
pub fn allocator_construct_5(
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
pub fn allocator_destroy_6(_a0: LvalueRef<CxxAllocator<i32>>, mut object: Ptr<i32>) {
    let _a0 = _a0.as_pointer();
}
pub fn __cpp2rust_init_globals() {}
