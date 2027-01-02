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
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct T {
    #[offset(0)]
    pub id: i32,
}
impl T {
    pub fn constructor_1(this: Ptr<Self>, mut i: i32) {
        field!(this, id).write(i);
        {
            {
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                        __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"+")))
                    });
                };
                {
                    let mut __tmp_0 = { field!(this, id).read() };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_0));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(' ' as i8));
            }
        };
    }
}
impl Destructible for T {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            {
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                        __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"-")))
                    });
                };
                {
                    let mut __tmp_1 = { field!(this, id).read() };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_1));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(' ' as i8));
            }
        };
        field!(this, id).write(-1_i32);
    }
}
pub fn f_0(mut n: i32) -> i32 {
    let i: Value<i32> = Rc::new(RefCell::new(0_i32));
    let a: Value<T> = <Value<T> as ZeroInitialization>::zero_init();
    let mut _dtor_a = None;
    let v: Value<CxxVector<i32>> = Rc::new(RefCell::new(CxxVector::zero_init()));
    let mut _dtor_v = None;
    let b: Value<T> = <Value<T> as ZeroInitialization>::zero_init();
    let mut _dtor_b = None;
    goto_block!({
        '__entry: {
            *i.borrow_mut() = 0;
            *a.borrow_mut() = {
                let __v: Value<T> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                T::constructor_1(__v.as_pointer(), 1);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
            _dtor_a = Some(DestroyGuard::new(&a));
            *v.borrow_mut() = {
                let __v: Value<CxxVector<i32>> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                CxxVector::construct(
                    __v.as_pointer(),
                    (((Rc::new(RefCell::new(CxxInitializerList::new(
                        (Rc::new(RefCell::new(Box::<[_]>::from([1, 2])))).decay(),
                        2,
                    ))))
                    .as_pointer())
                    .bind_parameter_object(),),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
            _dtor_v = Some(DestroyGuard::new(&v));
        }
        'again: {
            *b.borrow_mut() = {
                let __v: Value<T> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                T::constructor_1(__v.as_pointer(), 2);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
            _dtor_b = Some(DestroyGuard::new(&b));
            CxxVector::push_back((v.as_pointer()).bind_lvalue(), { *i.borrow() });
            {
                match (
                    {
                        {
                            let mut __tmp_3 = { { (*a.borrow()).id } };
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_3));
                        };
                        {
                            let mut __tmp_4 = { { (*b.borrow()).id } };
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_4));
                            libcc2rs::cout()
                        }
                    },
                    { ((*v.borrow()).size()) as u64 },
                ) {
                    (__tmp_2, mut __tmp_5) => {
                        __tmp_2.with_mut(|__v: &mut Stream| __v.put(__tmp_5));
                    }
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                }
            };
            if (*(*i.borrow_mut()).prefix_inc()) < n {
                {
                    _dtor_b = None;
                    goto!('again);
                };
            }
            {
                object!(c, T::constructor_1(3));
                if (*i.borrow()) < (n + 1) {
                    (*i.borrow_mut()).postfix_inc();
                    goto!('end);
                }
            }
        }
        'end: {
            {
                {
                    let mut __tmp_6 = { { (*a.borrow()).id } };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_6));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
                }
            };
            return ((*v.borrow()).size()) as i32;
        }
    });
    panic!("ub: non-void function does not return a value")
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        {
            let mut __tmp_7 = { { f_0(3) } };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_7));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    0
}
pub fn allocator_allocate_1(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<i32> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_max_size_2(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub fn allocator_construct_3(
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
pub fn allocator_construct_4(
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
pub fn allocator_destroy_5(_a0: LvalueRef<CxxAllocator<i32>>, mut object: Ptr<i32>) {
    let _a0 = _a0.as_pointer();
}
pub fn __cpp2rust_init_globals() {}
