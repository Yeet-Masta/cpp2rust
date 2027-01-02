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
pub struct __mbstate_t {
    #[offset(0)]
    pub __count: i32,
    #[offset(4)]
    pub __value: u32,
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
impl std_istreambuf_iterator_char____proxy {}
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
        return (field!(this, buffer_)
            .cloned()
            .with_mut(|__v: &mut Stream| __v.buffer_peek())) as i8;
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_istreambuf_iterator_char__std_char_traits_char__> {
        let this = this.as_pointer();
        field!(this, buffer_)
            .cloned()
            .with_mut(|__v: &mut Stream| __v.buffer_next());
        return LvalueRef::bind((this).clone());
    }
    pub fn equal(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_istreambuf_iterator_char__std_char_traits_char__>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return {
            ({
                std_istreambuf_iterator_char__std_char_traits_char__::__at_end(LvalueRef::bind(
                    this.clone(),
                ))
            }) as i32
        } == {
            ({
                std_istreambuf_iterator_char__std_char_traits_char__::__at_end(LvalueRef::bind(
                    (other).clone(),
                ))
            }) as i32
        };
    }
    pub fn __at_end(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return ((field!(this, buffer_).cloned()).is_null())
            || (field!(this, buffer_)
                .cloned()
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
pub fn operator_ne_0(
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
pub struct std_ostream_iterator_int__char__std_char_traits_char__ {
    #[offset(0)]
    #[byte_size(8)]
    stream_: Ptr<Stream>,
    #[offset(8)]
    #[byte_size(8)]
    delimiter_: Ptr<i8>,
}
impl std_ostream_iterator_int__char__std_char_traits_char__ {
    pub fn constructor_2(this: Ptr<Self>, stream: LvalueRef<Stream>, mut delimiter: Ptr<i8>) {
        let stream = stream.as_pointer();
        field!(this, stream_).write((stream).clone());
        field!(this, delimiter_).write((delimiter).clone());
    }
    pub fn operator_assign_3(
        this: LvalueRef<Self>,
        value: LvalueRef<Const<i32>>,
    ) -> LvalueRef<std_ostream_iterator_int__char__std_char_traits_char__> {
        let this = this.as_pointer();
        let value = value.const_cast();
        {
            let mut __tmp_0 = { value.read() };
            field!(this, stream_)
                .cloned()
                .with_mut(|__v: &mut Stream| __v.put(__tmp_0));
        };
        if !((field!(this, delimiter_).cloned()).is_null()) {
            {
                let mut __tmp_1 = { field!(this, delimiter_).cloned() };
                field!(this, stream_)
                    .cloned()
                    .with_mut(|__v: &mut Stream| __v.put_c_string(&(__tmp_1)));
            };
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_deref(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_ostream_iterator_int__char__std_char_traits_char__> {
        let this = this.as_pointer();
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_inc_5(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_ostream_iterator_int__char__std_char_traits_char__> {
        let this = this.as_pointer();
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits for std_ostream_iterator_int__char__std_char_traits_char__ {
    type DifferenceType = ();
    type ValueType = ();
    type Pointer = ();
    type Reference = ();
    type IteratorCategory = OutputIteratorTag;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut fn_: Ptr<i8> = Ptr::<i8>::from_string_literal(b"test_fstream_modes.txt");
    {
        let f: Value<Stream> =
            Rc::new(RefCell::new((fn_).with_c_bytes(|__path| {
                Stream::from_file(__path, (Stream::OUT) | Stream::OUT)
            })));
        let _dtor_f = DestroyGuard::new(&f);
        {
            {
                {
                    (*f.borrow_mut()).put_c_string(&(Ptr::<i8>::from_string_literal(b"hello ")));
                };
                {
                    (*f.borrow_mut()).put(42);
                }
            };
            {
                (*f.borrow_mut()).put_c_string(&(Ptr::<i8>::from_string_literal(b"\nline two\n")));
            }
        };
        if (*f.borrow()).is_failed() {
            return 1;
        }
    }
    {
        let f: Value<Stream> =
            Rc::new(RefCell::new((fn_).with_c_bytes(|__path| {
                Stream::from_file(__path, (Stream::APP) | Stream::OUT)
            })));
        let _dtor_f = DestroyGuard::new(&f);
        {
            {
                (*f.borrow_mut()).put_c_string(&(Ptr::<i8>::from_string_literal(b"more")));
            };
            {
                (*f.borrow_mut()).endl();
            }
        };
        (*f.borrow_mut()).close();
        {
            {
                let mut __tmp_2 = { (*f.borrow()).is_open() };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_2));
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                    __v.put_c_string(&(Ptr::<i8>::from_string_literal(b"\n")))
                });
            }
        };
    }
    {
        let f: Value<Stream> =
            Rc::new(RefCell::new((fn_).with_c_bytes(|__path| {
                Stream::from_file(__path, (Stream::IN) | Stream::IN)
            })));
        let _dtor_f = DestroyGuard::new(&f);
        let l: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_l = DestroyGuard::new(&l);
        let mut n: i32 = 0;
        'loop_: while !(*{
            (*f.borrow_mut()).get_line(&mut (*l.borrow_mut()), b'\n');
            f.as_pointer()
        }
        .upgrade()
        .deref())
        .is_failed()
        {
            {
                {
                    {
                        {
                            let mut __tmp_3 = { *n.prefix_inc() };
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_3));
                        };
                        {
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                        }
                    };
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| {
                            __v.put_str(&string_bytes(&(*l.borrow())))
                        });
                    }
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
                }
            };
        }
    }
    {
        let f: Value<Stream> = Rc::new(RefCell::new({
            temporary!(__tmp_4: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            Stream::from_file(
                &string_bytes(
                    &(*temporary!(
                        __tmp_4 = Rc::new(RefCell::new({
                            let mut __bytes = (fn_).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        }))
                    )
                    .upgrade()
                    .deref()),
                ),
                (Stream::IN) | Stream::IN,
            )
        }));
        let _dtor_f = DestroyGuard::new(&f);
        let w: Value<Vec<i8>> = Rc::new(RefCell::new(vec![0]));
        let _dtor_w = DestroyGuard::new(&w);
        let mut i: i32 = 0_i32;
        {
            {
                (*f.borrow_mut()).extract_string(&mut (*w.borrow_mut()));
            };
            {
                (*f.borrow_mut()).extract(&mut i);
            }
        };
        {
            {
                {
                    libcc2rs::cout()
                        .with_mut(|__v: &mut Stream| __v.put_str(&string_bytes(&(*w.borrow()))));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(i));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        };
        {
            (*f.borrow_mut()).ignore(100_i64, ('\n' as i8) as i32);
        };
        {
            (*f.borrow_mut()).get_line(&mut (*w.borrow_mut()), b'\n');
        };
        {
            match (
                match (
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| {
                            __v.put_str(&string_bytes(&(*w.borrow())))
                        });
                        libcc2rs::cout()
                    },
                    { ((*f.borrow_mut()).peek()) as i8 },
                ) {
                    (__tmp_6, mut __tmp_7) => {
                        __tmp_6.with_mut(|__v: &mut Stream| __v.put(__tmp_7));
                        (__tmp_6).clone()
                    }
                },
                { (*f.borrow_mut()).read_position() },
            ) {
                (__tmp_5, mut __tmp_8) => {
                    __tmp_5.with_mut(|__v: &mut Stream| __v.put(__tmp_8));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        };
    }
    {
        let f: Value<Stream> =
            Rc::new(RefCell::new((fn_).with_c_bytes(|__path| {
                Stream::from_file(__path, (Stream::IN) | Stream::IN)
            })));
        let _dtor_f = DestroyGuard::new(&f);
        object!(all, Vec<i8>, |all| {
            temporary!(__tmp_9: Value<CxxAllocator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_9 = Rc::new(RefCell::new(CxxAllocator::zero_init())));
                basic_string_construct_1(
                    all.clone(),
                    {
                        let __v: Value<std_istreambuf_iterator_char__std_char_traits_char__> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std_istreambuf_iterator_char__std_char_traits_char__::constructor_2(
                            __v.as_pointer(),
                            LvalueRef::bind(f.as_pointer()),
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                    <std_istreambuf_iterator_char__std_char_traits_char__>::default(),
                    LvalueRef::bind(__tmp_9.as_pointer()),
                )
            }
        });
        {
            {
                let mut __tmp_10 = { ((*all.borrow()).len() - 1) as u64 };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_10));
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        };
    }
    {
        let f: Value<Stream> = Rc::new(RefCell::new({
            let mut __tmp_11 = { (Stream::BINARY) | (Stream::ATE) };
            (fn_).with_c_bytes(|__path| Stream::from_file(__path, (__tmp_11) | Stream::IN))
        }));
        let _dtor_f = DestroyGuard::new(&f);
        let sz: Value<i64> = Rc::new(RefCell::new((*f.borrow_mut()).read_position()));
        {
            (*f.borrow_mut()).seek_read(0_i64, 0);
        };
        object!(mut b, CxxVector<i8>, |b| CxxVector::construct(
            b,
            (({ *sz.borrow() }) as usize,)
        ));
        {
            let mut __tmp_12 = { (b).data() };
            let mut __tmp_13 = { { *sz.borrow() } };
            let __bytes = (*f.borrow_mut()).read_bytes((__tmp_13) as usize);
            for __i in 0..__bytes.len() {
                (__tmp_12).offset(__i).write(__bytes[__i] as i8);
            }
        };
        {
            match (
                match (
                    {
                        {
                            let mut __tmp_16 = { { *sz.borrow() } };
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_16));
                        };
                        {
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(' ' as i8));
                            libcc2rs::cout()
                        }
                    },
                    { (*f.borrow()).count() },
                ) {
                    (__tmp_15, mut __tmp_17) => {
                        __tmp_15.with_mut(|__v: &mut Stream| __v.put(__tmp_17));
                        (__tmp_15).clone()
                    }
                },
                { (b).element(1_usize).read() },
            ) {
                (__tmp_14, mut __tmp_18) => {
                    __tmp_14.with_mut(|__v: &mut Stream| __v.put(__tmp_18));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        };
    }
    {
        let f: Value<Stream> = Rc::new(RefCell::new(
            (Ptr::<i8>::from_string_literal(b"/nonexistent/x"))
                .with_c_bytes(|__path| Stream::from_file(__path, (Stream::IN) | Stream::IN)),
        ));
        let _dtor_f = DestroyGuard::new(&f);
        {
            match (
                match (
                    {
                        let mut __tmp_21 = { (*f.borrow()).is_open() };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_21));
                        libcc2rs::cout()
                    },
                    { (*f.borrow()).is_failed() },
                ) {
                    (__tmp_20, mut __tmp_22) => {
                        __tmp_20.with_mut(|__v: &mut Stream| __v.put(__tmp_22));
                        (__tmp_20).clone()
                    }
                },
                { (*f.borrow()).is_good() },
            ) {
                (__tmp_19, mut __tmp_23) => {
                    __tmp_19.with_mut(|__v: &mut Stream| __v.put(__tmp_23));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        };
    }
    {
        let f: Value<Stream> = Rc::new(RefCell::new({
            let mut __tmp_24 = { (Stream::IN) | (Stream::OUT) };
            (fn_).with_c_bytes(|__path| Stream::from_file(__path, __tmp_24))
        }));
        let _dtor_f = DestroyGuard::new(&f);
        {
            let mut __tmp_25 = { 0_i64 };
            (*f.borrow_mut()).seek_write(__tmp_25, 0);
        };
        {
            (*f.borrow_mut()).put_c_string(&(Ptr::<i8>::from_string_literal(b"J")));
        };
        {
            let mut __tmp_26 = { 0_i64 };
            (*f.borrow_mut()).seek_read(__tmp_26, 0);
        };
        let mut c: i8 = 0_i8;
        let mut k: i32 = 0;
        'loop_: while !(*{
            (*f.borrow_mut()).get_char(&mut c);
            f.as_pointer()
        }
        .upgrade()
        .deref())
        .is_failed()
        {
            k += ((c as i32) == (('J' as i8) as i32)) as i32;
        }
        {
            match (
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(k));
                    libcc2rs::cout()
                },
                { (*f.borrow()).is_eof() },
            ) {
                (__tmp_27, mut __tmp_28) => {
                    __tmp_27.with_mut(|__v: &mut Stream| __v.put(__tmp_28));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        };
    }
    object!(mut v, CxxVector<i32>, |v| CxxVector::construct(
        v,
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3,])))).decay(),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    {
        temporary!(__tmp_29: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_30: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_29 = Rc::new(RefCell::new((v).begin())));
            temporary!(__tmp_30 = Rc::new(RefCell::new((v).end())));
            copy_2(
                ParameterObject::bind(__tmp_29.as_pointer()),
                ParameterObject::bind(__tmp_30.as_pointer()),
                {
                    let __v: Value<std_ostream_iterator_int__char__std_char_traits_char__> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_ostream_iterator_int__char__std_char_traits_char__::constructor_2(
                        __v.as_pointer(),
                        LvalueRef::bind(libcc2rs::cout()),
                        Ptr::<i8>::from_string_literal(b", "),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
            )
        }
    };
    {
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
    };
    match (fn_).with_c_os_str(|__path| {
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
pub fn copy_2(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    out: std_ostream_iterator_int__char__std_char_traits_char__,
) -> std_ostream_iterator_int__char__std_char_traits_char__ {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let out: Value<std_ostream_iterator_int__char__std_char_traits_char__> =
        Rc::new(RefCell::new(out));
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            std_ostream_iterator_int__char__std_char_traits_char__::operator_assign_3(
                LvalueRef::bind(
                    ({
                        std_ostream_iterator_int__char__std_char_traits_char__::operator_deref(
                            LvalueRef::bind(out.as_pointer()),
                        )
                    })
                    .as_pointer(),
                ),
                LvalueRef::bind(
                    (Indirection::indirection(((first).clone()).bind_lvalue_const())).as_pointer(),
                ),
            );
            std_ostream_iterator_int__char__std_char_traits_char__::operator_inc_5(
                LvalueRef::bind(out.as_pointer()),
            );
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    return (*out.borrow()).clone();
}
pub fn allocator_allocate_3(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<i32> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_allocate_4(
    self_: LvalueRef<CxxAllocator<i8>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<i8> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<i8> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_max_size_5(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub fn allocator_max_size_6(_a0: LvalueRef<Const<CxxAllocator<i8>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i8>() as u64) as usize;
}
pub fn allocator_construct_7(_a0: LvalueRef<CxxAllocator<i8>>, mut object: Ptr<i8>) {
    let _a0 = _a0.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<i8>();
        (__p.clone()).write(0_i8);
        __p
    };
}
pub fn allocator_construct_8(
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
pub fn allocator_construct_9(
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
pub fn allocator_destroy_10(_a0: LvalueRef<CxxAllocator<i32>>, mut object: Ptr<i32>) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_11(_a0: LvalueRef<CxxAllocator<i8>>, mut object: Ptr<i8>) {
    let _a0 = _a0.as_pointer();
}
pub fn basic_string_construct_1(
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
    'loop_: while {
        operator_ne_0(
            LvalueRef::bind(first.as_pointer()),
            LvalueRef::bind(last.as_pointer()),
        )
    } {
        'for_body: {
            {
                let mut __tmp_31 = {
                    {
                        std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                            LvalueRef::bind(first.as_pointer()),
                        )
                    }
                };
                string.with_mut(|__b0| {
                    (*__b0).pop();
                    (*__b0).push(__tmp_31);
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
pub fn __cpp2rust_init_globals() {}
