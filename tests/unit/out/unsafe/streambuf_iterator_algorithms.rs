#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_back_insert_iterator_std_vector_int__std_allocator_int___ {
    container_: *mut CxxVector<i32>,
}
impl std_back_insert_iterator_std_vector_int__std_allocator_int___ {
    pub unsafe fn constructor_1(this: *mut Self, container: LvalueRef<CxxVector<i32>>) {
        let container = container.as_ptr() as *mut CxxVector<i32>;
        (&raw mut (*this).container_).write(container);
    }
    pub unsafe fn operator_assign_2(
        this: LvalueRef<Self>,
        value: LvalueRef<Const<i32>>,
    ) -> LvalueRef<std_back_insert_iterator_std_vector_int__std_allocator_int___> {
        let this =
            this.as_ptr() as *mut std_back_insert_iterator_std_vector_int__std_allocator_int___;
        let value = value.as_ptr() as *const i32;
        CxxVector::push_back(((*this).container_).bind_lvalue(), *value);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_back_insert_iterator_std_vector_int__std_allocator_int___> {
        let this =
            this.as_ptr() as *mut std_back_insert_iterator_std_vector_int__std_allocator_int___;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_inc_5(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_back_insert_iterator_std_vector_int__std_allocator_int___> {
        let this =
            this.as_ptr() as *mut std_back_insert_iterator_std_vector_int__std_allocator_int___;
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std_back_insert_iterator_std_vector_int__std_allocator_int___ {
    type DifferenceType = ();
    type ValueType = ();
    type Pointer = ();
    type Reference = ();
    type IteratorCategory = OutputIteratorTag;
}
pub unsafe fn back_inserter_0(
    container: LvalueRef<CxxVector<i32>>,
) -> std_back_insert_iterator_std_vector_int__std_allocator_int___ {
    let container = container.as_ptr() as *mut CxxVector<i32>;
    return {
        let mut __v: std_back_insert_iterator_std_vector_int__std_allocator_int___ =
            ZeroInitialization::zero_init();
        std_back_insert_iterator_std_vector_int__std_allocator_int___::constructor_1(
            &raw mut __v,
            LvalueRef::bind(container),
        );
        __v
    };
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_istreambuf_iterator_char____proxy {
    value_: libc::c_char,
    buffer_: *mut Stream,
}
impl std_istreambuf_iterator_char____proxy {}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_istreambuf_iterator_char__std_char_traits_char__ {
    buffer_: *mut Stream,
}
impl std_istreambuf_iterator_char__std_char_traits_char__ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, stream: LvalueRef<Stream>) {
        let stream = stream.as_ptr() as *mut Stream;
        (&raw mut (*this).buffer_)
            .write(BufferPointer::buffer(&(stream as *const Stream).cast_mut()));
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> libc::c_char {
        let this = this.as_ptr() as *const std_istreambuf_iterator_char__std_char_traits_char__;
        return ((*(*this).buffer_).buffer_peek()) as libc::c_char;
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_istreambuf_iterator_char__std_char_traits_char__> {
        let this = this.as_ptr() as *mut std_istreambuf_iterator_char__std_char_traits_char__;
        (*(*this).buffer_).buffer_next();
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn equal(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_istreambuf_iterator_char__std_char_traits_char__>>,
    ) -> bool {
        let this = this.as_ptr() as *const std_istreambuf_iterator_char__std_char_traits_char__;
        let other = other.as_ptr() as *const std_istreambuf_iterator_char__std_char_traits_char__;
        return (std_istreambuf_iterator_char__std_char_traits_char__::__at_end(LvalueRef::bind(
            this,
        )) as i32)
            == (std_istreambuf_iterator_char__std_char_traits_char__::__at_end(LvalueRef::bind(
                &raw const (*other),
            )) as i32);
    }
    pub unsafe fn __at_end(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.as_ptr() as *const std_istreambuf_iterator_char__std_char_traits_char__;
        return (((*this).buffer_).is_null())
            || (((*(*this).buffer_).buffer_peek()) == (-1_i32 as i32));
    }
}
impl IteratorTraits for std_istreambuf_iterator_char__std_char_traits_char__ {
    type DifferenceType = i64;
    type ValueType = libc::c_char;
    type Pointer = *mut libc::c_char;
    type Reference = libc::c_char;
    type IteratorCategory = InputIteratorTag;
}
impl Default for std_istreambuf_iterator_char__std_char_traits_char__ {
    fn default() -> Self {
        unsafe {
            std_istreambuf_iterator_char__std_char_traits_char__ {
                buffer_: std::ptr::null_mut(),
            }
        }
    }
}
pub unsafe fn operator_ne_1(
    a: LvalueRef<Const<std_istreambuf_iterator_char__std_char_traits_char__>>,
    b: LvalueRef<Const<std_istreambuf_iterator_char__std_char_traits_char__>>,
) -> bool {
    let a = a.as_ptr() as *const std_istreambuf_iterator_char__std_char_traits_char__;
    let b = b.as_ptr() as *const std_istreambuf_iterator_char__std_char_traits_char__;
    return !(std_istreambuf_iterator_char__std_char_traits_char__::equal(
        LvalueRef::bind(&raw const (*a)),
        LvalueRef::bind(b),
    ));
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_ostreambuf_iterator_char__std_char_traits_char__ {
    buffer_: *mut Stream,
    failed_: bool,
}
impl std_ostreambuf_iterator_char__std_char_traits_char__ {
    pub unsafe fn constructor_1(this: *mut Self, stream: LvalueRef<Stream>) {
        let stream = stream.as_ptr() as *mut Stream;
        (&raw mut (*this).buffer_)
            .write(BufferPointer::buffer(&(stream as *const Stream).cast_mut()));
        (&raw mut (*this).failed_).write(((*this).buffer_).is_null());
    }
    pub unsafe fn operator_assign_3(
        this: LvalueRef<Self>,
        mut value: libc::c_char,
    ) -> LvalueRef<std_ostreambuf_iterator_char__std_char_traits_char__> {
        let this = this.as_ptr() as *mut std_ostreambuf_iterator_char__std_char_traits_char__;
        if (!((*this).failed_))
            && ((if (*(*this).buffer_).buffer_write(&[(value) as u8]) == 1 {
                (value) as u8 as i32
            } else {
                -1
            }) == (-1_i32 as i32))
        {
            (*this).failed_ = true;
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_ostreambuf_iterator_char__std_char_traits_char__> {
        let this = this.as_ptr() as *mut std_ostreambuf_iterator_char__std_char_traits_char__;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_inc_5(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_ostreambuf_iterator_char__std_char_traits_char__> {
        let this = this.as_ptr() as *mut std_ostreambuf_iterator_char__std_char_traits_char__;
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std_ostreambuf_iterator_char__std_char_traits_char__ {
    type DifferenceType = ();
    type ValueType = ();
    type Pointer = ();
    type Reference = ();
    type IteratorCategory = OutputIteratorTag;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct std_istream_iterator_int__char__std_char_traits_char___long_ {
    stream_: *mut Stream,
    value_: i32,
}
impl std_istream_iterator_int__char__std_char_traits_char___long_ {
    pub unsafe fn constructor_1(this: *mut Self) {
        this.write(<Self as Default>::default());
    }
    pub unsafe fn constructor_2(this: *mut Self, stream: LvalueRef<Stream>) {
        let stream = stream.as_ptr() as *mut Stream;
        (&raw mut (*this).stream_).write(stream);
        (&raw mut (*this).value_).write(0_i32);
        std_istream_iterator_int__char__std_char_traits_char___long_::__read(LvalueRef::bind(this));
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<i32>> {
        let this =
            this.as_ptr() as *const std_istream_iterator_int__char__std_char_traits_char___long_;
        return LvalueRef::bind(&(*this).value_);
    }
    pub unsafe fn operator_inc_5(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_istream_iterator_int__char__std_char_traits_char___long_> {
        let this =
            this.as_ptr() as *mut std_istream_iterator_int__char__std_char_traits_char___long_;
        std_istream_iterator_int__char__std_char_traits_char___long_::__read(LvalueRef::bind(this));
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn __equal(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_istream_iterator_int__char__std_char_traits_char___long_>>,
    ) -> bool {
        let this =
            this.as_ptr() as *const std_istream_iterator_int__char__std_char_traits_char___long_;
        let other =
            other.as_ptr() as *const std_istream_iterator_int__char__std_char_traits_char___long_;
        return ((*this).stream_) == ((*other).stream_);
    }
    unsafe fn __read(this: LvalueRef<Self>) {
        let this =
            this.as_ptr() as *mut std_istream_iterator_int__char__std_char_traits_char___long_;
        if (!(((*this).stream_).is_null()))
            && ((*{
                (*(*this).stream_).extract(&mut (*this).value_);
                &mut (*(*this).stream_)
            })
            .is_failed())
        {
            (*this).stream_ = ::std::ptr::null_mut();
        }
    }
}
impl IteratorTraits for std_istream_iterator_int__char__std_char_traits_char___long_ {
    type DifferenceType = i64;
    type ValueType = i32;
    type Pointer = *const i32;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = InputIteratorTag;
}
impl Default for std_istream_iterator_int__char__std_char_traits_char___long_ {
    fn default() -> Self {
        unsafe {
            std_istream_iterator_int__char__std_char_traits_char___long_ {
                stream_: ::std::ptr::null_mut(),
                value_: 0_i32,
            }
        }
    }
}
pub unsafe fn operator_ne_2(
    a: LvalueRef<Const<std_istream_iterator_int__char__std_char_traits_char___long_>>,
    b: LvalueRef<Const<std_istream_iterator_int__char__std_char_traits_char___long_>>,
) -> bool {
    let a = a.as_ptr() as *const std_istream_iterator_int__char__std_char_traits_char___long_;
    let b = b.as_ptr() as *const std_istream_iterator_int__char__std_char_traits_char___long_;
    return !(std_istream_iterator_int__char__std_char_traits_char___long_::__equal(
        LvalueRef::bind(&raw const (*a)),
        LvalueRef::bind(b),
    ));
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut in_: Stream = {
        temporary!(__tmp_0: Vec<libc::c_char> = ZeroInitialization::zero_init());
        Stream::from_bytes(
            string_bytes(
                &(*temporary!(
                    __tmp_0 = std::slice::from_raw_parts(
                        c"hello world".as_ptr(),
                        (0..)
                            .take_while(|&i| *(c"hello world".as_ptr()).add(i) != 0)
                            .count()
                            + 1
                    )
                    .to_vec()
                )),
            ),
            (Stream::IN) | Stream::IN,
        )
    };
    let _dtor_in_ = DestroyGuard::new(&raw mut in_);
    let mut it: std_istreambuf_iterator_char__std_char_traits_char__ = {
        temporary!(__tmp_1: libc::c_char = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_1 = 'w' as libc::c_char);
            find_3(
                {
                    let mut __v: std_istreambuf_iterator_char__std_char_traits_char__ =
                        ZeroInitialization::zero_init();
                    std_istreambuf_iterator_char__std_char_traits_char__::constructor_2(
                        &raw mut __v,
                        LvalueRef::bind(&mut in_),
                    );
                    __v
                },
                <std_istreambuf_iterator_char__std_char_traits_char__>::default(),
                LvalueRef::bind(&mut __tmp_1),
            )
        }
    };
    {
        temporary!(__tmp_4: std_istreambuf_iterator_char__std_char_traits_char__ = ZeroInitialization::zero_init());
        {
            match ({
                let mut __tmp_3 = {
                    {
                        let _a: *const std_istreambuf_iterator_char__std_char_traits_char__ = &it;
                        temporary!(
                            __tmp_4 =
                                <std_istreambuf_iterator_char__std_char_traits_char__>::default()
                        );
                        operator_ne_1(LvalueRef::bind(_a), LvalueRef::bind(&mut __tmp_4))
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put(__tmp_3);
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream,)
            {
                (__tmp_2,) => {
                    (*__tmp_2).put(
                        std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                            LvalueRef::bind(&raw const it),
                        ),
                    );
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        }
    };
    let mut out: Stream = Stream::from_bytes(Vec::new(), Stream::OUT);
    let _dtor_out = DestroyGuard::new(&raw mut out);
    copy_4(
        it,
        <std_istreambuf_iterator_char__std_char_traits_char__>::default(),
        {
            let mut __v: std_ostreambuf_iterator_char__std_char_traits_char__ =
                ZeroInitialization::zero_init();
            std_ostreambuf_iterator_char__std_char_traits_char__::constructor_1(
                &raw mut __v,
                LvalueRef::bind(&mut out),
            );
            __v
        },
    );
    {
        temporary!(__tmp_5: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            {
                (*libcc2rs::cout_unsafe()).put_str(&string_bytes(
                    &(*temporary!(__tmp_5 = bytes_to_string((out).contents().to_vec()))),
                ));
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        }
    };
    let mut n: Stream = {
        temporary!(__tmp_6: Vec<libc::c_char> = ZeroInitialization::zero_init());
        Stream::from_bytes(
            string_bytes(
                &(*temporary!(
                    __tmp_6 = std::slice::from_raw_parts(
                        c"1 2 3 4".as_ptr(),
                        (0..)
                            .take_while(|&i| *(c"1 2 3 4".as_ptr()).add(i) != 0)
                            .count()
                            + 1
                    )
                    .to_vec()
                )),
            ),
            (Stream::IN) | Stream::IN,
        )
    };
    let _dtor_n = DestroyGuard::new(&raw mut n);
    object!(v, CxxVector<i32>, |v| Constructor::construct(v, ()));
    copy_5(
        {
            let mut __v: std_istream_iterator_int__char__std_char_traits_char___long_ =
                ZeroInitialization::zero_init();
            std_istream_iterator_int__char__std_char_traits_char___long_::constructor_2(
                &raw mut __v,
                LvalueRef::bind(&mut n),
            );
            __v
        },
        <std_istream_iterator_int__char__std_char_traits_char___long_>::default(),
        back_inserter_0(LvalueRef::bind(&mut v)),
    );
    object!(b, CxxVector<bool>, |b| Constructor::construct(
        b,
        (
            (&mut (CxxInitializerList::new(&mut ([true, false, true,]) as *const bool, 3)))
                .bind_parameter_object(),
        )
    ));
    object!(c, CxxVector<bool>, |c| Constructor::construct(
        c,
        (3_usize,)
    ));
    {
        temporary!(__tmp_7: RandomAccessIterator<bool> = ZeroInitialization::zero_init());
        temporary!(__tmp_8: RandomAccessIterator<bool> = ZeroInitialization::zero_init());
        temporary!(__tmp_9: RandomAccessIterator<bool> = ZeroInitialization::zero_init());
        {
            let mut __v: RandomAccessIterator<bool> = ZeroInitialization::zero_init();
            {
                let __first = (temporary!(__tmp_7 = (b).begin()))
                    .bind_parameter_object()
                    .as_ptr();
                let __last = (temporary!(__tmp_8 = (b).end()))
                    .bind_parameter_object()
                    .as_ptr();
                let __out = (temporary!(__tmp_9 = (c).begin()))
                    .bind_parameter_object()
                    .as_ptr();
                while NotEqualComparable::is_not_equal(
                    __first.bind_lvalue_const(),
                    __last.bind_lvalue_const(),
                ) {
                    <bool as AssignableFrom<_>>::assign_from(
                        Indirection::indirection(__out.bind_lvalue_const()),
                        Indirection::indirection(__first.bind_lvalue_const()),
                    );
                    PrefixIncrement::prefix_increment(__first.bind_lvalue());
                    PrefixIncrement::prefix_increment(__out.bind_lvalue());
                }
                Constructor::construct(&raw mut __v, (__out.bind_rvalue(),));
            };
        }
    };
    {
        temporary!(__tmp_13: bool = ZeroInitialization::zero_init());
        temporary!(__tmp_14: RandomAccessIterator<bool> = ZeroInitialization::zero_init());
        temporary!(__tmp_15: RandomAccessIterator<bool> = ZeroInitialization::zero_init());
        temporary!(__tmp_11: RandomAccessIterator<bool> = ZeroInitialization::zero_init());
        temporary!(__tmp_16: RandomAccessIterator<bool> = ZeroInitialization::zero_init());
        {
            match ({
                (*libcc2rs::cout_unsafe()).put(((v).size()) as u64);
                &raw mut (*libcc2rs::cout_unsafe())
            } as *mut Stream,)
            {
                (__tmp_10,) => {
                    (*__tmp_10).put(
                        ({
                            let mut __r: isize = 0;
                            Subtraction::subtraction(
                                &raw mut __r,
                                (temporary!(
                                    __tmp_11,
                                    match (temporary!(__tmp_13 = false) as *const bool,) {
                                        (__tmp_12,) => {
                                            {
                                                let __it = (temporary!(__tmp_14 = (c).begin()))
                                                    .bind_parameter_object()
                                                    .as_ptr();
                                                let __last = (temporary!(__tmp_15 = (c).end()))
                                                    .bind_parameter_object()
                                                    .as_ptr();
                                                while NotEqualComparable::is_not_equal(
                                                    __it.bind_lvalue_const(),
                                                    __last.bind_lvalue_const(),
                                                ) && !Cpp17EqualityComparable::is_equal(
                                                    Indirection::indirection(
                                                        __it.bind_lvalue_const(),
                                                    ),
                                                    (&(*__tmp_12)).bind_lvalue_const(),
                                                ) {
                                                    PrefixIncrement::prefix_increment(
                                                        __it.bind_lvalue(),
                                                    );
                                                }
                                                Constructor::construct(
                                                    &raw mut __tmp_11,
                                                    (__it.bind_rvalue(),),
                                                );
                                            }
                                        }
                                    }
                                ))
                                .bind_lvalue_const(),
                                (temporary!(__tmp_16 = (c).begin())).bind_lvalue_const(),
                            );
                            __r
                        }) as i64,
                    );
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        }
    };
    0
}
pub unsafe fn find_3(
    mut first: std_istreambuf_iterator_char__std_char_traits_char__,
    mut last: std_istreambuf_iterator_char__std_char_traits_char__,
    value: LvalueRef<Const<libc::c_char>>,
) -> std_istreambuf_iterator_char__std_char_traits_char__ {
    let value = value.as_ptr() as *const libc::c_char;
    'loop_: while ({
        let _a: *const std_istreambuf_iterator_char__std_char_traits_char__ = &first;
        operator_ne_1(LvalueRef::bind(_a), LvalueRef::bind(&last))
    }) && (!((std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
        LvalueRef::bind(&raw const first),
    ) as i32)
        == ((*value) as i32)))
    {
        std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(LvalueRef::bind(
            &raw mut first,
        ));
    }
    return first;
}
pub unsafe fn copy_4(
    mut first: std_istreambuf_iterator_char__std_char_traits_char__,
    mut last: std_istreambuf_iterator_char__std_char_traits_char__,
    mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
    'loop_: while {
        let _a: *const std_istreambuf_iterator_char__std_char_traits_char__ = &first;
        operator_ne_1(LvalueRef::bind(_a), LvalueRef::bind(&last))
    } {
        'for_body: {
            {
                let _value: libc::c_char =
                    std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                        LvalueRef::bind(&raw const first),
                    );
                std_ostreambuf_iterator_char__std_char_traits_char__ :: operator_assign_3 ( LvalueRef::bind(&raw mut ( * ((std_ostreambuf_iterator_char__std_char_traits_char__ :: operator_deref ( LvalueRef::bind(&raw mut out ) , ) ).as_ptr() as *mut std_ostreambuf_iterator_char__std_char_traits_char__ ) ) ) , _value , )
            };
            std_ostreambuf_iterator_char__std_char_traits_char__::operator_inc_5(LvalueRef::bind(
                &raw mut out,
            ));
        }
        std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(LvalueRef::bind(
            &raw mut first,
        ));
    }
    return out;
}
pub unsafe fn copy_5(
    mut first: std_istream_iterator_int__char__std_char_traits_char___long_,
    mut last: std_istream_iterator_int__char__std_char_traits_char___long_,
    mut out: std_back_insert_iterator_std_vector_int__std_allocator_int___,
) -> std_back_insert_iterator_std_vector_int__std_allocator_int___ {
    'loop_: while {
        let _a: *const std_istream_iterator_int__char__std_char_traits_char___long_ = &first;
        operator_ne_2(LvalueRef::bind(_a), LvalueRef::bind(&last))
    } {
        'for_body: {
            {
                let _value: *const i32  = & ( * ((std_istream_iterator_int__char__std_char_traits_char___long_ :: operator_deref ( LvalueRef::bind(&raw const first ) , ) ).as_ptr() as *const i32 ) ) ;
                std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_assign_2 ( LvalueRef::bind(&raw mut ( * ((std_back_insert_iterator_std_vector_int__std_allocator_int___ :: operator_deref ( LvalueRef::bind(&raw mut out ) , ) ).as_ptr() as *mut std_back_insert_iterator_std_vector_int__std_allocator_int___ ) ) ) , LvalueRef ::bind ( _value ) , )
            };
            std_back_insert_iterator_std_vector_int__std_allocator_int___::operator_inc_5(
                LvalueRef::bind(&raw mut out),
            );
        }
        std_istream_iterator_int__char__std_char_traits_char___long_::operator_inc_5(
            LvalueRef::bind(&raw mut first),
        );
    }
    return out;
}
pub unsafe fn allocator_allocate_6(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut i32 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<i32>;
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_7(
    self_: LvalueRef<CxxAllocator<bool>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut bool {
    let self_ = self_.as_ptr() as *mut CxxAllocator<bool>;
    return <CxxAllocator<bool> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_8(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub unsafe fn allocator_max_size_9(_a0: LvalueRef<Const<CxxAllocator<bool>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<bool>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<bool>() as u64) as usize;
}
pub unsafe fn allocator_construct_10(
    _a0: LvalueRef<CxxAllocator<i32>>,
    mut object: *mut i32,
    args: LvalueRef<Const<i32>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
    let args = args.as_ptr() as *const i32;
    {
        let __p: *mut i32 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_11(
    _a0: LvalueRef<CxxAllocator<bool>>,
    mut object: *mut bool,
    args: LvalueRef<Const<bool>>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<bool>;
    let args = args.as_ptr() as *const bool;
    {
        let __p: *mut bool = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_12(_a0: LvalueRef<CxxAllocator<bool>>, mut object: *mut bool) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<bool>;
    {
        let __p: *mut bool = (object as *mut ::libc::c_void).cast();
        (__p).write(false);
        __p
    };
}
pub unsafe fn allocator_construct_13(
    _a0: LvalueRef<CxxAllocator<i32>>,
    mut object: *mut i32,
    args: RvalueRef<i32>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
    let args = args.as_ptr() as *mut i32;
    {
        let __p: *mut i32 = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_construct_14(
    _a0: LvalueRef<CxxAllocator<bool>>,
    mut object: *mut bool,
    args: RvalueRef<bool>,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<bool>;
    let args = args.as_ptr() as *mut bool;
    {
        let __p: *mut bool = (object as *mut ::libc::c_void).cast();
        (__p).write(*args);
        __p
    };
}
pub unsafe fn allocator_destroy_15(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
}
pub unsafe fn allocator_destroy_16(_a0: LvalueRef<CxxAllocator<bool>>, mut object: *mut bool) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<bool>;
}
pub unsafe fn __cpp2rust_init_globals() {}
