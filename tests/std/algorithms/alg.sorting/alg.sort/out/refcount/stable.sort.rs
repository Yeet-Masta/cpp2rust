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
#[byte_size(8)]
pub struct p4_function_pointer_Item {
    #[offset(0)]
    pub key: i32,
    #[offset(4)]
    pub payload: i32,
}
pub fn by_key_0(
    a: LvalueRef<Const<p4_function_pointer_Item>>,
    b: LvalueRef<Const<p4_function_pointer_Item>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, key).read() } < { field!(b, key).read() };
}
pub fn test_1() {
    object!(mut v, CxxVector<p4_function_pointer_Item>, |v| {
        CxxVector::construct(
            v,
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                (Rc::new(RefCell::new(Box::<[_]>::from([
                    p4_function_pointer_Item { key: 3, payload: 0 },
                    p4_function_pointer_Item { key: 1, payload: 1 },
                    p4_function_pointer_Item { key: 3, payload: 2 },
                    p4_function_pointer_Item { key: 2, payload: 3 },
                    p4_function_pointer_Item { key: 1, payload: 4 },
                ]))))
                .decay(),
                5,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        )
    });
    stable_sort(
        ((Rc::new(RefCell::new((v).begin()))).as_pointer()).bind_parameter_object(),
        ((Rc::new(RefCell::new((v).end()))).as_pointer()).bind_parameter_object(),
        ((Rc::new(RefCell::new(FnPtr::<
            fn(
                LvalueRef<Const<p4_function_pointer_Item>>,
                LvalueRef<Const<p4_function_pointer_Item>>,
            ) -> bool,
        >::new(by_key_0))))
        .as_pointer())
        .bind_parameter_object(),
    );
    assert!(
        (field!((v).element(0_usize), key).read() == 1)
            && (field!((v).element(0_usize), payload).read() == 1)
    );
    assert!(
        (field!((v).element(1_usize), key).read() == 1)
            && (field!((v).element(1_usize), payload).read() == 4)
    );
    assert!(
        (field!((v).element(2_usize), key).read() == 2)
            && (field!((v).element(2_usize), payload).read() == 3)
    );
    assert!(
        (field!((v).element(3_usize), key).read() == 3)
            && (field!((v).element(3_usize), payload).read() == 0)
    );
    assert!(
        (field!((v).element(4_usize), key).read() == 3)
            && (field!((v).element(4_usize), payload).read() == 2)
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct p4_function_object_Descending {}
impl p4_function_object_Descending {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<Const<i32>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return { a.read() } > { b.read() };
    }
}
pub fn test_2() {
    object!(mut v, CxxVector<i32>, |v| CxxVector::construct(
        v,
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([2, 5, 1, 4, 3,])))).decay(),
            5
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    stable_sort(
        ((Rc::new(RefCell::new((v).begin()))).as_pointer()).bind_parameter_object(),
        ((Rc::new(RefCell::new((v).end()))).as_pointer()).bind_parameter_object(),
        ((Rc::new(RefCell::new(<p4_function_object_Descending>::default()))).as_pointer())
            .bind_parameter_object(),
    );
    assert!(
        (((v).element(0_usize).read()) == 5)
            && (((v).element(1_usize).read()) == 4)
            && (((v).element(2_usize).read()) == 3)
            && (((v).element(3_usize).read()) == 2)
            && (((v).element(4_usize).read()) == 1)
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct p4_int_result_ByRemainder {
    #[offset(0)]
    pub divisor: i32,
}
impl p4_int_result_ByRemainder {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<i32>>,
        b: LvalueRef<Const<i32>>,
    ) -> i32 {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return ({ ({ a.read() } % { field!(this, divisor).read() }) } < {
            ({ b.read() } % { field!(this, divisor).read() })
        }) as i32;
    }
}
pub fn test_3() {
    object!(mut v, CxxVector<i32>, |v| CxxVector::construct(
        v,
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([5, 3, 4, 6, 7,])))).decay(),
            5
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    stable_sort(
        ((Rc::new(RefCell::new((v).begin()))).as_pointer()).bind_parameter_object(),
        ((Rc::new(RefCell::new((v).end()))).as_pointer()).bind_parameter_object(),
        ((Rc::new(RefCell::new(p4_int_result_ByRemainder { divisor: 3 }))).as_pointer())
            .bind_parameter_object(),
    );
    assert!(
        (((v).element(0_usize).read()) == 3)
            && (((v).element(1_usize).read()) == 6)
            && (((v).element(2_usize).read()) == 4)
            && (((v).element(3_usize).read()) == 7)
            && (((v).element(4_usize).read()) == 5)
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        test_1()
    };
    {
        test_2()
    };
    {
        test_3()
    };
    return 0;
}
pub fn allocator_allocate_4(
    self_: LvalueRef<CxxAllocator<p4_function_pointer_Item>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<p4_function_pointer_Item> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<p4_function_pointer_Item> as Cpp17Allocator>::allocate(
        ((self_).clone()).bind_lvalue(),
        n,
    );
}
pub fn allocator_allocate_5(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<i32> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_max_size_6(
    _a0: LvalueRef<Const<CxxAllocator<p4_function_pointer_Item>>>,
) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(8usize as u64)
        as usize;
}
pub fn allocator_max_size_7(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub fn allocator_construct_8(
    _a0: LvalueRef<CxxAllocator<p4_function_pointer_Item>>,
    mut object: Ptr<p4_function_pointer_Item>,
    args: LvalueRef<Const<p4_function_pointer_Item>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<p4_function_pointer_Item>();
        (__p.clone()).write(*args.upgrade().deref());
        __p
    };
}
pub fn allocator_construct_9(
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
pub fn allocator_construct_10(
    _a0: LvalueRef<CxxAllocator<p4_function_pointer_Item>>,
    mut object: Ptr<p4_function_pointer_Item>,
    args: RvalueRef<p4_function_pointer_Item>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<p4_function_pointer_Item>();
        (__p.clone()).write(*args.upgrade().deref());
        __p
    };
}
pub fn allocator_construct_11(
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
pub fn allocator_destroy_12(
    _a0: LvalueRef<CxxAllocator<p4_function_pointer_Item>>,
    mut object: Ptr<p4_function_pointer_Item>,
) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_13(_a0: LvalueRef<CxxAllocator<i32>>, mut object: Ptr<i32>) {
    let _a0 = _a0.as_pointer();
}
impl Invocable<(LvalueRef<i32>, LvalueRef<i32>)> for p4_function_object_Descending {
    type InvocableResult = bool;
    fn invoke(f: LvalueRef<Self>, __args: (LvalueRef<i32>, LvalueRef<i32>)) -> bool {
        let (args_1, args_2) = __args;
        let f = f.as_pointer();
        let args_1 = args_1.as_pointer();
        let args_2 = args_2.as_pointer();
        {
            Self::operator_call(
                LvalueRef::bind((f).clone()),
                LvalueRef::bind((args_1).clone()),
                LvalueRef::bind((args_2).clone()),
            )
        }
    }
}
impl Invocable<(LvalueRef<i32>, LvalueRef<i32>)> for p4_int_result_ByRemainder {
    type InvocableResult = i32;
    fn invoke(f: LvalueRef<Self>, __args: (LvalueRef<i32>, LvalueRef<i32>)) -> i32 {
        let (args_1, args_2) = __args;
        let f = f.as_pointer();
        let args_1 = args_1.as_pointer();
        let args_2 = args_2.as_pointer();
        {
            Self::operator_call(
                LvalueRef::bind((f).clone()),
                LvalueRef::bind((args_1).clone()),
                LvalueRef::bind((args_2).clone()),
            )
        }
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for p4_function_pointer_Item {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Constructor<(RvalueRef<Self>,)> for p4_function_pointer_Item {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
pub fn __cpp2rust_init_globals() {}
