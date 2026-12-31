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
#[derive(TypeTraits, CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(384)]
pub struct Log {
    #[offset(0)]
    #[byte_size(376)]
    pub os: Stream,
    #[offset(376)]
    pub n: i32,
}
impl Log {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Log>) {
        let _a0 = _a0.as_pointer();
        field!(this, os).write(field!(_a0, os).with_mut(|__v: &mut Stream| __v.take()));
        field!(this, n).write({ (*_a0.upgrade().deref()).n });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, os).write(Stream::from_bytes(Vec::new(), Stream::OUT));
        field!(this, n).write(0);
    }
}
#[derive(TypeTraits, CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(384)]
pub struct Src {
    #[offset(0)]
    #[byte_size(384)]
    pub in_: Stream,
}
impl Src {
    pub fn constructor_1(this: Ptr<Self>, s: LvalueRef<Const<Vec<i8>>>) {
        let s = s.const_cast();
        field!(this, in_).write(Stream::from_bytes(
            string_bytes((&(*s.upgrade().deref()))),
            (Stream::IN) | Stream::IN,
        ));
    }
    pub fn next(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        let mut x: i32 = -1_i32;
        {
            field!(this, in_).with_mut(|__v: &mut Stream| __v.extract((&mut x)));
        };
        return x;
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<Src>) {
        let _a0 = _a0.as_pointer();
        field!(this, in_).write(field!(_a0, in_).with_mut(|__v: &mut Stream| __v.take()));
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let s: Value<Stream> = Rc::new(RefCell::new({
        temporary!(__tmp_0: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Stream::from_bytes(
            string_bytes(
                (&(*temporary!(
                    __tmp_0 = Rc::new(RefCell::new({
                        let mut __bytes = (Ptr::<i8>::from_string_literal(b"1 2")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                )
                .upgrade()
                .deref())),
            ),
            ((Stream::OUT) | (Stream::IN)),
        )
    }));
    let _dtor_s = DestroyGuard::new(&s);
    let mut x: i32 = 0_i32;
    {
        (*s.borrow_mut()).extract((&mut x));
    };
    {
        temporary!(__tmp_2: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<Stream > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            (*s.borrow_mut()) = (temporary!(
                __tmp_1 = Rc::new(RefCell::new(Stream::from_bytes(
                    string_bytes(
                        (&(*temporary!(
                            __tmp_2 = Rc::new(RefCell::new({
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"7 8")).to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            }))
                        )
                        .upgrade()
                        .deref()))
                    ),
                    ((Stream::OUT) | (Stream::IN))
                )))
            ))
            .with_mut(|__v: &mut Stream| __v.take());
        }
    };
    {
        (*s.borrow_mut()).extract((&mut x));
    };
    {
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((x)));
    };
    let t: Value<Stream> = Rc::new(RefCell::new(Stream::from_bytes(
        Vec::new(),
        Stream::IN | Stream::OUT,
    )));
    let _dtor_t = DestroyGuard::new(&t);
    {
        let __bytes = (Ptr::<i8>::from_string_literal(b"tt")).to_c_u8_bytes();
        (*t.borrow_mut()).put_str(&__bytes);
    };
    ::std::mem::swap((&mut (*s.borrow_mut())), (&mut (*t.borrow_mut())));
    {
        let mut __tmp_3 = { bytes_to_string((*s.borrow()).contents().to_vec()) };
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&__tmp_3))));
    };
    {
        (*t.borrow_mut()).extract((&mut x));
    };
    {
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((x)));
    };
    ::std::mem::swap((&mut (*s.borrow_mut())), (&mut (*t.borrow_mut())));
    {
        temporary!(__tmp_4: Value<Stream > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            (*s.borrow_mut()) = (temporary!(
                __tmp_4 = Rc::new(RefCell::new(Stream::from_bytes(
                    Vec::new(),
                    Stream::IN | Stream::OUT
                )))
            ))
            .with_mut(|__v: &mut Stream| __v.take());
        }
    };
    {
        let __bytes = (Ptr::<i8>::from_string_literal(b"new")).to_c_u8_bytes();
        (*s.borrow_mut()).put_str(&__bytes);
    };
    {
        {
            let mut __tmp_5 = { bytes_to_string((*s.borrow()).contents().to_vec()) };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&__tmp_5))));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    object!(a, Log::constructor_1());
    object!(b, Log::constructor_1());
    {
        {
            let __bytes = (Ptr::<i8>::from_string_literal(b"abc")).to_c_u8_bytes();
            ((*a.borrow_mut()).os).put_str(&__bytes);
        };
        {
            ((*a.borrow_mut()).os).put((1));
        }
    };
    (*a.borrow_mut()).n = 3;
    assign!(b = RvalueRef(a));
    {
        let __bytes = (Ptr::<i8>::from_string_literal(b"+")).to_c_u8_bytes();
        ((*b.borrow_mut()).os).put_str(&__bytes);
    };
    {
        {
            {
                let mut __tmp_6 = { bytes_to_string(((*b.borrow()).os).contents().to_vec()) };
                libcc2rs::cout()
                    .with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&__tmp_6))));
            };
            {
                let mut __tmp_7 = { { (*b.borrow()).n } };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_7)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    object!(c, Log::constructor_3(RvalueRef::bind(b.as_pointer())));
    {
        {
            let mut __tmp_8 = { bytes_to_string(((*c.borrow()).os).contents().to_vec()) };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&__tmp_8))));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    swap(
        (a.as_pointer()).bind_lvalue(),
        (c.as_pointer()).bind_lvalue(),
    );
    {
        match (
            {
                let mut __tmp_10 = { bytes_to_string(((*a.borrow()).os).contents().to_vec()) };
                libcc2rs::cout()
                    .with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&__tmp_10))));
                libcc2rs::cout()
            },
            { bytes_to_string(((*c.borrow()).os).contents().to_vec()) },
        ) {
            (__tmp_9, mut __tmp_11) => {
                __tmp_9.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&__tmp_11))));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    object!(v, (CxxVector<Src>), |v| CxxVector::construct(
        (v.clone()),
        ()
    ));
    CxxVector::emplace_back(
        (v.as_pointer()).bind_lvalue(),
        (Ptr::<i8>::from_string_literal(b"4 5"),),
    );
    CxxVector::emplace_back(
        (v.as_pointer()).bind_lvalue(),
        (Ptr::<i8>::from_string_literal(b"6"),),
    );
    {
        temporary!(__tmp_13: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_12: Value<Src > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back(
            (v.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_12,
                Src::constructor_1(
                    __tmp_12.as_pointer(),
                    LvalueRef::bind(temporary!(
                        __tmp_13 = Rc::new(RefCell::new({
                            let mut __bytes =
                                (Ptr::<i8>::from_string_literal(b"9 10")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        }))
                    ))
                )
            ))
            .bind_rvalue(),
        )
    };
    {
        let __begin1: Value<RandomAccessIterator<Src>> =
            Rc::new(RefCell::new((*v.borrow()).begin()));
        let __end1: Value<RandomAccessIterator<Src>> = Rc::new(RefCell::new((*v.borrow()).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let e: Ptr<Src> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            {
                {
                    let mut __tmp_14 = { ({ Src::next(LvalueRef::bind((e).clone())) }) };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_14)));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
                }
            };
        }
    }
    {
        temporary!(__tmp_15: Value<RandomAccessIterator<Src> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::erase(
            (v.as_pointer()).bind_lvalue(),
            (temporary!(
                __tmp_15,
                Constructor::construct(
                    (__tmp_15.as_pointer()),
                    (
                        (({ Rc::new(RefCell::new((*v.borrow()).begin())) }).as_pointer())
                            .bind_lvalue_const(),
                    )
                )
            ))
            .bind_parameter_object(),
        )
    };
    {
        match (
            {
                let mut __tmp_17 =
                    { ({ Src::next(LvalueRef::bind(({ (*v.borrow()).element((0_usize)) }))) }) };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_17)));
                libcc2rs::cout()
            },
            { ({ Src::next(LvalueRef::bind(({ (*v.borrow()).element((1_usize)) }))) }) },
        ) {
            (__tmp_16, mut __tmp_18) => {
                __tmp_16.with_mut(|__v: &mut Stream| __v.put((__tmp_18)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    let i1: Value<Stream> = Rc::new(RefCell::new({
        temporary!(__tmp_19: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Stream::from_bytes(
            string_bytes(
                (&(*temporary!(
                    __tmp_19 = Rc::new(RefCell::new({
                        let mut __bytes = (Ptr::<i8>::from_string_literal(b"a b")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                )
                .upgrade()
                .deref())),
            ),
            (Stream::IN) | Stream::IN,
        )
    }));
    let _dtor_i1 = DestroyGuard::new(&i1);
    let i2: Value<Stream> = Rc::new(RefCell::new(Stream::from_bytes(Vec::new(), Stream::IN)));
    let _dtor_i2 = DestroyGuard::new(&i2);
    {
        (*i2.borrow_mut()) = { (*i1.borrow_mut()).take() };
    };
    let w: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_w = DestroyGuard::new(&w);
    {
        (*i2.borrow_mut()).extract_string((&mut (*w.borrow_mut())));
    };
    {
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&(*w.borrow())))));
    };
    {
        temporary!(__tmp_21: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_20: Value<Stream > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            (*i2.borrow_mut()) = (temporary!(
                __tmp_20 = Rc::new(RefCell::new(Stream::from_bytes(
                    string_bytes(
                        (&(*temporary!(
                            __tmp_21 = Rc::new(RefCell::new({
                                let mut __bytes =
                                    (Ptr::<i8>::from_string_literal(b"zz")).to_c_bytes();
                                __bytes.push(0);
                                __bytes
                            }))
                        )
                        .upgrade()
                        .deref()))
                    ),
                    (Stream::IN) | Stream::IN
                )))
            ))
            .with_mut(|__v: &mut Stream| __v.take());
        }
    };
    {
        (*i2.borrow_mut()).extract_string((&mut (*w.borrow_mut())));
    };
    {
        match (
            {
                libcc2rs::cout()
                    .with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&(*w.borrow())))));
                libcc2rs::cout()
            },
            { (*i2.borrow()).is_eof() },
        ) {
            (__tmp_22, mut __tmp_23) => {
                __tmp_22.with_mut(|__v: &mut Stream| __v.put((__tmp_23)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    0
}
pub struct OrphanRuleMarker;
impl Cpp17EmplaceConstructible<CxxAllocator<Self>, (Ptr<i8>,), OrphanRuleMarker> for Src {
    fn emplace_construct(a: LvalueRef<CxxAllocator<Self>>, p: Ptr<Self>, __args: (Ptr<i8>,)) {
        let (args,) = __args;
        let a = a.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            {
                temporary!(__tmp_24: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                Src::constructor_1(
                    __p.clone(),
                    LvalueRef::bind(temporary!(
                        __tmp_24 = Rc::new(RefCell::new({
                            let mut __bytes = (args).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        }))
                    )),
                )
            };
            __p
        });
    }
}
impl Constructor<(RvalueRef<Self>,)> for Log {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        Log::constructor_3(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
impl Constructor<(RvalueRef<Self>,)> for Src {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        Src::constructor_4(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {}
