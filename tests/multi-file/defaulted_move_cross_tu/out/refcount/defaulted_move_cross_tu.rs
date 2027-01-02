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
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct S {
    #[offset(0)]
    #[byte_size(24)]
    pub v: CxxVector<i32>,
    #[offset(24)]
    #[byte_size(8)]
    #[array_len(2)]
    pub n: Box<[i32]>,
}
impl S {
    pub fn constructor_1(this: Ptr<Self>, mut x: i32) {
        CxxVector::construct(field_ptr!(this, v), (x as usize, x));
        field!(this, n).write(Box::<[_]>::from([x, x + 1]));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<S>) {
        let _a0 = _a0.as_pointer();
        CxxVector::construct(field_ptr!(this, v), ((field_ptr!(_a0, v)).bind_rvalue(),));
        field!(this, n).write(Box::<[_]>::from(std::array::from_fn::<_, 2, _>(
            |__i: usize| (*_a0.upgrade().deref()).n[(__i) as usize],
        )));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct T {
    #[offset(0)]
    #[byte_size(24)]
    pub v: CxxVector<i32>,
}
impl T {
    pub fn size(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return (((*this.upgrade().deref()).v).size()) as i32;
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<T>) {
        let _a0 = _a0.as_pointer();
        CxxVector::construct(field_ptr!(this, v), ((field_ptr!(_a0, v)).bind_rvalue(),));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        CxxVector::construct(field_ptr!(this, v), ());
    }
}
pub fn sum_0(s: LvalueRef<Const<S>>) -> i32 {
    let s = s.const_cast();
    return { ({ (((*s.upgrade().deref()).v).size()) as i32 } + { array_elem!(s, n, 0).read() }) }
        + { array_elem!(s, n, 1).read() };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(s, S::constructor_1(2));
    assert!(({ sum_0(LvalueRef::bind(s.as_pointer()),) }) == 7);
    assert!(({ shuffle_1(3,) }) == 10);
    object!(t, T, |t| {
        CxxVector::construct(
            field_ptr!(t.clone(), v),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                (Rc::new(RefCell::new(Box::<[_]>::from([1, 2])))).decay(),
                2,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        );
    });
    assert!(({ T::size(LvalueRef::bind(t.as_pointer()),) }) == 2);
    return 0;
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
pub fn allocator_operator_EqualEqual_7(
    _a0: LvalueRef<Const<CxxAllocator<i32>>>,
    _a1: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
pub fn shuffle_1(mut x: i32) -> i32 {
    object!(a, S::constructor_1(x));
    object!(b, S::constructor_3(RvalueRef::bind(a.as_pointer())));
    assert!({ ((*a.borrow()).v).empty() });
    object!(c, S::constructor_1(1));
    assign!(c = RvalueRef(b));
    assert!({ ((*b.borrow()).v).empty() });
    object!(t, T, |t| {
        CxxVector::construct(
            field_ptr!(t.clone(), v),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                (Rc::new(RefCell::new(Box::<[_]>::from([1])))).decay(),
                1,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        );
    });
    object!(u, T::constructor_3(RvalueRef::bind(t.as_pointer())));
    object!(w, T::constructor_1());
    assign!(w = RvalueRef(u));
    assert!(
        (({ T::size(LvalueRef::bind(t.as_pointer()),) }) == 0)
            && (({ T::size(LvalueRef::bind(u.as_pointer()),) }) == 0)
            && (({ T::size(LvalueRef::bind(w.as_pointer()),) }) == 1)
    );
    return { sum_0(LvalueRef::bind(c.as_pointer())) };
}
pub fn __cpp2rust_init_globals() {}
