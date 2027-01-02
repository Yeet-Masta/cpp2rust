extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn last_0(s: LvalueRef<Vec<i8>>) -> i8 {
    let s = s.as_pointer();
    {
        let mut i: usize = 0_usize;
        'loop_: while i < 1_usize {
            'for_body: {
                index!(
                    s,
                    ((3_u64 as u64).wrapping_sub(1_u64) as u64).wrapping_sub(i as u64)
                )
                .write('x' as i8);
            }
            i.prefix_inc();
        }
    }
    return index!(s, (3_u64 as u64).wrapping_sub(1_u64)).read();
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let s: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"abc")).to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_s = DestroyGuard::new(&s);
    object!(mut v, CxxVector<i32>, |v| CxxVector::construct(
        v,
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([1, 2,])))).decay(),
            2
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    let mut i: u64 = 1_u64;
    let mut j: u64 = 0_u64;
    (v).element(i as usize).write(5);
    {
        (v).element(((j).wrapping_add(1_u64)) as usize)
            .with_mut(|__v| *__v = *__v + 1)
    };
    (*s.borrow_mut())[((i).wrapping_add(1_u64)) as usize] = 'd' as i8;
    return ((((v).element(i as usize).read()) - 6)
        + (((({ last_0(LvalueRef::bind(s.as_pointer())) }) as i32) != (('x' as i8) as i32))
            as i32))
        + ((({ (*s.borrow())[((2_u64 as u64).wrapping_sub(i)) as usize] } as i32)
            != (('b' as i8) as i32)) as i32);
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct A {
    #[offset(0)]
    #[byte_size(24)]
    pub v: CxxVector<i32>,
    #[offset(24)]
    #[byte_size(32)]
    pub s: Vec<i8>,
}
impl A {
    pub fn f(this: LvalueRef<Self>, mut i: u64) -> i32 {
        let this = this.as_pointer();
        CxxVector::resize(
            (field_ptr!(this, v)).bind_lvalue(),
            (i).wrapping_add(2_u64) as usize,
        );
        return ((((((({ ((*this.upgrade().deref()).v).element(i as usize) }).read())
            + (({ ((*this.upgrade().deref()).v).at(i as usize) }).read()))
            + ((vec_elem!(this, s, i).read()) as i32))
            + (i).count_ones() as i32)
            + (8_u32).trailing_zeros() as i32)
            + {
                let __x: i32 = 0;
                if __x == 0 {
                    0
                } else {
                    __x.trailing_zeros() as i32 + 1
                }
            })
            + ((7_u32).count_ones() % 2) as i32;
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<A>) {
        let _a0 = _a0.as_pointer();
        CxxVector::construct(field_ptr!(this, v), ((field_ptr!(_a0, v)).bind_rvalue(),));
        field!(this, s).write(field!(_a0, s).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        CxxVector::construct(
            field_ptr!(this, v),
            (((Rc::new(RefCell::new(CxxInitializerList::new(
                (Rc::new(RefCell::new(Box::<[_]>::from([3, 4])))).decay(),
                2,
            ))))
            .as_pointer())
            .bind_parameter_object(),),
        );
        field!(this, s).write({
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"xy")).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
    }
}
thread_local!(
    pub static a_2: Value<A> = {
        let __static: Value<A> = Rc::new(RefCell::new({
            let __v: Value<A> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            A::constructor_1(__v.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                a_2.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct P {}
impl P {
    pub fn constructor_1(this: Ptr<Self>) {
        printf!(b"%d\n", {
            A::f(LvalueRef::bind(a_2.with(|v| v.as_pointer())), 1_u64)
        });
    }
}
thread_local!(
    pub static p_3: Value<P> = Rc::new(RefCell::new({
        let __v: Value<P> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        P::constructor_1(__v.as_pointer());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
);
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
pub fn allocator_construct_7(_a0: LvalueRef<CxxAllocator<i32>>, mut object: Ptr<i32>) {
    let _a0 = _a0.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<i32>();
        (__p.clone()).write(0_i32);
        __p
    };
}
pub fn allocator_construct_8(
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
pub fn allocator_destroy_9(_a0: LvalueRef<CxxAllocator<i32>>, mut object: Ptr<i32>) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_operator_EqualEqual_10(
    _a0: LvalueRef<Const<CxxAllocator<i32>>>,
    _a1: LvalueRef<Const<CxxAllocator<i32>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
pub fn __cpp2rust_init_globals() {
    let _ = a_2.with(|_| ());
    let _ = p_3.with(|_| ());
}
