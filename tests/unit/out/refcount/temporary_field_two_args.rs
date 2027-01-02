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
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(24)]
pub struct Inner {
    #[offset(0)]
    #[byte_size(24)]
    pub values: CxxVector<i32>,
}
impl Inner {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Inner>) {
        let _a0 = _a0.as_pointer();
        CxxVector::construct(
            field_ptr!(this, values),
            ((field_ptr!(_a0, values)).bind_rvalue(),),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        CxxVector::construct(field_ptr!(this, values), ());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(48)]
pub struct Outer {
    #[offset(0)]
    #[byte_size(24)]
    pub values: CxxVector<i32>,
    #[offset(24)]
    #[byte_size(24)]
    pub inner: Inner,
}
impl Outer {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Outer>) {
        let _a0 = _a0.as_pointer();
        CxxVector::construct(
            field_ptr!(this, values),
            ((field_ptr!(_a0, values)).bind_rvalue(),),
        );
        Inner::constructor_3(
            field_ptr!(this, inner),
            RvalueRef::bind(field_ptr!(_a0, inner)),
        );
    }
    pub fn constructor_1(this: Ptr<Self>) {
        CxxVector::construct(field_ptr!(this, values), ());
        Inner::constructor_1(field_ptr!(this, inner));
    }
}
pub fn make_0(__return: Ptr<Outer>) {
    {
        CxxVector::construct(
            field_ptr!(__return.clone(), values),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                (Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3])))).decay(),
                3,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        );
        {
            CxxVector::construct(
                field_ptr!(field_ptr!(__return.clone(), inner), values),
                (((Rc::new(RefCell::new(CxxInitializerList::new(
                    (Rc::new(RefCell::new(Box::<[_]>::from([4, 5, 6])))).decay(),
                    3,
                ))))
                .as_pointer())
                .bind_parameter_object(),),
            );
        };
    };
    return;
}
pub fn two_1(a: LvalueRef<Const<CxxVector<i32>>>, b: LvalueRef<Const<CxxVector<i32>>>) -> i32 {
    let a = a.const_cast();
    let b = b.const_cast();
    return { ({ (*a.upgrade().deref()).element(0_usize) }).read() } + {
        ({ (*b.upgrade().deref()).element(2_usize) }).read()
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        temporary!(__tmp_1: Value<Outer > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<Outer > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(b"%d\n", {
            two_1(
                LvalueRef::bind(
                    match temporary!(__tmp_1, { make_0(__tmp_1.as_pointer(),) }) {
                        __tmp_0 => field_ptr!(__tmp_0, values),
                    },
                ),
                LvalueRef::bind(
                    match temporary!(__tmp_3, { make_0(__tmp_3.as_pointer(),) }) {
                        __tmp_2 => field_ptr!(field_ptr!(__tmp_2, inner), values),
                    },
                ),
            )
        })
    };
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
pub fn __cpp2rust_init_globals() {}
