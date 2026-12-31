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
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let a: Value<CxxAllocator<i8>> = Rc::new(RefCell::new(CxxAllocator::zero_init()));
    let _dtor_a = DestroyGuard::new(&a);
    let s: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"abc")).to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_s = DestroyGuard::new(&s);
    let t: Value<Vec<i8>> = Rc::new(RefCell::new(
        vec![('x' as i8); (3_usize) as usize]
            .iter()
            .cloned()
            .chain(std::iter::once(0))
            .collect::<Vec<_>>(),
    ));
    let _dtor_t = DestroyGuard::new(&t);
    let u: Value<Vec<i8>> = Rc::new(RefCell::new((*s.borrow()).clone()));
    let _dtor_u = DestroyGuard::new(&u);
    object!(v, (Vec<i8>), |v| ({
        basic_string_construct_0(
            v.clone(),
            LvalueRef::bind(s.as_pointer()),
            1_usize,
            LvalueRef::bind(a.as_pointer()),
        )
    }));
    let w: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_w = DestroyGuard::new(&w);
    object!(x, (Vec<i8>), |x| {
        temporary!(__tmp_0: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_0 = Rc::new(RefCell::new(RandomAccessIterator::Vec((s.decay())))));
            temporary!(
                __tmp_1 = Rc::new(RefCell::new(RandomAccessIterator::Vec(
                    (s.decay()).to_last()
                )))
            );
            basic_string_construct_1(
                x.clone(),
                ParameterObject::bind(__tmp_0.as_pointer()),
                ParameterObject::bind(__tmp_1.as_pointer()),
                LvalueRef::bind(a.as_pointer()),
            )
        })
    });
    object!(y, (Vec<i8>), |y| {
        temporary!(__tmp_3: Value<Box<[ i8 ]> > = Rc::new(RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_2: Value<CxxInitializerList<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_2 = Rc::new(RefCell::new(CxxInitializerList::new(
                    (temporary!(
                        __tmp_3 =
                            Rc::new(RefCell::new(Box::<[_]>::from([('a' as i8), ('b' as i8),])))
                    )
                    .decay()),
                    2
                )))
            );
            basic_string_construct_2(
                y.clone(),
                ParameterObject::bind(__tmp_2.as_pointer()),
                LvalueRef::bind(a.as_pointer()),
            )
        })
    });
    let z: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __v = Vec::with_capacity((2_usize) + 1);
        (Ptr::<i8>::from_string_literal(b"hello"))
            .with_slice((2_usize), |__s| __v.extend_from_slice(__s));
        __v.push(0);
        __v
    }));
    let _dtor_z = DestroyGuard::new(&z);
    let q: Value<Vec<i8>> = Rc::new(RefCell::new((*u.borrow_mut()).take_chars()));
    let _dtor_q = DestroyGuard::new(&q);
    {
        {
            {
                {
                    {
                        {
                            {
                                {
                                    {
                                        {
                                            libcc2rs::cout().with_mut(|__v: &mut Stream| {
                                                __v.put_str(&string_bytes((&(*s.borrow()))))
                                            });
                                        };
                                        {
                                            libcc2rs::cout().with_mut(|__v: &mut Stream| {
                                                __v.put_str(&string_bytes((&(*t.borrow()))))
                                            });
                                        }
                                    };
                                    {
                                        libcc2rs::cout().with_mut(|__v: &mut Stream| {
                                            __v.put_str(&string_bytes((&(*u.borrow()))))
                                        });
                                    }
                                };
                                {
                                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                                        __v.put_str(&string_bytes((&(*v.borrow()))))
                                    });
                                }
                            };
                            {
                                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                                    __v.put_str(&string_bytes((&(*w.borrow()))))
                                });
                            }
                        };
                        {
                            libcc2rs::cout().with_mut(|__v: &mut Stream| {
                                __v.put_str(&string_bytes((&(*x.borrow()))))
                            });
                        }
                    };
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| {
                            __v.put_str(&string_bytes((&(*y.borrow()))))
                        });
                    }
                };
                {
                    libcc2rs::cout()
                        .with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&(*z.borrow())))));
                }
            };
            {
                libcc2rs::cout()
                    .with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&(*q.borrow())))));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    0
}
pub fn basic_string_construct_0(
    __return: Ptr<Vec<i8>>,
    other: LvalueRef<Const<Vec<i8>>>,
    mut pos: usize,
    _a2: LvalueRef<Const<CxxAllocator<i8>>>,
) {
    let other = other.const_cast();
    let _a2 = _a2.const_cast();
    if ({ pos } > { ((*other.upgrade().deref()).len() - 1) }) {
        std::process::abort();
    }
    __return.write({
        let mut __tmp_4 = { (other.decay()).offset((pos) as isize) };
        let mut __tmp_5 = {
            ((((*other.upgrade().deref()).len() - 1) as u64).wrapping_sub((pos as u64)) as usize)
        };
        let mut __v = Vec::with_capacity((__tmp_5) + 1);
        (__tmp_4).with_slice((__tmp_5), |__s| __v.extend_from_slice(__s));
        __v.push(0);
        __v
    });
    return;
}
pub fn basic_string_construct_1(
    __return: Ptr<Vec<i8>>,
    first: ParameterObject<RandomAccessIterator<i8>>,
    last: ParameterObject<RandomAccessIterator<i8>>,
    _a2: LvalueRef<Const<CxxAllocator<i8>>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let _a2 = _a2.const_cast();
    let string: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_string = DestroyGuard::new(&string);
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            {
                let mut __tmp_6 = {
                    ((Indirection::indirection(((first).clone()).bind_lvalue_const()))
                        .as_pointer()
                        .read())
                };
                string.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push((__tmp_6));
                    (*__b0).push(0)
                })
            };
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    __return.write((*string.borrow_mut()).take_chars());
    return;
}
pub fn basic_string_construct_2(
    __return: Ptr<Vec<i8>>,
    list: ParameterObject<CxxInitializerList<i8>>,
    _a1: LvalueRef<Const<CxxAllocator<i8>>>,
) {
    let list = list.as_pointer();
    let _a1 = _a1.const_cast();
    __return.write({
        let mut __tmp_7 = { ({ (*list.upgrade().deref()).begin() }) };
        let mut __tmp_8 = { (*list.upgrade().deref()).size() };
        let mut __v = Vec::with_capacity((__tmp_8) + 1);
        (__tmp_7).with_slice((__tmp_8), |__s| __v.extend_from_slice(__s));
        __v.push(0);
        __v
    });
    return;
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {}
