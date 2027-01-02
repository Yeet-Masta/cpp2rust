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
pub struct std_back_insert_iterator_std_vector_int__std_allocator_int___ {
    #[offset(0)]
    #[byte_size(8)]
    container_: Ptr<CxxVector<i32>>,
}
impl std_back_insert_iterator_std_vector_int__std_allocator_int___ {
    pub fn constructor_1(this: Ptr<Self>, container: LvalueRef<CxxVector<i32>>) {
        let container = container.as_pointer();
        field!(this, container_).write((container).clone());
    }
    pub fn operator_assign_2(
        this: LvalueRef<Self>,
        value: LvalueRef<Const<i32>>,
    ) -> LvalueRef<std_back_insert_iterator_std_vector_int__std_allocator_int___> {
        let this = this.as_pointer();
        let value = value.const_cast();
        CxxVector::push_back(
            (field!(this, container_).cloned()).bind_lvalue(),
            value.read(),
        );
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_deref(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_back_insert_iterator_std_vector_int__std_allocator_int___> {
        let this = this.as_pointer();
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_inc_5(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_back_insert_iterator_std_vector_int__std_allocator_int___> {
        let this = this.as_pointer();
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits for std_back_insert_iterator_std_vector_int__std_allocator_int___ {
    type DifferenceType = ();
    type ValueType = ();
    type Pointer = ();
    type Reference = ();
    type IteratorCategory = OutputIteratorTag;
}
pub fn back_inserter_0(
    container: LvalueRef<CxxVector<i32>>,
) -> std_back_insert_iterator_std_vector_int__std_allocator_int___ {
    let container = container.as_pointer();
    return {
        let __v: Value<std_back_insert_iterator_std_vector_int__std_allocator_int___> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std_back_insert_iterator_std_vector_int__std_allocator_int___::constructor_1(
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
pub fn operator_ne_1(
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
        field!(this, failed_).write((field!(this, buffer_).cloned()).is_null());
    }
    pub fn operator_assign_3(
        this: LvalueRef<Self>,
        mut value: i8,
    ) -> LvalueRef<std_ostreambuf_iterator_char__std_char_traits_char__> {
        let this = this.as_pointer();
        if (!(field!(this, failed_).read()))
            && (if field!(this, buffer_)
                .cloned()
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
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_istream_iterator_int__char__std_char_traits_char___long_ {
    #[offset(0)]
    #[byte_size(8)]
    stream_: Ptr<Stream>,
    #[offset(8)]
    value_: i32,
}
impl std_istream_iterator_int__char__std_char_traits_char___long_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, stream: LvalueRef<Stream>) {
        let stream = stream.as_pointer();
        field!(this, stream_).write((stream).clone());
        field!(this, value_).write(0_i32);
        {
            std_istream_iterator_int__char__std_char_traits_char___long_::__read(LvalueRef::bind(
                this.clone(),
            ))
        };
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(this, value_));
    }
    pub fn operator_inc_5(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_istream_iterator_int__char__std_char_traits_char___long_> {
        let this = this.as_pointer();
        {
            std_istream_iterator_int__char__std_char_traits_char___long_::__read(LvalueRef::bind(
                this.clone(),
            ))
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn __equal(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_istream_iterator_int__char__std_char_traits_char___long_>>,
    ) -> bool {
        let this = this.const_cast();
        let other = other.const_cast();
        return { field!(this, stream_).cloned() } == { field!(other, stream_).cloned() };
    }
    fn __read(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if (!((field!(this, stream_).cloned()).is_null()))
            && ((*match (field!(this, stream_).cloned(),) {
                (__tmp_0,) => field!(this, value_).with_mut(|__b0| {
                    __tmp_0.with_mut(|__v: &mut Stream| __v.extract(__b0));
                    (__tmp_0).clone()
                }),
            }
            .upgrade()
            .deref())
            .is_failed())
        {
            field!(this, stream_).write(Ptr::null());
        }
    }
}
impl IteratorTraits for std_istream_iterator_int__char__std_char_traits_char___long_ {
    type DifferenceType = i64;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = InputIteratorTag;
}
impl Default for std_istream_iterator_int__char__std_char_traits_char___long_ {
    fn default() -> Self {
        {
            std_istream_iterator_int__char__std_char_traits_char___long_ {
                stream_: Ptr::null(),
                value_: 0_i32,
            }
        }
    }
}
pub fn operator_ne_2(
    a: LvalueRef<Const<std_istream_iterator_int__char__std_char_traits_char___long_>>,
    b: LvalueRef<Const<std_istream_iterator_int__char__std_char_traits_char___long_>>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return !({
        std_istream_iterator_int__char__std_char_traits_char___long_::__equal(
            LvalueRef::bind((a).clone()),
            LvalueRef::bind((b).clone()),
        )
    });
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let in_: Value<Stream> = Rc::new(RefCell::new({
        temporary!(__tmp_1: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Stream::from_bytes(
            string_bytes(
                &(*temporary!(
                    __tmp_1 = Rc::new(RefCell::new({
                        let mut __bytes =
                            (Ptr::<i8>::from_string_literal(b"hello world")).to_c_bytes();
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
    let _dtor_in_ = DestroyGuard::new(&in_);
    let it: Value<std_istreambuf_iterator_char__std_char_traits_char__> = Rc::new(RefCell::new({
        temporary!(__tmp_2: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_2 = Rc::new(RefCell::new('w' as i8)));
            find_3(
                {
                    let __v: Value<std_istreambuf_iterator_char__std_char_traits_char__> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_istreambuf_iterator_char__std_char_traits_char__::constructor_2(
                        __v.as_pointer(),
                        LvalueRef::bind(in_.as_pointer()),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                },
                <std_istreambuf_iterator_char__std_char_traits_char__>::default(),
                LvalueRef::bind(__tmp_2.as_pointer()),
            )
        }
    }));
    {
        temporary!(__tmp_5: Value<std_istreambuf_iterator_char__std_char_traits_char__ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                {
                    let mut __tmp_4 = {
                        {
                            temporary!(
                                __tmp_5 = Rc::new(RefCell::new(
                                    <std_istreambuf_iterator_char__std_char_traits_char__>::default(
                                    )
                                ))
                            );
                            operator_ne_1(
                                LvalueRef::bind(it.as_pointer()),
                                LvalueRef::bind(__tmp_5.as_pointer()),
                            )
                        }
                    };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_4));
                    libcc2rs::cout()
                },
                {
                    {
                        std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                            LvalueRef::bind(it.as_pointer()),
                        )
                    }
                },
            ) {
                (__tmp_3, mut __tmp_6) => {
                    __tmp_3.with_mut(|__v: &mut Stream| __v.put(__tmp_6));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
    let out: Value<Stream> = Rc::new(RefCell::new(Stream::from_bytes(Vec::new(), Stream::OUT)));
    let _dtor_out = DestroyGuard::new(&out);
    {
        copy_4(
            { (*it.borrow()).clone() },
            <std_istreambuf_iterator_char__std_char_traits_char__>::default(),
            {
                let __v: Value<std_ostreambuf_iterator_char__std_char_traits_char__> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_ostreambuf_iterator_char__std_char_traits_char__::constructor_1(
                    __v.as_pointer(),
                    LvalueRef::bind(out.as_pointer()),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
        )
    };
    {
        {
            let mut __tmp_7 = { bytes_to_string((*out.borrow()).contents().to_vec()) };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&string_bytes(&__tmp_7)));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
        }
    };
    let n: Value<Stream> = Rc::new(RefCell::new({
        temporary!(__tmp_8: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Stream::from_bytes(
            string_bytes(
                &(*temporary!(
                    __tmp_8 = Rc::new(RefCell::new({
                        let mut __bytes = (Ptr::<i8>::from_string_literal(b"1 2 3 4")).to_c_bytes();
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
    let _dtor_n = DestroyGuard::new(&n);
    object!(v, CxxVector<i32>, |v| CxxVector::construct(v.clone(), ()));
    {
        copy_5(
            {
                let __v: Value<std_istream_iterator_int__char__std_char_traits_char___long_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_istream_iterator_int__char__std_char_traits_char___long_::constructor_2(
                    __v.as_pointer(),
                    LvalueRef::bind(n.as_pointer()),
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            <std_istream_iterator_int__char__std_char_traits_char___long_>::default(),
            { back_inserter_0(LvalueRef::bind(v.as_pointer())) },
        )
    };
    object!(mut b, CxxVector<bool>, |b| CxxVector::construct(
        b,
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([true, false, true,])))).decay(),
            3
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    object!(mut c, CxxVector<bool>, |c| CxxVector::construct(
        c,
        (3_usize,)
    ));
    {
        temporary!(__tmp_9: Value<RandomAccessIterator<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_10: Value<RandomAccessIterator<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_11: Value<RandomAccessIterator<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<bool>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                let __first = (temporary!(__tmp_9 = Rc::new(RefCell::new((b).begin()))))
                    .bind_parameter_object();
                let __last = (temporary!(__tmp_10 = Rc::new(RefCell::new((b).end()))))
                    .bind_parameter_object();
                let __out = (temporary!(__tmp_11 = Rc::new(RefCell::new((c).begin()))))
                    .bind_parameter_object();
                while NotEqualComparable::is_not_equal(
                    __first.as_pointer().bind_lvalue_const(),
                    __last.as_pointer().bind_lvalue_const(),
                ) {
                    <bool as AssignableFrom<_>>::assign_from(
                        Indirection::indirection(__out.as_pointer().bind_lvalue_const()),
                        Indirection::indirection(__first.as_pointer().bind_lvalue_const()),
                    );
                    PrefixIncrement::prefix_increment(__first.as_pointer().bind_lvalue());
                    PrefixIncrement::prefix_increment(__out.as_pointer().bind_lvalue());
                }
                Constructor::construct(__v.as_pointer(), (__out.as_pointer().bind_rvalue(),));
            };
        }
    };
    {
        temporary!(__tmp_16: Value<RandomAccessIterator<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_17: Value<RandomAccessIterator<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_15: Value<RandomAccessIterator<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_18: Value<RandomAccessIterator<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                {
                    let mut __tmp_13 = { ((*v.borrow()).size()) as u64 };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(__tmp_13));
                    libcc2rs::cout()
                },
                {
                    ({
                        let __r: Value<isize> = Rc::new(RefCell::new(0));
                        Subtraction::subtraction(
                            __r.as_pointer(),
                            (temporary!(__tmp_15, {
                                let __it =
                                    (temporary!(__tmp_16 = Rc::new(RefCell::new((c).begin()))))
                                        .bind_parameter_object();
                                let __last =
                                    (temporary!(__tmp_17 = Rc::new(RefCell::new((c).end()))))
                                        .bind_parameter_object();
                                let __value = <bool>::reference_from(false);
                                while NotEqualComparable::is_not_equal(
                                    __it.as_pointer().bind_lvalue_const(),
                                    __last.as_pointer().bind_lvalue_const(),
                                ) && !Cpp17EqualityComparable::is_equal(
                                    Indirection::indirection(__it.as_pointer().bind_lvalue_const()),
                                    __value.clone(),
                                ) {
                                    PrefixIncrement::prefix_increment(
                                        __it.as_pointer().bind_lvalue(),
                                    );
                                }
                                Constructor::construct(
                                    __tmp_15.as_pointer(),
                                    (__it.as_pointer().bind_rvalue(),),
                                );
                            }))
                            .bind_lvalue_const(),
                            (temporary!(__tmp_18 = Rc::new(RefCell::new((c).begin()))))
                                .bind_lvalue_const(),
                        );
                        __r.as_pointer().read()
                    }) as i64
                },
            ) {
                (__tmp_12, mut __tmp_14) => {
                    __tmp_12.with_mut(|__v: &mut Stream| __v.put(__tmp_14));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put('\n' as i8));
            }
        }
    };
    0
}
pub fn find_3(
    first: std_istreambuf_iterator_char__std_char_traits_char__,
    last: std_istreambuf_iterator_char__std_char_traits_char__,
    value: LvalueRef<Const<i8>>,
) -> std_istreambuf_iterator_char__std_char_traits_char__ {
    let value = value.const_cast();
    let first: Value<std_istreambuf_iterator_char__std_char_traits_char__> =
        Rc::new(RefCell::new(first));
    let last: Value<std_istreambuf_iterator_char__std_char_traits_char__> =
        Rc::new(RefCell::new(last));
    'loop_: while ({
        operator_ne_1(
            LvalueRef::bind(first.as_pointer()),
            LvalueRef::bind(last.as_pointer()),
        )
    }) && (!({
        ({
            std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(LvalueRef::bind(
                first.as_pointer(),
            ))
        }) as i32
    } == { (value.read()) as i32 }))
    {
        std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(LvalueRef::bind(
            first.as_pointer(),
        ));
    }
    return (*first.borrow()).clone();
}
pub fn copy_4(
    first: std_istreambuf_iterator_char__std_char_traits_char__,
    last: std_istreambuf_iterator_char__std_char_traits_char__,
    out: std_ostreambuf_iterator_char__std_char_traits_char__,
) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
    let first: Value<std_istreambuf_iterator_char__std_char_traits_char__> =
        Rc::new(RefCell::new(first));
    let last: Value<std_istreambuf_iterator_char__std_char_traits_char__> =
        Rc::new(RefCell::new(last));
    let out: Value<std_ostreambuf_iterator_char__std_char_traits_char__> =
        Rc::new(RefCell::new(out));
    'loop_: while {
        operator_ne_1(
            LvalueRef::bind(first.as_pointer()),
            LvalueRef::bind(last.as_pointer()),
        )
    } {
        'for_body: {
            {
                let _value: i8 = {
                    std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                        LvalueRef::bind(first.as_pointer()),
                    )
                };
                std_ostreambuf_iterator_char__std_char_traits_char__::operator_assign_3(
                    LvalueRef::bind(
                        ({
                            std_ostreambuf_iterator_char__std_char_traits_char__::operator_deref(
                                LvalueRef::bind(out.as_pointer()),
                            )
                        })
                        .as_pointer(),
                    ),
                    _value,
                )
            };
            std_ostreambuf_iterator_char__std_char_traits_char__::operator_inc_5(LvalueRef::bind(
                out.as_pointer(),
            ));
        }
        std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(LvalueRef::bind(
            first.as_pointer(),
        ));
    }
    return (*out.borrow()).clone();
}
pub fn copy_5(
    first: std_istream_iterator_int__char__std_char_traits_char___long_,
    last: std_istream_iterator_int__char__std_char_traits_char___long_,
    out: std_back_insert_iterator_std_vector_int__std_allocator_int___,
) -> std_back_insert_iterator_std_vector_int__std_allocator_int___ {
    let first: Value<std_istream_iterator_int__char__std_char_traits_char___long_> =
        Rc::new(RefCell::new(first));
    let last: Value<std_istream_iterator_int__char__std_char_traits_char___long_> =
        Rc::new(RefCell::new(last));
    let out: Value<std_back_insert_iterator_std_vector_int__std_allocator_int___> =
        Rc::new(RefCell::new(out));
    'loop_: while {
        operator_ne_2(
            LvalueRef::bind(first.as_pointer()),
            LvalueRef::bind(last.as_pointer()),
        )
    } {
        'for_body: {
            {
                let _value: Ptr<i32> = ({
                    std_istream_iterator_int__char__std_char_traits_char___long_::operator_deref(
                        LvalueRef::bind(first.as_pointer()),
                    )
                })
                .const_cast();
                std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_assign_2 ( LvalueRef::bind((  { std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_deref ( LvalueRef::bind(out .as_pointer() ) , ) }   ).as_pointer() ) , LvalueRef ::bind ( _value ) , )
            };
            std_back_insert_iterator_std_vector_int__std_allocator_int___::operator_inc_5(
                LvalueRef::bind(out.as_pointer()),
            );
        }
        std_istream_iterator_int__char__std_char_traits_char___long_::operator_inc_5(
            LvalueRef::bind(first.as_pointer()),
        );
    }
    return (*out.borrow()).clone();
}
pub fn allocator_allocate_6(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<i32> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_allocate_7(
    self_: LvalueRef<CxxAllocator<bool>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<bool> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<bool> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_max_size_8(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub fn allocator_max_size_9(_a0: LvalueRef<Const<CxxAllocator<bool>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<bool>() as u64) as usize;
}
pub fn allocator_construct_10(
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
pub fn allocator_construct_11(
    _a0: LvalueRef<CxxAllocator<bool>>,
    mut object: Ptr<bool>,
    args: LvalueRef<Const<bool>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<bool>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_construct_12(_a0: LvalueRef<CxxAllocator<bool>>, mut object: Ptr<bool>) {
    let _a0 = _a0.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<bool>();
        (__p.clone()).write(false);
        __p
    };
}
pub fn allocator_construct_13(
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
pub fn allocator_construct_14(
    _a0: LvalueRef<CxxAllocator<bool>>,
    mut object: Ptr<bool>,
    args: RvalueRef<bool>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<bool>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_destroy_15(_a0: LvalueRef<CxxAllocator<i32>>, mut object: Ptr<i32>) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_16(_a0: LvalueRef<CxxAllocator<bool>>, mut object: Ptr<bool>) {
    let _a0 = _a0.as_pointer();
}
pub fn __cpp2rust_init_globals() {}
