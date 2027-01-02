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
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(4)]
pub struct Elem {
    #[offset(0)]
    pub v: i32,
}
impl Elem {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, v).write(v);
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<Elem>>) {
        let o = o.const_cast();
        field!(this, v).write(field!(o, v).read());
        (*copies_0.with(Value::clone).borrow_mut()).prefix_inc();
    }
    pub fn constructor_3(this: Ptr<Self>, o: RvalueRef<Elem>) {
        let o = o.as_pointer();
        field!(this, v).write(field!(o, v).read());
        (*moves_1.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(v, CxxVector<Elem>, |v| CxxVector::construct(v.clone(), ()));
    CxxVector::reserve((v.as_pointer()).bind_lvalue(), 4_usize);
    object!(a, Elem::constructor_1(1));
    object!(b, Elem::constructor_1(2));
    {
        temporary!(__tmp_0: Value<RandomAccessIterator<Elem> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::insert(
            (v.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_0,
                Constructor::construct(
                    __tmp_0.as_pointer(),
                    (
                        (({ Rc::new(RefCell::new((*v.borrow()).end())) }).as_pointer())
                            .bind_lvalue_const(),
                    )
                )
            ))
            .bind_parameter_object(),
            (a.as_pointer()).bind_rvalue(),
        )
    };
    {
        temporary!(__tmp_1: Value<RandomAccessIterator<Elem> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::insert(
            (v.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_1,
                Constructor::construct(
                    __tmp_1.as_pointer(),
                    (
                        (({ Rc::new(RefCell::new((*v.borrow()).end())) }).as_pointer())
                            .bind_lvalue_const(),
                    )
                )
            ))
            .bind_parameter_object(),
            (b.as_pointer()).bind_lvalue_const(),
        )
    };
    let mut ok: bool = (copies_0.with(|rc| *rc.borrow()) == 1)
        && (moves_1.with(|rc| *rc.borrow()) == 1)
        && (field!({ (*v.borrow()).element(0_usize) }, v).read() == 1)
        && (field!({ (*v.borrow()).element(1_usize) }, v).read() == 2);
    let mut pa: Ptr<Elem> = a.as_pointer();
    printf!(
        b"%d %d %d\n",
        copies_0.with(|rc| *rc.borrow()),
        moves_1.with(|rc| *rc.borrow()),
        field!(pa, v).read()
    );
    return if ok { 0 } else { 1 };
}
pub fn allocator_allocate_2(
    self_: LvalueRef<CxxAllocator<Elem>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<Elem> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<Elem> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_max_size_3(_a0: LvalueRef<Const<CxxAllocator<Elem>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(4usize as u64)
        as usize;
}
pub fn allocator_construct_4(
    _a0: LvalueRef<CxxAllocator<Elem>>,
    mut object: Ptr<Elem>,
    args: RvalueRef<Elem>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Elem>();
        Elem::constructor_3(__p.clone(), RvalueRef::bind((args).clone()));
        __p
    };
}
pub fn allocator_construct_5(
    _a0: LvalueRef<CxxAllocator<Elem>>,
    mut object: Ptr<Elem>,
    args: LvalueRef<Const<Elem>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Elem>();
        Elem::constructor_2(__p.clone(), LvalueRef::bind((args).clone()));
        __p
    };
}
pub fn allocator_destroy_6(_a0: LvalueRef<CxxAllocator<Elem>>, mut object: Ptr<Elem>) {
    let _a0 = _a0.as_pointer();
}
impl Constructor<(RvalueRef<Self>,)> for Elem {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        Elem::constructor_3(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Elem {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        Elem::constructor_2(__return.clone(), LvalueRef::bind((args).clone()));
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = copies_0.with(|_| ());
    let _ = moves_1.with(|_| ());
}
