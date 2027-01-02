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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Rec {
    #[offset(0)]
    pub w: i32,
}
pub fn twice_0(r: LvalueRef<Rec>) {
    let r = r.as_pointer();
    {
        field!(r, w).with_mut(|__v| *__v = *__v * 2)
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let a: Value<Rec> = Rc::new(RefCell::new(Rec { w: 1 }));
    let b: Value<Rec> = Rc::new(RefCell::new(Rec { w: 2 }));
    object!(mut by, CxxVector<Ptr<Rec>>, |by| CxxVector::construct(
        by,
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([
                (a.as_pointer()).bind_lvalue().as_pointer(),
                (b.as_pointer()).bind_lvalue().as_pointer(),
            ]))))
            .decay(),
            2
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    {
        let __begin1: Value<RandomAccessIterator<Ptr<Rec>>> = Rc::new(RefCell::new((by).begin()));
        let __end1: Value<RandomAccessIterator<Ptr<Rec>>> = Rc::new(RefCell::new((by).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut r: Ptr<Rec> =
                (*(Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer()
                    .upgrade()
                    .deref())
                .clone();
            field!(r, w).with_mut(|__v| __v.postfix_inc());
        }
    }
    {
        let __begin1: Value<RandomAccessIterator<Ptr<Rec>>> = Rc::new(RefCell::new((by).begin()));
        let __end1: Value<RandomAccessIterator<Ptr<Rec>>> = Rc::new(RefCell::new((by).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let r: Ptr<Ptr<Rec>> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            field!({ (*r.upgrade().deref()).clone() }, w).with_mut(|__v| __v.postfix_inc());
        }
    }
    {
        let it: Value<RandomAccessIterator<Ptr<Rec>>> = Rc::new(RefCell::new((by).begin()));
        'loop_: while NotEqualComparable::is_not_equal(
            (it.as_pointer()).bind_lvalue_const(),
            ((Rc::new(RefCell::new((by).end()))).as_pointer()).bind_lvalue_const(),
        ) {
            'for_body: {
                field!(
                    {
                        (*(Indirection::indirection((it.as_pointer()).bind_lvalue_const()))
                            .as_pointer()
                            .upgrade()
                            .deref())
                        .clone()
                    },
                    w
                )
                .with_mut(|__v| __v.postfix_inc());
            }
            PrefixIncrement::prefix_increment((it.as_pointer()).bind_lvalue()).as_pointer();
        }
    }
    {
        let it: Value<RandomAccessIterator<Ptr<Rec>>> = Rc::new(RefCell::new((by).begin()));
        'loop_: while NotEqualComparable::is_not_equal(
            (it.as_pointer()).bind_lvalue_const(),
            ((Rc::new(RefCell::new((by).end()))).as_pointer()).bind_lvalue_const(),
        ) {
            'for_body: {
                field!(
                    {
                        (*Indirection::indirection((it.as_pointer()).bind_lvalue_const())
                            .as_pointer()
                            .upgrade()
                            .deref())
                        .clone()
                    },
                    w
                )
                .with_mut(|__v| __v.postfix_inc());
            }
            PrefixIncrement::prefix_increment((it.as_pointer()).bind_lvalue()).as_pointer();
        }
    }
    let x: Ptr<Rec> = { (*(by).element(0_usize).upgrade().deref()).clone() };
    {
        field!(x, w).with_mut(|__v| *__v = *__v + 10)
    };
    let y: Ptr<Rec> = {
        temporary!(__tmp_0: Value<RandomAccessIterator<Ptr<Rec>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (*(Indirection::indirection(
            (temporary!(__tmp_0 = Rc::new(RefCell::new((by).begin())))).bind_lvalue_const(),
        ))
        .as_pointer()
        .upgrade()
        .deref())
        .clone()
    };
    {
        field!(y, w).with_mut(|__v| *__v = *__v + 10)
    };
    {
        twice_0(LvalueRef::bind({
            (*(by).element(1_usize).upgrade().deref()).clone()
        }))
    };
    {
        temporary!(__tmp_1: Value<RandomAccessIterator<Ptr<Rec>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            twice_0(LvalueRef::bind({
                (*(Indirection::indirection(
                    (temporary!(__tmp_1 = Rc::new(RefCell::new((by).begin())))).bind_lvalue_const(),
                ))
                .as_pointer()
                .upgrade()
                .deref())
                .clone()
            }))
        }
    };
    let z: Ptr<Rec> = { (*(by).front().upgrade().deref()).clone() };
    printf!(
        b"%d %d %d\n",
        { (*a.borrow()).w },
        { (*b.borrow()).w },
        field!(z, w).read()
    );
    0
}
pub fn allocator_allocate_1(
    self_: LvalueRef<CxxAllocator<Ptr<Rec>>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<Ptr<Rec>> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<Ptr<Rec>> as Cpp17Allocator>::allocate(
        ((self_).clone()).bind_lvalue(),
        n,
    );
}
pub fn allocator_max_size_2(_a0: LvalueRef<Const<CxxAllocator<Ptr<Rec>>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(8usize as u64)
        as usize;
}
pub fn allocator_construct_3(
    _a0: LvalueRef<CxxAllocator<Ptr<Rec>>>,
    mut object: Ptr<Ptr<Rec>>,
    args: LvalueRef<Const<Ptr<Rec>>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Ptr<Rec>>();
        (__p.clone()).write((*args.upgrade().deref()).clone());
        __p
    };
}
pub fn allocator_construct_4(
    _a0: LvalueRef<CxxAllocator<Ptr<Rec>>>,
    mut object: Ptr<Ptr<Rec>>,
    args: RvalueRef<Ptr<Rec>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Ptr<Rec>>();
        (__p.clone()).write((*args.upgrade().deref()).clone());
        __p
    };
}
pub fn allocator_destroy_5(_a0: LvalueRef<CxxAllocator<Ptr<Rec>>>, mut object: Ptr<Ptr<Rec>>) {
    let _a0 = _a0.as_pointer();
}
pub fn __cpp2rust_init_globals() {}
