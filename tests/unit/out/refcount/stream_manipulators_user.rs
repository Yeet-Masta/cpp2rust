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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct P {
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    pub y: i32,
}
pub fn operator_shl_0(o: LvalueRef<Stream>, p: LvalueRef<Const<P>>) -> LvalueRef<Stream> {
    let o = o.as_pointer();
    let p = p.const_cast();
    return LvalueRef::bind({
        {
            {
                {
                    {
                        let __bytes = (Ptr::<i8>::from_string_literal(b"(")).to_c_u8_bytes();
                        o.with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                    };
                    {
                        let mut __tmp_0 = { p.with(|__s| __s.x) };
                        o.with_mut(|__v: &mut Stream| __v.put((__tmp_0)));
                    }
                };
                {
                    let __bytes = (Ptr::<i8>::from_string_literal(b",")).to_c_u8_bytes();
                    o.with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                }
            };
            {
                let mut __tmp_1 = { p.with(|__s| __s.y) };
                o.with_mut(|__v: &mut Stream| __v.put((__tmp_1)));
            }
        };
        {
            let __bytes = (Ptr::<i8>::from_string_literal(b")")).to_c_u8_bytes();
            o.with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
            (o).clone()
        }
    });
}
pub fn operator_shr_1(i: LvalueRef<Stream>, p: LvalueRef<P>) -> LvalueRef<Stream> {
    let i = i.as_pointer();
    let p = p.as_pointer();
    return LvalueRef::bind({
        field!(p, x).with_mut(|__b0| {
            i.with_mut(|__v: &mut Stream| __v.extract(__b0));
        });
        field!(p, y).with_mut(|__b0| {
            i.with_mut(|__v: &mut Stream| __v.extract(__b0));
            (i).clone()
        })
    });
}
pub fn tab_2(o: LvalueRef<Stream>) -> LvalueRef<Stream> {
    let o = o.as_pointer();
    return LvalueRef::bind({
        let __bytes = (Ptr::<i8>::from_string_literal(b"\t")).to_c_u8_bytes();
        o.with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
        (o).clone()
    });
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let s: Value<Stream> = Rc::new(RefCell::new(Stream::from_bytes(
        Vec::new(),
        Stream::IN | Stream::OUT,
    )));
    let _dtor_s = DestroyGuard::new(&s);
    {
        temporary!(__tmp_7: Value<P > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (
            match (
                match (
                    match (
                        match (
                            ({
                                basic_ostream_operator_LessLess_3(
                                    LvalueRef::bind(
                                        ({
                                            temporary!(
                                                __tmp_7 = Rc::new(RefCell::new(P { x: 1, y: 2 }))
                                            );
                                            operator_shl_0(
                                                LvalueRef::bind(s.as_pointer()),
                                                LvalueRef::bind(__tmp_7.as_pointer()),
                                            )
                                        })
                                        .as_pointer(),
                                    ),
                                    FnPtr::<fn(LvalueRef<Stream>) -> LvalueRef<Stream>>::new(tab_2),
                                )
                            })
                            .as_pointer(),
                            { SetWidth((5)) },
                        ) {
                            (__tmp_6, mut __tmp_8) => {
                                __tmp_6.with_mut(|__v: &mut Stream| __v.put((__tmp_8)));
                                (__tmp_6).clone()
                            }
                        },
                        { SetFill(('0' as i8)) },
                    ) {
                        (__tmp_5, mut __tmp_9) => {
                            __tmp_5.with_mut(|__v: &mut Stream| __v.put((__tmp_9)));
                            (__tmp_5).clone()
                        }
                    },
                ) {
                    (__tmp_4,) => {
                        __tmp_4.with_mut(|__v: &mut Stream| __v.put((42)));
                        (__tmp_4).clone()
                    }
                },
            ) {
                (__tmp_3,) => {
                    __tmp_3.with_mut(|__v: &mut Stream| {
                        __v.with_flags(Stream::HEX, Stream::BASEFIELD)
                    });
                    (__tmp_3).clone()
                }
            },
        ) {
            (__tmp_2,) => {
                __tmp_2.with_mut(|__v: &mut Stream| __v.put((255)));
            }
        }
    };
    {
        {
            let mut __tmp_10 = { bytes_to_string((*s.borrow()).contents().to_vec()) };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&__tmp_10))));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.endl());
        }
    };
    let i: Value<Stream> = Rc::new(RefCell::new({
        temporary!(__tmp_11: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (temporary!(
            __tmp_11 = Rc::new(RefCell::new({
                let mut __bytes = (Ptr::<i8>::from_string_literal(b"3 4 x")).to_c_bytes();
                __bytes.push(0);
                __bytes
            }))
        ))
        .with_mut(|__b0| {
            Stream::from_bytes(
                string_bytes(&std::mem::replace(__b0, vec![0])),
                (Stream::IN) | Stream::IN,
            )
        })
    }));
    let _dtor_i = DestroyGuard::new(&i);
    let p: Value<P> = Rc::new(RefCell::new(<P>::default()));
    operator_shr_1(
        LvalueRef::bind(i.as_pointer()),
        LvalueRef::bind(p.as_pointer()),
    );
    let r: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_r = DestroyGuard::new(&r);
    {
        (*i.borrow_mut()).extract_string((&mut (*r.borrow_mut())));
    };
    match (
        match (
            match (
                match (
                    ({
                        operator_shl_0(
                            LvalueRef::bind(libcc2rs::cout()),
                            LvalueRef::bind(p.as_pointer()),
                        )
                    })
                    .as_pointer(),
                    { (*r.borrow()).clone() },
                ) {
                    (__tmp_15, mut __tmp_16) => {
                        __tmp_15
                            .with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&__tmp_16))));
                        (__tmp_15).clone()
                    }
                },
            ) {
                (__tmp_14,) => {
                    __tmp_14.with_mut(|__v: &mut Stream| {
                        __v.with_flags(Stream::BOOLALPHA, Stream::BOOLALPHA)
                    });
                    (__tmp_14).clone()
                }
            },
        ) {
            (__tmp_13,) => {
                __tmp_13.with_mut(|__v: &mut Stream| __v.put((true)));
                (__tmp_13).clone()
            }
        },
    ) {
        (__tmp_12,) => {
            __tmp_12.with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    let mut bad: i32 = 0_i32;
    if (*{
        (*i.borrow_mut()).extract((&mut bad));
        i.as_pointer()
    }
    .upgrade()
    .deref())
    .is_failed()
    {
        {
            let __bytes = (Ptr::<i8>::from_string_literal(b"eof\n")).to_c_u8_bytes();
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
        };
    }
    let line: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_line = DestroyGuard::new(&line);
    let l: Value<Stream> = Rc::new(RefCell::new({
        temporary!(__tmp_17: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        (temporary!(
            __tmp_17 = Rc::new(RefCell::new({
                let mut __bytes = (Ptr::<i8>::from_string_literal(b"a\nb")).to_c_bytes();
                __bytes.push(0);
                __bytes
            }))
        ))
        .with_mut(|__b0| {
            Stream::from_bytes(
                string_bytes(&std::mem::replace(__b0, vec![0])),
                (Stream::IN) | Stream::IN,
            )
        })
    }));
    let _dtor_l = DestroyGuard::new(&l);
    'loop_: while !(*{
        (*l.borrow_mut()).get_line((&mut (*line.borrow_mut())), b'\n');
        l.as_pointer()
    }
    .upgrade()
    .deref())
    .is_failed()
    {
        {
            {
                libcc2rs::cout()
                    .with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&(*line.borrow())))));
            };
            {
                let __bytes = (Ptr::<i8>::from_string_literal(b";")).to_c_u8_bytes();
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
            }
        };
    }
    {
        {
            match (
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                        __v.with_flags(Stream::FIXED, Stream::FLOATFIELD)
                    });
                    libcc2rs::cout()
                },
                { SetPrecision((2)) },
            ) {
                (__tmp_18, mut __tmp_19) => {
                    __tmp_18.with_mut(|__v: &mut Stream| __v.put((__tmp_19)));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((1.5_f64)));
            }
        };
        {
            let __bytes = (Ptr::<i8>::from_string_literal(b"\n")).to_c_u8_bytes();
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
        }
    };
    0
}
pub fn basic_ostream_operator_LessLess_3(
    self_: LvalueRef<Stream>,
    mut f: FnPtr<fn(LvalueRef<Stream>) -> LvalueRef<Stream>>,
) -> LvalueRef<Stream> {
    let self_ = self_.as_pointer();
    return LvalueRef::bind(({ f.call(LvalueRef::bind((self_).clone())) }).as_pointer());
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {}
