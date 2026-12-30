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
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_back_insert_iterator_std_vector_char__std_allocator_char___ {
    #[offset(0)]
    #[byte_size(8)]
    container_: Ptr<CxxVector<i8>>,
}
impl std_back_insert_iterator_std_vector_char__std_allocator_char___ {
    pub fn constructor_1(this: Ptr<Self>, container: LvalueRef<CxxVector<i8>>) {
        let container = container.as_pointer();
        field!(this, container_).write((container).clone());
    }
    pub fn operator_assign_3(
        this: LvalueRef<Self>,
        value: RvalueRef<i8>,
    ) -> LvalueRef<std_back_insert_iterator_std_vector_char__std_allocator_char___> {
        let this = this.as_pointer();
        let value = value.as_pointer();
        CxxVector::push_back(
            (this.with(|__s| __s.container_.clone())).bind_lvalue(),
            (value.read()),
        );
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_deref(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_back_insert_iterator_std_vector_char__std_allocator_char___> {
        let this = this.as_pointer();
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_inc_5(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_back_insert_iterator_std_vector_char__std_allocator_char___> {
        let this = this.as_pointer();
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits for std_back_insert_iterator_std_vector_char__std_allocator_char___ {
    type DifferenceType = ();
    type ValueType = ();
    type Pointer = ();
    type Reference = ();
    type IteratorCategory = OutputIteratorTag;
}
pub fn back_inserter_0(
    container: LvalueRef<CxxVector<i8>>,
) -> std_back_insert_iterator_std_vector_char__std_allocator_char___ {
    let container = container.as_pointer();
    return {
        let __v: Value<std_back_insert_iterator_std_vector_char__std_allocator_char___> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_back_insert_iterator_std_vector_char__std_allocator_char___::constructor_1(
            __v.as_pointer(),
            LvalueRef::bind((container).clone()),
        );
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_istreambuf_iterator_char____proxy {
    #[offset(0)]
    value_: i8,
    #[offset(8)]
    #[byte_size(8)]
    buffer_: Ptr<Stream>,
}
impl std_istreambuf_iterator_char____proxy {
    pub fn constructor_1(this: Ptr<Self>, mut value: i8, mut buffer: Ptr<Stream>) {
        field!(this, value_).write(value);
        field!(this, buffer_).write((buffer).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_istreambuf_iterator_char__std_char_traits_char__ {
    #[offset(0)]
    #[byte_size(8)]
    buffer_: Ptr<Stream>,
}
impl std_istreambuf_iterator_char__std_char_traits_char__ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, stream: LvalueRef<Stream>) {
        let stream = stream.as_pointer();
        field!(this, buffer_).write(BufferPointer::buffer(&(stream)));
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> i8 {
        let this = this.const_cast();
        return ((this
            .with(|__s| __s.buffer_.clone())
            .with_mut(|__v: &mut Stream| __v.buffer_peek())) as i8);
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_istreambuf_iterator_char__std_char_traits_char__> {
        let this = this.as_pointer();
        this.with(|__s| __s.buffer_.clone())
            .with_mut(|__v: &mut Stream| __v.buffer_next());
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std_istreambuf_iterator_char____proxy {
        let this = this.as_pointer();
        return {
            let __v: Value<std_istreambuf_iterator_char____proxy> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            std_istreambuf_iterator_char____proxy::constructor_1(
                __v.as_pointer(),
                ((this
                    .with(|__s| __s.buffer_.clone())
                    .with_mut(|__v: &mut Stream| __v.buffer_next())) as i8),
                this.with(|__s| __s.buffer_.clone()),
            );
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn equal(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_istreambuf_iterator_char__std_char_traits_char__>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return ({
            (({
                std_istreambuf_iterator_char__std_char_traits_char__::__at_end(LvalueRef::bind(
                    this.clone(),
                ))
            }) as i32)
        } == {
            (({
                std_istreambuf_iterator_char__std_char_traits_char__::__at_end(LvalueRef::bind(
                    (other).clone(),
                ))
            }) as i32)
        });
    }
    pub fn __at_end(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ((this.with(|__s| __s.buffer_.clone())).is_null())
            || (this
                .with(|__s| __s.buffer_.clone())
                .with_mut(|__v: &mut Stream| __v.buffer_peek())
                == (-1_i32 as i32));
    }
}
impl IteratorTraits for std_istreambuf_iterator_char__std_char_traits_char__ {
    type DifferenceType = i64;
    type ValueType = i8;
    type Pointer = Ptr<i8>;
    type Reference = i8;
    type IteratorCategory = InputIteratorTag;
}
impl Default for std_istreambuf_iterator_char__std_char_traits_char__ {
    fn default() -> Self {
        {
            std_istreambuf_iterator_char__std_char_traits_char__ {
                buffer_: Ptr::<Stream>::null(),
            }
        }
    }
}
pub fn operator_eq_1(
    a: LvalueRef<Const<std_istreambuf_iterator_char__std_char_traits_char__>>,
    b: LvalueRef<Const<std_istreambuf_iterator_char__std_char_traits_char__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({
        std_istreambuf_iterator_char__std_char_traits_char__::equal(
            LvalueRef::bind((a).clone()),
            LvalueRef::bind((b).clone()),
        )
    });
}
pub fn operator_ne_2(
    a: LvalueRef<Const<std_istreambuf_iterator_char__std_char_traits_char__>>,
    b: LvalueRef<Const<std_istreambuf_iterator_char__std_char_traits_char__>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return !({
        std_istreambuf_iterator_char__std_char_traits_char__::equal(
            LvalueRef::bind((a).clone()),
            LvalueRef::bind((b).clone()),
        )
    });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_ostreambuf_iterator_char__std_char_traits_char__ {
    #[offset(0)]
    #[byte_size(8)]
    buffer_: Ptr<Stream>,
    #[offset(8)]
    failed_: bool,
}
impl std_ostreambuf_iterator_char__std_char_traits_char__ {
    pub fn constructor_1(this: Ptr<Self>, stream: LvalueRef<Stream>) {
        let stream = stream.as_pointer();
        field!(this, buffer_).write(BufferPointer::buffer(&(stream)));
        field!(this, failed_).write((this.with(|__s| __s.buffer_.clone())).is_null());
    }
    pub fn operator_assign_3(
        this: LvalueRef<Self>,
        mut value: i8,
    ) -> LvalueRef<std_ostreambuf_iterator_char__std_char_traits_char__> {
        let this = this.as_pointer();
        if (!(this.with(|__s| __s.failed_)))
            && (if this
                .with(|__s| __s.buffer_.clone())
                .with_mut(|__v: &mut Stream| __v.buffer_write(&[(value) as u8]))
                == 1
            {
                (value) as u8 as i32
            } else {
                -1
            } == (-1_i32 as i32))
        {
            field!(this, failed_).write(true);
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_deref(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_ostreambuf_iterator_char__std_char_traits_char__> {
        let this = this.as_pointer();
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_inc_5(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_ostreambuf_iterator_char__std_char_traits_char__> {
        let this = this.as_pointer();
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits for std_ostreambuf_iterator_char__std_char_traits_char__ {
    type DifferenceType = ();
    type ValueType = ();
    type Pointer = ();
    type Reference = ();
    type IteratorCategory = OutputIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct CoutRedirect {
    #[offset(0)]
    #[byte_size(8)]
    pub old: Ptr<Stream>,
}
impl CoutRedirect {
    pub fn constructor_1(this: Ptr<Self>, mut b: Ptr<Stream>) {
        field!(this, old).write(BufferPointer::set_buffer(
            &(libcc2rs::cout()),
            ((b).clone()),
        ));
    }
}
impl Destructible for CoutRedirect {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        BufferPointer::set_buffer(&(libcc2rs::cout()), (this.with(|__s| __s.old.clone())));
    }
}
pub fn say_3(mut n: i32) {
    {
        {
            {
                let __bytes = (Ptr::<i8>::from_string_literal(b"said ")).to_c_u8_bytes();
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((n)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.endl());
        }
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        let o: Value<Stream> = Rc::new(RefCell::new(
            (Ptr::<i8>::from_string_literal(b"/tmp/n1.txt"))
                .with_c_bytes(|__path| Stream::from_file(__path, (Stream::OUT) | Stream::OUT)),
        ));
        let _dtor_o = DestroyGuard::new(&o);
        {
            let __bytes =
                (Ptr::<i8>::from_string_literal(b"hello world\nline two\n")).to_c_u8_bytes();
            (*o.borrow_mut()).put_str(&__bytes);
        };
    }
    let in_: Value<Stream> = Rc::new(RefCell::new(
        (Ptr::<i8>::from_string_literal(b"/tmp/n1.txt"))
            .with_c_bytes(|__path| Stream::from_file(__path, (Stream::IN) | Stream::IN)),
    ));
    let _dtor_in_ = DestroyGuard::new(&in_);
    object!(all, (Vec<i8>), |all| {
        temporary!(__tmp_0: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_0 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
            basic_string_construct_4(
                all.clone(),
                ({
                    let __v: Value<std_istreambuf_iterator_char__std_char_traits_char__> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_istreambuf_iterator_char__std_char_traits_char__::constructor_2(
                        __v.as_pointer(),
                        LvalueRef::bind(in_.as_pointer()),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }),
                <std_istreambuf_iterator_char__std_char_traits_char__>::default(),
                LvalueRef::bind(__tmp_0.as_pointer()),
            )
        })
    });
    {
        match (
            {
                let mut __tmp_2 = { (((*all.borrow()).len() - 1) as u64) };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_2)));
                libcc2rs::cout()
            },
            { (*in_.borrow()).is_eof() },
        ) {
            (__tmp_1, mut __tmp_3) => {
                __tmp_1.with_mut(|__v: &mut Stream| __v.put((__tmp_3)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    (*in_.borrow_mut()).clear((Stream::GOOD));
    {
        let mut __tmp_4 = { (0_i64) };
        (*in_.borrow_mut()).seek_read((__tmp_4), 0);
    };
    let ss: Value<Stream> = Rc::new(RefCell::new(Stream::from_bytes(
        Vec::new(),
        Stream::IN | Stream::OUT,
    )));
    let _dtor_ss = DestroyGuard::new(&ss);
    {
        let mut __tmp_5 = { (in_.as_pointer()) };
        (*ss.borrow_mut()).put_buffer(&(__tmp_5));
    };
    {
        temporary!(__tmp_6: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| {
                __v.put_str(&string_bytes(
                    (&(*temporary!(
                        __tmp_6 = Rc::new(RefCell::new(bytes_to_string(
                            (*ss.borrow()).contents().to_vec()
                        )))
                    )
                    .upgrade()
                    .deref())),
                ))
            });
        }
    };
    {
        temporary!(__tmp_7: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_8: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_7 = Rc::new(RefCell::new(RandomAccessIterator::Vec((all.decay())))));
            temporary!(
                __tmp_8 = Rc::new(RefCell::new(RandomAccessIterator::Vec(
                    (all.decay()).to_last()
                )))
            );
            copy_5(
                ParameterObject::bind(__tmp_7.as_pointer()),
                ParameterObject::bind(__tmp_8.as_pointer()),
                {
                    let __v: Value<std_ostreambuf_iterator_char__std_char_traits_char__> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_ostreambuf_iterator_char__std_char_traits_char__::constructor_1(
                        __v.as_pointer(),
                        LvalueRef::bind(libcc2rs::cout()),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
            )
        })
    };
    let is: Value<Stream> = Rc::new(RefCell::new({
        temporary!(__tmp_9: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Stream::from_bytes(
            string_bytes(
                (&(*temporary!(
                    __tmp_9 = Rc::new(RefCell::new({
                        let mut __bytes = (Ptr::<i8>::from_string_literal(b"a b c")).to_c_bytes();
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
    let _dtor_is = DestroyGuard::new(&is);
    object!(v, (CxxVector<i8>), |v| CxxVector::construct(
        (v.clone()),
        ()
    ));
    ({
        copy_6(
            {
                let __v: Value<std_istreambuf_iterator_char__std_char_traits_char__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_istreambuf_iterator_char__std_char_traits_char__::constructor_2(
                    __v.as_pointer(),
                    LvalueRef::bind(is.as_pointer()),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            <std_istreambuf_iterator_char__std_char_traits_char__>::default(),
            ({ back_inserter_0(LvalueRef::bind(v.as_pointer())) }),
        )
    });
    {
        {
            let mut __tmp_10 = { (((*v.borrow()).size()) as u64) };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_10)));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    object!(w, (CxxVector<i8>), |w| {
        temporary!(__tmp_11: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_11 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
            vector_construct_values_7(
                w.clone(),
                {
                    let __v: Value<std_istreambuf_iterator_char__std_char_traits_char__> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_istreambuf_iterator_char__std_char_traits_char__::constructor_2(
                        __v.as_pointer(),
                        LvalueRef::bind(ss.as_pointer()),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                <std_istreambuf_iterator_char__std_char_traits_char__>::default(),
                LvalueRef::bind(__tmp_11.as_pointer()),
            )
        })
    });
    {
        {
            let mut __tmp_12 = { (((*w.borrow()).size()) as u64) };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_12)));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    let cap: Value<Stream> = Rc::new(RefCell::new(Stream::from_bytes(Vec::new(), Stream::OUT)));
    let _dtor_cap = DestroyGuard::new(&cap);
    {
        object!(r, CoutRedirect::constructor_1((cap.as_pointer())));
        ({ say_3(3) });
        {
            {
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                        __v.with_flags(Stream::HEX, Stream::BASEFIELD)
                    });
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((255)));
                }
            };
            {
                libcc2rs::cout()
                    .with_mut(|__v: &mut Stream| __v.with_flags(Stream::DEC, Stream::BASEFIELD));
            }
        };
    }
    {
        temporary!(__tmp_14: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match ({
                let __bytes = (Ptr::<i8>::from_string_literal(b"[")).to_c_u8_bytes();
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                libcc2rs::cout()
            },)
            {
                (__tmp_13,) => {
                    __tmp_13.with_mut(|__v: &mut Stream| {
                        __v.put_str(&string_bytes(
                            (&(*temporary!(
                                __tmp_14 = Rc::new(RefCell::new(bytes_to_string(
                                    (*cap.borrow()).contents().to_vec()
                                )))
                            )
                            .upgrade()
                            .deref())),
                        ))
                    });
                }
            };
            {
                let __bytes = (Ptr::<i8>::from_string_literal(b"]\n")).to_c_u8_bytes();
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
            }
        }
    };
    let input: Value<Stream> = Rc::new(RefCell::new({
        temporary!(__tmp_15: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Stream::from_bytes(
            string_bytes(
                (&(*temporary!(
                    __tmp_15 = Rc::new(RefCell::new({
                        let mut __bytes =
                            (Ptr::<i8>::from_string_literal(b"7 8 word\nrest of line\n"))
                                .to_c_bytes();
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
    let _dtor_input = DestroyGuard::new(&input);
    let mut old: Ptr<Stream> = BufferPointer::set_buffer(&(libcc2rs::cin()), (input.as_pointer()));
    let mut a: i32 = 0_i32;
    let mut b: i32 = 0_i32;
    let s: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_s = DestroyGuard::new(&s);
    {
        {
            {
                libcc2rs::cin().with_mut(|__v: &mut Stream| __v.extract((&mut a)));
            };
            {
                libcc2rs::cin().with_mut(|__v: &mut Stream| __v.extract((&mut b)));
            }
        };
        {
            libcc2rs::cin()
                .with_mut(|__v: &mut Stream| __v.extract_string((&mut (*s.borrow_mut()))));
        }
    };
    {
        libcc2rs::cin().with_mut(|__v: &mut Stream| __v.ignore(1, -1));
    };
    let l: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_l = DestroyGuard::new(&l);
    {
        libcc2rs::cin().with_mut(|__v: &mut Stream| __v.get_line((&mut (*l.borrow_mut())), b'\n'));
    };
    {
        match (
            {
                {
                    {
                        {
                            {
                                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((a + b)));
                            };
                            {
                                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                                    __v.put_str(&string_bytes((&(*s.borrow()))))
                                });
                            }
                        };
                        {
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('|' as i8)));
                        }
                    };
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| {
                            __v.put_str(&string_bytes((&(*l.borrow()))))
                        });
                    }
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('|' as i8)));
                    libcc2rs::cout()
                }
            },
            { (*libcc2rs::cin().upgrade().deref()).is_good() },
        ) {
            (__tmp_16, mut __tmp_17) => {
                __tmp_16.with_mut(|__v: &mut Stream| __v.put((__tmp_17)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    libcc2rs::cin().with_mut(|__v: &mut Stream| __v.get());
    {
        {
            let mut __tmp_18 = { (*libcc2rs::cin().upgrade().deref()).is_eof() };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_18)));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    BufferPointer::set_buffer(&(libcc2rs::cin()), ((old).clone()));
    {
        {
            let mut __tmp_19 = { (*libcc2rs::cin().upgrade().deref()).is_good() };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_19)));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    let sb: Value<Stream> = Rc::new(RefCell::new(Stream::from_bytes(
        Vec::new(),
        Stream::IN | Stream::OUT,
    )));
    let _dtor_sb = DestroyGuard::new(&sb);
    let os: Value<Stream> = Rc::new(RefCell::new(Stream::over((sb.as_pointer()))));
    let _dtor_os = DestroyGuard::new(&os);
    {
        {
            let __bytes = (Ptr::<i8>::from_string_literal(b"to buf ")).to_c_u8_bytes();
            (*os.borrow_mut()).put_str(&__bytes);
        };
        {
            (*os.borrow_mut()).put((1.5_f64));
        }
    };
    {
        temporary!(__tmp_20: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                    __v.put_str(&string_bytes(
                        (&(*temporary!(
                            __tmp_20 = Rc::new(RefCell::new(bytes_to_string(
                                (*sb.borrow()).contents().to_vec()
                            )))
                        )
                        .upgrade()
                        .deref())),
                    ))
                });
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        }
    };
    let mut p: Ptr<Stream> = BufferPointer::buffer(&(os.as_pointer()));
    {
        match (
            match (
                match (
                    match (
                        {
                            let mut __tmp_25 = { ({ (p).clone() } == { (sb.as_pointer()) }) };
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_25)));
                            libcc2rs::cout()
                        },
                        { ((p.with_mut(|__v: &mut Stream| __v.buffer_peek())) as i8) },
                    ) {
                        (__tmp_24, mut __tmp_26) => {
                            __tmp_24.with_mut(|__v: &mut Stream| __v.put((__tmp_26)));
                            (__tmp_24).clone()
                        }
                    },
                    { ((p.with_mut(|__v: &mut Stream| __v.buffer_next())) as i8) },
                ) {
                    (__tmp_23, mut __tmp_27) => {
                        __tmp_23.with_mut(|__v: &mut Stream| __v.put((__tmp_27)));
                        (__tmp_23).clone()
                    }
                },
                {
                    ((p.with_mut(|__b0| {
                        (*__b0).buffer_next();
                        (*__b0).buffer_peek()
                    })) as i8)
                },
            ) {
                (__tmp_22, mut __tmp_28) => {
                    __tmp_22.with_mut(|__v: &mut Stream| __v.put((__tmp_28)));
                    (__tmp_22).clone()
                }
            },
            { (*p.upgrade().deref()).buffer_available() },
        ) {
            (__tmp_21, mut __tmp_29) => {
                __tmp_21.with_mut(|__v: &mut Stream| __v.put((__tmp_29)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    (Ptr::<i8>::from_string_literal(b"xyz")).with_slice((3_i64) as usize, |__chars| {
        let __bytes: Vec<u8> = __chars.iter().map(|&__c| __c as u8).collect();
        p.with_mut(|__v: &mut Stream| __v.buffer_write(&__bytes))
    });
    if p.with_mut(|__v: &mut Stream| __v.buffer_write(&[('!' as i8) as u8])) == 1 {
        ('!' as i8) as u8 as i32
    } else {
        -1
    };
    {
        temporary!(__tmp_30: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                    __v.put_str(&string_bytes(
                        (&(*temporary!(
                            __tmp_30 = Rc::new(RefCell::new(bytes_to_string(
                                (*sb.borrow()).contents().to_vec()
                            )))
                        )
                        .upgrade()
                        .deref())),
                    ))
                });
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        }
    };
    let buf: Value<Box<[i8]>> = Rc::new(RefCell::new((0..4).map(|_| 0_i8).collect::<Box<[i8]>>()));
    {
        temporary!(__tmp_35: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                match ({
                    let mut __tmp_33 = {
                        {
                            let mut __tmp_34 = { buf.decay() };
                            let __bytes =
                                p.with_mut(|__v: &mut Stream| __v.buffer_read((3_i64) as usize));
                            (__tmp_34).with_slice_mut(__bytes.len(), |__chars| {
                                for (__c, __byte) in __chars.iter_mut().zip(&__bytes) {
                                    *__c = *__byte as i8;
                                }
                            });
                            __bytes.len() as i64
                        }
                    };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_33)));
                    libcc2rs::cout()
                },)
                {
                    (__tmp_32,) => {
                        __tmp_32.with_mut(|__v: &mut Stream| {
                            __v.put_str(&string_bytes(
                                (&(*temporary!(
                                    __tmp_35 = Rc::new(RefCell::new({
                                        let mut __v = Vec::with_capacity((3_usize) + 1);
                                        (buf.decay()).with_slice((3_usize), |__s| {
                                            __v.extend_from_slice(__s)
                                        });
                                        __v.push(0);
                                        __v
                                    }))
                                )
                                .upgrade()
                                .deref())),
                            ))
                        });
                        (__tmp_32).clone()
                    }
                },
                { ((p.with_mut(|__v: &mut Stream| __v.buffer_back(None))) as i8) },
            ) {
                (__tmp_31, mut __tmp_36) => {
                    __tmp_31.with_mut(|__v: &mut Stream| __v.put((__tmp_36)));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        }
    };
    let none: Value<Stream> = Rc::new(RefCell::new(Stream::from_bytes(Vec::new(), Stream::OUT)));
    let _dtor_none = DestroyGuard::new(&none);
    let empty: Value<Stream> = Rc::new(RefCell::new({
        temporary!(__tmp_37: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Stream::from_bytes(
            string_bytes(
                (&(*temporary!(
                    __tmp_37 = Rc::new(RefCell::new({
                        let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_bytes();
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
    let _dtor_empty = DestroyGuard::new(&empty);
    {
        let mut __tmp_38 = { (empty.as_pointer()) };
        (*none.borrow_mut()).put_buffer(&(__tmp_38));
    };
    {
        {
            let mut __tmp_39 = { (*none.borrow()).is_failed() };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_39)));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    let f: Value<Stream> = Rc::new(RefCell::new(
        (Ptr::<i8>::from_string_literal(b"/tmp/n1b.txt"))
            .with_c_bytes(|__path| Stream::from_file(__path, (Stream::OUT) | Stream::OUT)),
    ));
    let _dtor_f = DestroyGuard::new(&f);
    let out: Ptr<Stream> = f.as_pointer();
    {
        temporary!(__tmp_41: Value<Stream > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let mut __tmp_40 = {
                (temporary!(
                    __tmp_41 = Rc::new(RefCell::new(
                        (Ptr::<i8>::from_string_literal(b"/tmp/n1.txt")).with_c_bytes(|__path| {
                            Stream::from_file(__path, (Stream::IN) | Stream::IN)
                        })
                    ))
                ))
            };
            out.with_mut(|__v: &mut Stream| __v.put_buffer(&(__tmp_40)));
        }
    };
    (*f.borrow_mut()).close();
    let back: Value<Stream> = Rc::new(RefCell::new(
        (Ptr::<i8>::from_string_literal(b"/tmp/n1b.txt"))
            .with_c_bytes(|__path| Stream::from_file(__path, (Stream::IN) | Stream::IN)),
    ));
    let _dtor_back = DestroyGuard::new(&back);
    let line: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_line = DestroyGuard::new(&line);
    'loop_: while !(*{
        (*back.borrow_mut()).get_line((&mut (*line.borrow_mut())), b'\n');
        back.as_pointer()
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
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((';' as i8)));
            }
        };
    }
    {
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
    };
    match (Ptr::<i8>::from_string_literal(b"/tmp/n1.txt")).with_c_os_str(|__path| {
        ::std::fs::remove_file(__path).or_else(|_| ::std::fs::remove_dir(__path))
    }) {
        Ok(()) => 0,
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e.raw_os_error().unwrap_or(::libc::EIO));
            -1
        }
    };
    match (Ptr::<i8>::from_string_literal(b"/tmp/n1b.txt")).with_c_os_str(|__path| {
        ::std::fs::remove_file(__path).or_else(|_| ::std::fs::remove_dir(__path))
    }) {
        Ok(()) => 0,
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e.raw_os_error().unwrap_or(::libc::EIO));
            -1
        }
    };
    0
}
pub fn copy_5(
    first: ParameterObject<RandomAccessIterator<i8>>,
    last: ParameterObject<RandomAccessIterator<i8>>,
    out: std_ostreambuf_iterator_char__std_char_traits_char__,
) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let out: Value<std_ostreambuf_iterator_char__std_char_traits_char__> =
        Rc::new(RefCell::new(out));
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            std_ostreambuf_iterator_char__std_char_traits_char__::operator_assign_3(
                LvalueRef::bind(
                    ({
                        std_ostreambuf_iterator_char__std_char_traits_char__::operator_deref(
                            LvalueRef::bind(out.as_pointer()),
                        )
                    })
                    .as_pointer(),
                ),
                ((Indirection::indirection(((first).clone()).bind_lvalue_const()))
                    .as_pointer()
                    .read()),
            );
            std_ostreambuf_iterator_char__std_char_traits_char__::operator_inc_5(LvalueRef::bind(
                out.as_pointer(),
            ));
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    return (*out.borrow()).clone();
}
pub fn copy_6(
    first: std_istreambuf_iterator_char__std_char_traits_char__,
    last: std_istreambuf_iterator_char__std_char_traits_char__,
    out: std_back_insert_iterator_std_vector_char__std_allocator_char___,
) -> std_back_insert_iterator_std_vector_char__std_allocator_char___ {
    let first: Value<std_istreambuf_iterator_char__std_char_traits_char__> =
        Rc::new(RefCell::new(first));
    let last: Value<std_istreambuf_iterator_char__std_char_traits_char__> =
        Rc::new(RefCell::new(last));
    let out: Value<std_back_insert_iterator_std_vector_char__std_allocator_char___> =
        Rc::new(RefCell::new(out));
    'loop_: while ({
        operator_ne_2(
            LvalueRef::bind(first.as_pointer()),
            LvalueRef::bind(last.as_pointer()),
        )
    }) {
        'for_body: {
            {
                temporary!(__tmp_42: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                ({
                    temporary!(
                        __tmp_42 = Rc::new(RefCell::new(
                            ({
                                std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                                    LvalueRef::bind(first.as_pointer()),
                                )
                            })
                        ))
                    );
                    std_back_insert_iterator_std_vector_char__std_allocator_char___ :: operator_assign_3 ( LvalueRef::bind((( { std_back_insert_iterator_std_vector_char__std_allocator_char___ :: operator_deref ( LvalueRef::bind(out .as_pointer() ) , ) } ) ).as_pointer() ) , RvalueRef ::bind ( __tmp_42.as_pointer() ) , )
                })
            };
            std_back_insert_iterator_std_vector_char__std_allocator_char___::operator_inc_5(
                LvalueRef::bind(out.as_pointer()),
            );
        }
        std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(LvalueRef::bind(
            first.as_pointer(),
        ));
    }
    return (*out.borrow()).clone();
}
pub fn basic_string_construct_4(
    __return: Ptr<Vec<i8>>,
    first: std_istreambuf_iterator_char__std_char_traits_char__,
    last: std_istreambuf_iterator_char__std_char_traits_char__,
    _a2: LvalueRef<Const<CxxAllocator<i8>>>,
) {
    let _a2 = _a2.const_cast();
    let first: Value<std_istreambuf_iterator_char__std_char_traits_char__> =
        Rc::new(RefCell::new(first));
    let last: Value<std_istreambuf_iterator_char__std_char_traits_char__> =
        Rc::new(RefCell::new(last));
    let string: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
    let _dtor_string = DestroyGuard::new(&string);
    'loop_: while ({
        operator_ne_2(
            LvalueRef::bind(first.as_pointer()),
            LvalueRef::bind(last.as_pointer()),
        )
    }) {
        'for_body: {
            {
                let mut __tmp_43 = {
                    ({
                        std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                            LvalueRef::bind(first.as_pointer()),
                        )
                    })
                };
                string.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push((__tmp_43));
                    (*__b0).push(0)
                })
            };
        }
        std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(LvalueRef::bind(
            first.as_pointer(),
        ));
    }
    __return.write((*string.borrow_mut()).take_chars());
    return;
}
pub fn vector_construct_values_7(
    __return: Ptr<CxxVector<i8>>,
    first: std_istreambuf_iterator_char__std_char_traits_char__,
    last: std_istreambuf_iterator_char__std_char_traits_char__,
    allocator: LvalueRef<Const<CxxAllocator<i8>>>,
) {
    let allocator = allocator.const_cast();
    let first: Value<std_istreambuf_iterator_char__std_char_traits_char__> =
        Rc::new(RefCell::new(first));
    let last: Value<std_istreambuf_iterator_char__std_char_traits_char__> =
        Rc::new(RefCell::new(last));
    object!(result, (CxxVector<i8>), |result| CxxVector::construct(
        (result.clone()),
        (((allocator).clone()).bind_lvalue_const(),)
    ));
    'loop_: while ({
        operator_ne_2(
            LvalueRef::bind(first.as_pointer()),
            LvalueRef::bind(last.as_pointer()),
        )
    }) {
        'for_body: {
            CxxVector::emplace_back(
                (result.as_pointer()).bind_lvalue(),
                ({
                    std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                        LvalueRef::bind(first.as_pointer()),
                    )
                }),
            );
        }
        std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(LvalueRef::bind(
            first.as_pointer(),
        ));
    }
    CxxVector::construct((__return.clone()), ((result.as_pointer()).bind_rvalue(),));
    return;
}
impl Swappable for std_istreambuf_iterator_char__std_char_traits_char__ {
    fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = t.as_pointer();
        let u = u.as_pointer();
        swap(((t).clone()).bind_lvalue(), ((u).clone()).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std_istreambuf_iterator_char__std_char_traits_char__ {
    type IndirectionResult = i8;
    fn indirection(a: LvalueRef<Const<Self>>) -> i8 {
        let a = a.const_cast();
        ({ Self::operator_deref(LvalueRef::bind((a).clone())) })
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std_istreambuf_iterator_char__std_char_traits_char__ {
    type PrefixIncrementResult = LvalueRef<Self>;
    fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = a.as_pointer();
        LvalueRef::bind(({ Self::operator_inc_6(LvalueRef::bind((a).clone())) }).as_pointer())
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std_istreambuf_iterator_char__std_char_traits_char__ {
    type PostfixIncrementResult = std_istreambuf_iterator_char____proxy;
    fn postfix_increment(__return: Ptr<std_istreambuf_iterator_char____proxy>, a: LvalueRef<Self>) {
        let a = a.as_pointer();
        __return.write(({ Self::operator_post_inc_7(LvalueRef::bind((a).clone()), 0) }));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std_istreambuf_iterator_char__std_char_traits_char__
{
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write(args.read());
    }
}
impl Cpp17EqualityComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std_istreambuf_iterator_char__std_char_traits_char__
{
    type EqualResult = bool;
    fn equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return
            .write(({ operator_eq_1(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }));
    }
}
impl NotEqualComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std_istreambuf_iterator_char__std_char_traits_char__
{
    type NotEqualResult = bool;
    fn not_equal(__return: Ptr<bool>, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = a.const_cast();
        let b = b.const_cast();
        __return
            .write(({ operator_ne_2(LvalueRef::bind((a).clone()), LvalueRef::bind((b).clone())) }));
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_istreambuf_iterator_char__std_char_traits_char__ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
pub fn __cpp2rust_init_globals() {}
