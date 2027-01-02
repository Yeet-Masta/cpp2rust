extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static copies_0: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static moves_1: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct Movable_ {
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    pub y: i32,
}
impl Movable_ {
    pub fn constructor_1(this: Ptr<Self>, mut x: i32, mut y: i32) {
        field!(this, x).write(x);
        field!(this, y).write(y);
    }
    pub fn constructor_2(this: Ptr<Self>, other: LvalueRef<Const<Movable_>>) {
        let other = other.const_cast();
        field!(this, x).write(field!(other, x).read());
        field!(this, y).write(field!(other, y).read());
        (*copies_0.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn constructor_3(this: Ptr<Self>, other: RvalueRef<Movable_>) {
        let other = other.as_pointer();
        field!(this, x).write(field!(other, x).read());
        field!(this, y).write(field!(other, y).read());
        field!(other, x).write(0);
        field!(other, y).write(0);
        (*moves_1.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(48)]
pub struct Holder {
    #[offset(0)]
    #[byte_size(24)]
    pub xs: CxxVector<i32>,
    #[offset(24)]
    #[byte_size(24)]
    pub ys: CxxVector<i32>,
}
impl Holder {
    pub fn extract(this: RvalueRef<Self>, __return: Ptr<Holder>) {
        let this = this.as_pointer();
        {
            CxxVector::construct(
                field_ptr!(__return.clone(), xs),
                ((field_ptr!(this, xs)).bind_rvalue(),),
            );
            CxxVector::construct(
                field_ptr!(__return.clone(), ys),
                ((field_ptr!(this, ys)).bind_rvalue(),),
            );
        };
        return;
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Holder>) {
        let _a0 = _a0.as_pointer();
        CxxVector::construct(field_ptr!(this, xs), ((field_ptr!(_a0, xs)).bind_rvalue(),));
        CxxVector::construct(field_ptr!(this, ys), ((field_ptr!(_a0, ys)).bind_rvalue(),));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        CxxVector::construct(field_ptr!(this, xs), ());
        CxxVector::construct(field_ptr!(this, ys), ());
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(m, Movable_::constructor_1(3, 4));
    object!(
        __decomp_2,
        Movable_::constructor_3(RvalueRef::bind(m.as_pointer()))
    );
    assert!(moves_1.with(|rc| *rc.borrow()) == 1);
    assert!(copies_0.with(|rc| *rc.borrow()) == 0);
    assert!({ (*__decomp_2.borrow()).x } == 3);
    assert!({ (*__decomp_2.borrow()).y } == 4);
    assert!({ (*m.borrow()).x } == 0);
    assert!({ (*m.borrow()).y } == 0);
    object!(h, Holder, |h| {
        CxxVector::construct(
            field_ptr!(h.clone(), xs),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                (Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3])))).decay(),
                3,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        );
        CxxVector::construct(
            field_ptr!(h.clone(), ys),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                (Rc::new(RefCell::new(Box::<[_]>::from([4, 5])))).decay(),
                2,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        );
    });
    object!(__decomp_3, Holder, |__decomp_3| ({
        Holder::extract(RvalueRef::bind(h.as_pointer()), __decomp_3.clone())
    }));
    assert!({ ((*__decomp_3.borrow()).xs).size() == 3_usize });
    assert!({ ((*__decomp_3.borrow()).ys).size() == 2_usize });
    assert!((({ ((*__decomp_3.borrow()).xs).element(2_usize) }).read()) == 3);
    assert!((({ ((*__decomp_3.borrow()).ys).element(0_usize) }).read()) == 4);
    assert!({ ((*h.borrow()).xs).empty() });
    assert!({ ((*h.borrow()).ys).empty() });
    return 0;
}
pub fn allocator_allocate_4(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<i32> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_max_size_5(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub fn allocator_construct_6(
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
pub fn allocator_construct_7(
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
pub fn allocator_destroy_8(_a0: LvalueRef<CxxAllocator<i32>>, mut object: Ptr<i32>) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_operator_EqualEqual_9(
    _a0: LvalueRef<Const<CxxAllocator<i32>>>,
    _a1: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
pub fn __cpp2rust_init_globals() {
    let _ = copies_0.with(|_| ());
    let _ = moves_1.with(|_| ());
}
