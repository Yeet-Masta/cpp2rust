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
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(32)]
pub struct itimerspec {
    #[offset(0)]
    #[byte_size(16)]
    pub it_interval: libcc2rs::Timespec,
    #[offset(16)]
    #[byte_size(16)]
    pub it_value: libcc2rs::Timespec,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct sigval {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl sigval {
    pub fn sival_int(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn sival_ptr(this: Ptr<Self>) -> Ptr<AnyPtr> {
        this.reinterpret_cast()
    }
}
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
                    let __bytes = (Ptr::<i8>::from_string_literal(b"+")).to_c_u8_bytes();
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                };
                {
                    let mut __tmp_0 = { this.with(|__s| __s.id) };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_0)));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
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
                    let __bytes = (Ptr::<i8>::from_string_literal(b"-")).to_c_u8_bytes();
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                };
                {
                    let mut __tmp_1 = { this.with(|__s| __s.id) };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_1)));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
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
                    (__v.as_pointer()),
                    (((Rc::new(RefCell::new(CxxInitializerList::new(
                        ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2])))).decay()),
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
            CxxVector::push_back((v.as_pointer()).bind_lvalue(), ({ (*i.borrow()) }));
            {
                match (
                    {
                        {
                            let mut __tmp_3 = { { (*a.borrow()).id } };
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_3)));
                        };
                        {
                            let mut __tmp_4 = { { (*b.borrow()).id } };
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_4)));
                            libcc2rs::cout()
                        }
                    },
                    { (((*v.borrow()).size()) as u64) },
                ) {
                    (__tmp_2, mut __tmp_5) => {
                        __tmp_2.with_mut(|__v: &mut Stream| __v.put((__tmp_5)));
                    }
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
                }
            };
            if ((*(*i.borrow_mut()).prefix_inc()) < n) {
                {
                    _dtor_b = None;
                    goto!('again);
                };
            }
            {
                object!(c, T::constructor_1(3));
                if ((*i.borrow()) < (n + 1)) {
                    (*i.borrow_mut()).postfix_inc();
                    goto!('end);
                }
            }
        }
        'end: {
            {
                {
                    let mut __tmp_6 = { { (*a.borrow()).id } };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_6)));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
                }
            };
            return (((*v.borrow()).size()) as i32);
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
            let mut __tmp_7 = { ({ f_0(3) }) };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_7)));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    0
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {}
