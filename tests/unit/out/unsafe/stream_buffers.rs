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
pub struct std_back_insert_iterator_std_vector_char__std_allocator_char___ {
    container_: *mut CxxVector<libc::c_char>,
}
impl std_back_insert_iterator_std_vector_char__std_allocator_char___ {
    pub unsafe fn constructor_1(this: *mut Self, container: LvalueRef<CxxVector<libc::c_char>>) {
        let container = (container.as_ptr() as *mut CxxVector<libc::c_char>);
        (&raw mut (*this).container_).write((container));
    }
    pub unsafe fn operator_assign_3(
        this: LvalueRef<Self>,
        value: RvalueRef<libc::c_char>,
    ) -> LvalueRef<std_back_insert_iterator_std_vector_char__std_allocator_char___> {
        let this =
            (this.as_ptr() as *mut std_back_insert_iterator_std_vector_char__std_allocator_char___);
        let value = (value.as_ptr() as *mut libc::c_char);
        CxxVector::push_back(((*this).container_).bind_lvalue(), (*value));
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_back_insert_iterator_std_vector_char__std_allocator_char___> {
        let this =
            (this.as_ptr() as *mut std_back_insert_iterator_std_vector_char__std_allocator_char___);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_inc_5(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_back_insert_iterator_std_vector_char__std_allocator_char___> {
        let this =
            (this.as_ptr() as *mut std_back_insert_iterator_std_vector_char__std_allocator_char___);
        return LvalueRef::bind(&mut (*this));
    }
}
impl IteratorTraits for std_back_insert_iterator_std_vector_char__std_allocator_char___ {
    type DifferenceType = ();
    type ValueType = ();
    type Pointer = ();
    type Reference = ();
    type IteratorCategory = OutputIteratorTag;
}
pub unsafe fn back_inserter_0(
    container: LvalueRef<CxxVector<libc::c_char>>,
) -> std_back_insert_iterator_std_vector_char__std_allocator_char___ {
    let container = (container.as_ptr() as *mut CxxVector<libc::c_char>);
    return {
        let mut __v: std_back_insert_iterator_std_vector_char__std_allocator_char___ =
            ZeroInitialization::zero_init();
        std_back_insert_iterator_std_vector_char__std_allocator_char___::constructor_1(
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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct __mbstate_t {
    pub __count: i32,
    pub __value: u32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct itimerspec {
    pub it_interval: ::libc::timespec,
    pub it_value: ::libc::timespec,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub union sigval {
    pub sival_int: i32,
    pub sival_ptr: *mut ::libc::c_void,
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
impl std_istreambuf_iterator_char____proxy {
    pub unsafe fn constructor_1(this: *mut Self, mut value: libc::c_char, mut buffer: *mut Stream) {
        (&raw mut (*this).value_).write(value);
        (&raw mut (*this).buffer_).write(buffer);
    }
}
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
        let stream = (stream.as_ptr() as *mut Stream);
        (&raw mut (*this).buffer_)
            .write(BufferPointer::buffer(&(stream as *const Stream).cast_mut()));
    }
    pub unsafe fn operator_deref(this: LvalueRef<Const<Self>>) -> libc::c_char {
        let this = (this.as_ptr() as *const std_istreambuf_iterator_char__std_char_traits_char__);
        return (((*(*this).buffer_).buffer_peek()) as libc::c_char);
    }
    pub unsafe fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_istreambuf_iterator_char__std_char_traits_char__> {
        let this = (this.as_ptr() as *mut std_istreambuf_iterator_char__std_char_traits_char__);
        (*(*this).buffer_).buffer_next();
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_post_inc_7(
        this: LvalueRef<Self>,
        mut _a0: i32,
    ) -> std_istreambuf_iterator_char____proxy {
        let this = (this.as_ptr() as *mut std_istreambuf_iterator_char__std_char_traits_char__);
        return {
            let mut __v: std_istreambuf_iterator_char____proxy = ZeroInitialization::zero_init();
            std_istreambuf_iterator_char____proxy::constructor_1(
                &raw mut __v,
                (((*(*this).buffer_).buffer_next()) as libc::c_char),
                (*this).buffer_,
            );
            __v
        };
    }
    pub unsafe fn equal(
        this: LvalueRef<Const<Self>>,
        other: LvalueRef<Const<std_istreambuf_iterator_char__std_char_traits_char__>>,
    ) -> bool {
        let this = (this.as_ptr() as *const std_istreambuf_iterator_char__std_char_traits_char__);
        let other = (other.as_ptr() as *const std_istreambuf_iterator_char__std_char_traits_char__);
        return ((std_istreambuf_iterator_char__std_char_traits_char__::__at_end(LvalueRef::bind(
            this,
        )) as i32)
            == (std_istreambuf_iterator_char__std_char_traits_char__::__at_end(LvalueRef::bind(
                &raw const (*other),
            )) as i32));
    }
    pub unsafe fn __at_end(this: LvalueRef<Const<Self>>) -> bool {
        let this = (this.as_ptr() as *const std_istreambuf_iterator_char__std_char_traits_char__);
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
pub unsafe fn operator_eq_1(
    a: LvalueRef<Const<std_istreambuf_iterator_char__std_char_traits_char__>>,
    b: LvalueRef<Const<std_istreambuf_iterator_char__std_char_traits_char__>>,
) -> bool {
    let a = (a.as_ptr() as *const std_istreambuf_iterator_char__std_char_traits_char__);
    let b = (b.as_ptr() as *const std_istreambuf_iterator_char__std_char_traits_char__);
    return std_istreambuf_iterator_char__std_char_traits_char__::equal(
        LvalueRef::bind(&raw const (*a)),
        LvalueRef::bind(b),
    );
}
pub unsafe fn operator_ne_2(
    a: LvalueRef<Const<std_istreambuf_iterator_char__std_char_traits_char__>>,
    b: LvalueRef<Const<std_istreambuf_iterator_char__std_char_traits_char__>>,
) -> bool {
    let a = (a.as_ptr() as *const std_istreambuf_iterator_char__std_char_traits_char__);
    let b = (b.as_ptr() as *const std_istreambuf_iterator_char__std_char_traits_char__);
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
        let stream = (stream.as_ptr() as *mut Stream);
        (&raw mut (*this).buffer_)
            .write(BufferPointer::buffer(&(stream as *const Stream).cast_mut()));
        (&raw mut (*this).failed_).write(((*this).buffer_).is_null());
    }
    pub unsafe fn operator_assign_3(
        this: LvalueRef<Self>,
        mut value: libc::c_char,
    ) -> LvalueRef<std_ostreambuf_iterator_char__std_char_traits_char__> {
        let this = (this.as_ptr() as *mut std_ostreambuf_iterator_char__std_char_traits_char__);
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
        let this = (this.as_ptr() as *mut std_ostreambuf_iterator_char__std_char_traits_char__);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_inc_5(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_ostreambuf_iterator_char__std_char_traits_char__> {
        let this = (this.as_ptr() as *mut std_ostreambuf_iterator_char__std_char_traits_char__);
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
#[derive(Clone, VaArg, CppRecord, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
pub struct CoutRedirect {
    pub old: *mut Stream,
}
impl CoutRedirect {
    pub unsafe fn constructor_1(this: *mut Self, mut b: *mut Stream) {
        (&raw mut (*this).old).write(BufferPointer::set_buffer(
            &(libcc2rs::cout_unsafe() as *mut Stream),
            (b),
        ));
    }
}
impl Destructible for CoutRedirect {
    unsafe fn destroy(this: LvalueRef<Self>) {
        let this = (this.as_ptr() as *mut CoutRedirect);
        BufferPointer::set_buffer(&(libcc2rs::cout_unsafe() as *mut Stream), ((*this).old));
    }
}
pub unsafe fn say_3(mut n: i32) {
    {
        {
            {
                (*libcc2rs::cout_unsafe()).put_str(
                    ::std::ffi::CStr::from_ptr((c"said ".as_ptr()) as *const libc::c_char)
                        .to_bytes(),
                );
            };
            {
                (*libcc2rs::cout_unsafe()).put((n));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).endl();
        }
    };
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    {
        let mut o: Stream = Stream::from_file(
            ::std::ffi::CStr::from_ptr((c"/tmp/n1.txt".as_ptr())).to_bytes(),
            (Stream::OUT) | Stream::OUT,
        );
        let _dtor_o = DestroyGuard::new(&raw mut o);
        {
            (o).put_str(
                ::std::ffi::CStr::from_ptr(
                    (c"hello world\nline two\n".as_ptr()) as *const libc::c_char,
                )
                .to_bytes(),
            );
        };
    }
    let mut in_: Stream = Stream::from_file(
        ::std::ffi::CStr::from_ptr((c"/tmp/n1.txt".as_ptr())).to_bytes(),
        (Stream::IN) | Stream::IN,
    );
    let _dtor_in_ = DestroyGuard::new(&raw mut in_);
    object!(all, (Vec<libc::c_char>), |all| {
        temporary!(__tmp_0: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_0 = CxxAllocator::zero_init());
            basic_string_construct_4(
                all,
                ({
                    let mut __v: std_istreambuf_iterator_char__std_char_traits_char__ =
                        ZeroInitialization::zero_init();
                    std_istreambuf_iterator_char__std_char_traits_char__::constructor_2(
                        &raw mut __v,
                        LvalueRef::bind(&mut in_),
                    );
                    __v
                }),
                <std_istreambuf_iterator_char__std_char_traits_char__>::default(),
                LvalueRef::bind(&mut __tmp_0),
            )
        })
    });
    {
        match (({
            (*libcc2rs::cout_unsafe()).put((((all).len() - 1) as u64));
            &raw mut (*libcc2rs::cout_unsafe())
        } as *mut Stream),)
        {
            (__tmp_1,) => {
                (*__tmp_1).put(((in_).is_eof()));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    (in_).clear((Stream::GOOD));
    {
        (in_).seek_read((0_i64), 0);
    };
    let mut ss: Stream = Stream::from_bytes(Vec::new(), Stream::IN | Stream::OUT);
    let _dtor_ss = DestroyGuard::new(&raw mut ss);
    {
        (ss).put_buffer(&((&mut in_ as *const Stream).cast_mut()));
    };
    {
        temporary!(__tmp_2: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            (*libcc2rs::cout_unsafe()).put_str(&string_bytes(
                (&(*temporary!(__tmp_2 = bytes_to_string((ss).contents().to_vec())))),
            ));
        }
    };
    {
        temporary!(__tmp_3: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        temporary!(__tmp_4: RandomAccessIterator<libc::c_char> = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_3 = RandomAccessIterator::Vec((all).as_mut_ptr()));
            temporary!(
                __tmp_4 = RandomAccessIterator::Vec((all).as_mut_ptr().add((all).len() - 1))
            );
            copy_5(
                ParameterObject::bind(&mut __tmp_3),
                ParameterObject::bind(&mut __tmp_4),
                {
                    let mut __v: std_ostreambuf_iterator_char__std_char_traits_char__ =
                        ZeroInitialization::zero_init();
                    std_ostreambuf_iterator_char__std_char_traits_char__::constructor_1(
                        &raw mut __v,
                        LvalueRef::bind(&mut (*libcc2rs::cout_unsafe())),
                    );
                    __v
                },
            )
        })
    };
    let mut is: Stream = {
        temporary!(__tmp_5: Vec<libc::c_char> = ZeroInitialization::zero_init());
        Stream::from_bytes(
            string_bytes(
                (&(*temporary!(
                    __tmp_5 = std::slice::from_raw_parts(
                        (c"a b c".as_ptr()),
                        (0..)
                            .take_while(|&i| *(c"a b c".as_ptr()).add(i) != 0)
                            .count()
                            + 1
                    )
                    .to_vec()
                ))),
            ),
            (Stream::IN) | Stream::IN,
        )
    };
    let _dtor_is = DestroyGuard::new(&raw mut is);
    object!(v, (CxxVector<libc::c_char>), |v| Constructor::construct(
        (v),
        ()
    ));
    copy_6(
        {
            let mut __v: std_istreambuf_iterator_char__std_char_traits_char__ =
                ZeroInitialization::zero_init();
            std_istreambuf_iterator_char__std_char_traits_char__::constructor_2(
                &raw mut __v,
                LvalueRef::bind(&mut is),
            );
            __v
        },
        <std_istreambuf_iterator_char__std_char_traits_char__>::default(),
        back_inserter_0(LvalueRef::bind(&mut v)),
    );
    {
        {
            (*libcc2rs::cout_unsafe()).put((((v).size()) as u64));
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    object!(w, (CxxVector<libc::c_char>), |w| {
        temporary!(__tmp_6: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_6 = CxxAllocator::zero_init());
            vector_construct_values_7(
                w,
                {
                    let mut __v: std_istreambuf_iterator_char__std_char_traits_char__ =
                        ZeroInitialization::zero_init();
                    std_istreambuf_iterator_char__std_char_traits_char__::constructor_2(
                        &raw mut __v,
                        LvalueRef::bind(&mut ss),
                    );
                    __v
                },
                <std_istreambuf_iterator_char__std_char_traits_char__>::default(),
                LvalueRef::bind(&mut __tmp_6),
            )
        })
    });
    {
        {
            (*libcc2rs::cout_unsafe()).put((((w).size()) as u64));
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    let mut cap: Stream = Stream::from_bytes(Vec::new(), Stream::OUT);
    let _dtor_cap = DestroyGuard::new(&raw mut cap);
    {
        object!(
            r,
            CoutRedirect::constructor_1((&mut cap as *const Stream).cast_mut())
        );
        say_3(3);
        {
            {
                {
                    (*libcc2rs::cout_unsafe()).with_flags(Stream::HEX, Stream::BASEFIELD);
                };
                {
                    (*libcc2rs::cout_unsafe()).put((255));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).with_flags(Stream::DEC, Stream::BASEFIELD);
            }
        };
    }
    {
        temporary!(__tmp_8: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            match (({
                (*libcc2rs::cout_unsafe()).put_str(
                    ::std::ffi::CStr::from_ptr((c"[".as_ptr()) as *const libc::c_char).to_bytes(),
                );
                &raw mut (*libcc2rs::cout_unsafe())
            } as *mut Stream),)
            {
                (__tmp_7,) => {
                    (*__tmp_7).put_str(&string_bytes(
                        (&(*temporary!(__tmp_8 = bytes_to_string((cap).contents().to_vec())))),
                    ));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put_str(
                    ::std::ffi::CStr::from_ptr((c"]\n".as_ptr()) as *const libc::c_char).to_bytes(),
                );
            }
        }
    };
    let mut input: Stream = {
        temporary!(__tmp_9: Vec<libc::c_char> = ZeroInitialization::zero_init());
        Stream::from_bytes(
            string_bytes(
                (&(*temporary!(
                    __tmp_9 = std::slice::from_raw_parts(
                        (c"7 8 word\nrest of line\n".as_ptr()),
                        (0..)
                            .take_while(|&i| *(c"7 8 word\nrest of line\n".as_ptr()).add(i) != 0)
                            .count()
                            + 1
                    )
                    .to_vec()
                ))),
            ),
            (Stream::IN) | Stream::IN,
        )
    };
    let _dtor_input = DestroyGuard::new(&raw mut input);
    let mut old: *mut Stream = BufferPointer::set_buffer(
        &(libcc2rs::cin_unsafe() as *mut Stream),
        ((&mut input as *const Stream).cast_mut()),
    );
    let mut a: i32 = 0_i32;
    let mut b: i32 = 0_i32;
    let mut s: Vec<libc::c_char> = vec![0];
    let _dtor_s = DestroyGuard::new(&raw mut s);
    {
        {
            {
                (*libcc2rs::cin_unsafe()).extract((&mut a));
            };
            {
                (*libcc2rs::cin_unsafe()).extract((&mut b));
            }
        };
        {
            (*libcc2rs::cin_unsafe()).extract_string((&mut s));
        }
    };
    {
        (*libcc2rs::cin_unsafe()).ignore(1, -1);
    };
    let mut l: Vec<libc::c_char> = vec![0];
    let _dtor_l = DestroyGuard::new(&raw mut l);
    {
        (*libcc2rs::cin_unsafe()).get_line((&mut l), b'\n');
    };
    {
        match (({
            {
                {
                    {
                        {
                            (*libcc2rs::cout_unsafe()).put(((a) + (b)));
                        };
                        {
                            (*libcc2rs::cout_unsafe()).put_str(&string_bytes((&s)));
                        }
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put(('|' as libc::c_char));
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put_str(&string_bytes((&l)));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(('|' as libc::c_char));
                &raw mut (*libcc2rs::cout_unsafe())
            }
        } as *mut Stream),)
        {
            (__tmp_10,) => {
                (*__tmp_10).put(((*libcc2rs::cin_unsafe()).is_good()));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    (*libcc2rs::cin_unsafe()).get();
    {
        {
            (*libcc2rs::cout_unsafe()).put(((*libcc2rs::cin_unsafe()).is_eof()));
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    BufferPointer::set_buffer(&(libcc2rs::cin_unsafe() as *mut Stream), (old));
    {
        {
            (*libcc2rs::cout_unsafe()).put(((*libcc2rs::cin_unsafe()).is_good()));
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    let mut sb: Stream = Stream::from_bytes(Vec::new(), Stream::IN | Stream::OUT);
    let _dtor_sb = DestroyGuard::new(&raw mut sb);
    let mut os: Stream = Stream::over((&mut sb as *mut Stream));
    let _dtor_os = DestroyGuard::new(&raw mut os);
    {
        {
            (os).put_str(
                ::std::ffi::CStr::from_ptr((c"to buf ".as_ptr()) as *const libc::c_char).to_bytes(),
            );
        };
        {
            (os).put((1.5_f64));
        }
    };
    {
        temporary!(__tmp_11: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            {
                (*libcc2rs::cout_unsafe()).put_str(&string_bytes(
                    (&(*temporary!(__tmp_11 = bytes_to_string((sb).contents().to_vec())))),
                ));
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        }
    };
    let mut p: *mut Stream = BufferPointer::buffer(&(&mut os as *const Stream).cast_mut());
    {
        match ((match ((match ((match (({
            (*libcc2rs::cout_unsafe()).put(((p) == (&mut sb as *mut Stream)));
            &raw mut (*libcc2rs::cout_unsafe())
        } as *mut Stream),)
        {
            (__tmp_15,) => {
                (*__tmp_15).put((((*p).buffer_peek()) as libc::c_char));
                &raw mut (*__tmp_15)
            }
        } as *mut Stream),)
        {
            (__tmp_14,) => {
                (*__tmp_14).put((((*p).buffer_next()) as libc::c_char));
                &raw mut (*__tmp_14)
            }
        } as *mut Stream),)
        {
            (__tmp_13,) => {
                (*__tmp_13).put(
                    (({
                        (*p).buffer_next();
                        (*p).buffer_peek()
                    }) as libc::c_char),
                );
                &raw mut (*__tmp_13)
            }
        } as *mut Stream),)
        {
            (__tmp_12,) => {
                (*__tmp_12).put(((*p).buffer_available()));
            }
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    (*p).buffer_write(::std::slice::from_raw_parts(
        (c"xyz".as_ptr()).cast(),
        (3_i64) as usize,
    ));
    if (*p).buffer_write(&[('!' as libc::c_char) as u8]) == 1 {
        ('!' as libc::c_char) as u8 as i32
    } else {
        -1
    };
    {
        temporary!(__tmp_16: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            {
                (*libcc2rs::cout_unsafe()).put_str(&string_bytes(
                    (&(*temporary!(__tmp_16 = bytes_to_string((sb).contents().to_vec())))),
                ));
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        }
    };
    let mut buf: [libc::c_char; 4] = [(0 as libc::c_char); 4];
    {
        temporary!(__tmp_20: Vec<libc::c_char> = ZeroInitialization::zero_init());
        {
            match ((match (({
                let mut __tmp_19 = {
                    {
                        let __bytes = (*p).buffer_read((3_i64) as usize);
                        ::std::ptr::copy_nonoverlapping(
                            __bytes.as_ptr().cast(),
                            (buf.as_mut_ptr()),
                            __bytes.len(),
                        );
                        __bytes.len() as i64
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put((__tmp_19));
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream),)
            {
                (__tmp_18,) => {
                    (*__tmp_18).put_str(&string_bytes(
                        (&(*temporary!(
                            __tmp_20 = std::slice::from_raw_parts(
                                ((buf.as_mut_ptr()).cast_const()),
                                (3_usize)
                            )
                            .to_vec()
                            .iter()
                            .copied()
                            .chain(std::iter::once(0))
                            .collect::<Vec<_>>()
                        ))),
                    ));
                    &raw mut (*__tmp_18)
                }
            } as *mut Stream),)
            {
                (__tmp_17,) => {
                    (*__tmp_17).put((((*p).buffer_back(None)) as libc::c_char));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        }
    };
    let mut none: Stream = Stream::from_bytes(Vec::new(), Stream::OUT);
    let _dtor_none = DestroyGuard::new(&raw mut none);
    let mut empty: Stream = {
        temporary!(__tmp_21: Vec<libc::c_char> = ZeroInitialization::zero_init());
        Stream::from_bytes(
            string_bytes(
                (&(*temporary!(
                    __tmp_21 = std::slice::from_raw_parts(
                        (c"".as_ptr()),
                        (0..).take_while(|&i| *(c"".as_ptr()).add(i) != 0).count() + 1
                    )
                    .to_vec()
                ))),
            ),
            (Stream::IN) | Stream::IN,
        )
    };
    let _dtor_empty = DestroyGuard::new(&raw mut empty);
    {
        (none).put_buffer(&((&mut empty as *const Stream).cast_mut()));
    };
    {
        {
            (*libcc2rs::cout_unsafe()).put(((none).is_failed()));
        };
        {
            (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
        }
    };
    let mut f: Stream = Stream::from_file(
        ::std::ffi::CStr::from_ptr((c"/tmp/n1b.txt".as_ptr())).to_bytes(),
        (Stream::OUT) | Stream::OUT,
    );
    let _dtor_f = DestroyGuard::new(&raw mut f);
    let out: *mut Stream = &mut f;
    {
        temporary!(__tmp_22: Stream = ZeroInitialization::zero_init());
        {
            (*out).put_buffer(
                &((temporary!(
                    __tmp_22 = Stream::from_file(
                        ::std::ffi::CStr::from_ptr((c"/tmp/n1.txt".as_ptr())).to_bytes(),
                        (Stream::IN) | Stream::IN
                    )
                ) as *const Stream)
                    .cast_mut()),
            );
        }
    };
    (f).close();
    let mut back: Stream = Stream::from_file(
        ::std::ffi::CStr::from_ptr((c"/tmp/n1b.txt".as_ptr())).to_bytes(),
        (Stream::IN) | Stream::IN,
    );
    let _dtor_back = DestroyGuard::new(&raw mut back);
    let mut line: Vec<libc::c_char> = vec![0];
    let _dtor_line = DestroyGuard::new(&raw mut line);
    'loop_: while !(*{
        (back).get_line((&mut line), b'\n');
        &mut (back)
    })
    .is_failed()
    {
        {
            {
                (*libcc2rs::cout_unsafe()).put_str(&string_bytes((&line)));
            };
            {
                (*libcc2rs::cout_unsafe()).put((';' as libc::c_char));
            }
        };
    }
    {
        (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
    };
    libc::remove((c"/tmp/n1.txt".as_ptr()));
    libc::remove((c"/tmp/n1b.txt".as_ptr()));
    0
}
pub unsafe fn copy_5(
    first: ParameterObject<RandomAccessIterator<libc::c_char>>,
    last: ParameterObject<RandomAccessIterator<libc::c_char>>,
    mut out: std_ostreambuf_iterator_char__std_char_traits_char__,
) -> std_ostreambuf_iterator_char__std_char_traits_char__ {
    let first = (first.as_ptr() as *mut RandomAccessIterator<libc::c_char>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<libc::c_char>);
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            std_ostreambuf_iterator_char__std_char_traits_char__ :: operator_assign_3 ( LvalueRef::bind(&raw mut ( * ((std_ostreambuf_iterator_char__std_char_traits_char__ :: operator_deref ( LvalueRef::bind(&raw mut out ) , ) ).as_ptr() as *mut std_ostreambuf_iterator_char__std_char_traits_char__ ) ) ) , ( * ((Indirection::indirection((first ).bind_lvalue_const())).as_ptr() as *mut libc::c_char ) ) , ) ;
            std_ostreambuf_iterator_char__std_char_traits_char__::operator_inc_5(LvalueRef::bind(
                &raw mut out,
            ));
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    return out;
}
pub unsafe fn copy_6(
    mut first: std_istreambuf_iterator_char__std_char_traits_char__,
    mut last: std_istreambuf_iterator_char__std_char_traits_char__,
    mut out: std_back_insert_iterator_std_vector_char__std_allocator_char___,
) -> std_back_insert_iterator_std_vector_char__std_allocator_char___ {
    'loop_: while ({
        let _a: *const std_istreambuf_iterator_char__std_char_traits_char__ = &first;
        operator_ne_2(LvalueRef::bind(_a), LvalueRef::bind(&last))
    }) {
        'for_body: {
            {
                temporary!(__tmp_23: libc::c_char = ZeroInitialization::zero_init());
                ({
                    temporary!(
                        __tmp_23 =
                            std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                                LvalueRef::bind(&raw const first),
                            )
                    );
                    std_back_insert_iterator_std_vector_char__std_allocator_char___ :: operator_assign_3 ( LvalueRef::bind(&raw mut ( * ((std_back_insert_iterator_std_vector_char__std_allocator_char___ :: operator_deref ( LvalueRef::bind(&raw mut out ) , ) ).as_ptr() as *mut std_back_insert_iterator_std_vector_char__std_allocator_char___ ) ) ) , RvalueRef ::bind ( & mut __tmp_23 ) , )
                })
            };
            std_back_insert_iterator_std_vector_char__std_allocator_char___::operator_inc_5(
                LvalueRef::bind(&raw mut out),
            );
        }
        std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(LvalueRef::bind(
            &raw mut first,
        ));
    }
    return out;
}
pub unsafe fn basic_string_construct_4(
    __return: *mut Vec<libc::c_char>,
    mut first: std_istreambuf_iterator_char__std_char_traits_char__,
    mut last: std_istreambuf_iterator_char__std_char_traits_char__,
    _a2: LvalueRef<Const<CxxAllocator<libc::c_char>>>,
) {
    let _a2 = (_a2.as_ptr() as *const CxxAllocator<libc::c_char>);
    let mut string: Vec<libc::c_char> = vec![0];
    let _dtor_string = DestroyGuard::new(&raw mut string);
    'loop_: while ({
        let _a: *const std_istreambuf_iterator_char__std_char_traits_char__ = &first;
        operator_ne_2(LvalueRef::bind(_a), LvalueRef::bind(&last))
    }) {
        'for_body: {
            {
                let mut __tmp_24 = {
                    std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                        LvalueRef::bind(&raw const first),
                    )
                };
                (string).pop();
                (string).push((__tmp_24));
                (string).push(0)
            };
        }
        std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(LvalueRef::bind(
            &raw mut first,
        ));
    }
    __return.write(std::mem::replace((&mut string), vec![0]));
    return;
}
pub unsafe fn vector_construct_values_7(
    __return: *mut CxxVector<libc::c_char>,
    mut first: std_istreambuf_iterator_char__std_char_traits_char__,
    mut last: std_istreambuf_iterator_char__std_char_traits_char__,
    allocator: LvalueRef<Const<CxxAllocator<libc::c_char>>>,
) {
    let allocator = (allocator.as_ptr() as *const CxxAllocator<libc::c_char>);
    object!(result, (CxxVector<libc::c_char>), |result| {
        Constructor::construct((result), ((allocator).bind_lvalue_const(),))
    });
    'loop_: while ({
        let _a: *const std_istreambuf_iterator_char__std_char_traits_char__ = &first;
        operator_ne_2(LvalueRef::bind(_a), LvalueRef::bind(&last))
    }) {
        'for_body: {
            &mut *CxxVector::emplace_back(
                (&mut result).bind_lvalue(),
                std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                    LvalueRef::bind(&raw const first),
                ),
            );
        }
        std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(LvalueRef::bind(
            &raw mut first,
        ));
    }
    Constructor::construct((__return), ((&mut result).bind_rvalue(),));
    return;
}
impl Swappable for std_istreambuf_iterator_char__std_char_traits_char__ {
    unsafe fn swap(t: LvalueRef<Self>, u: LvalueRef<Self>) {
        let t = (t.as_ptr() as *mut Self);
        let u = (u.as_ptr() as *mut Self);
        swap((t).bind_lvalue(), (u).bind_lvalue());
    }
}
impl Indirection<LvalueRef<Const<Self>>> for std_istreambuf_iterator_char__std_char_traits_char__ {
    type IndirectionResult = libc::c_char;
    unsafe fn indirection(a: LvalueRef<Const<Self>>) -> libc::c_char {
        let a = (a.as_ptr() as *const Self);
        Self::operator_deref(LvalueRef::bind(&raw const (*a)))
    }
}
impl PrefixIncrement<LvalueRef<Self>> for std_istreambuf_iterator_char__std_char_traits_char__ {
    type PrefixIncrementResult = LvalueRef<Self>;
    unsafe fn prefix_increment(a: LvalueRef<Self>) -> LvalueRef<Self> {
        let a = (a.as_ptr() as *mut Self);
        LvalueRef::bind(
            &mut (*((Self::operator_inc_6(LvalueRef::bind(&raw mut (*a)))).as_ptr() as *mut Self)),
        )
    }
}
impl PostfixIncrement<LvalueRef<Self>> for std_istreambuf_iterator_char__std_char_traits_char__ {
    type PostfixIncrementResult = std_istreambuf_iterator_char____proxy;
    unsafe fn postfix_increment(
        __return: *mut std_istreambuf_iterator_char____proxy,
        a: LvalueRef<Self>,
    ) {
        let a = (a.as_ptr() as *mut Self);
        __return.write(Self::operator_post_inc_7(LvalueRef::bind(&raw mut (*a)), 0));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)>
    for std_istreambuf_iterator_char__std_char_traits_char__
{
    unsafe fn construct(__return: *mut Self, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *const Self);
        __return.write((*args));
    }
}
impl Cpp17EqualityComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std_istreambuf_iterator_char__std_char_traits_char__
{
    type EqualResult = bool;
    unsafe fn equal(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = (a.as_ptr() as *const Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(
            ({
                let _a: *const Self = a;
                operator_eq_1(LvalueRef::bind(_a), LvalueRef::bind(b))
            }),
        );
    }
}
impl NotEqualComparable<Self, LvalueRef<Const<Self>>, LvalueRef<Const<Self>>>
    for std_istreambuf_iterator_char__std_char_traits_char__
{
    type NotEqualResult = bool;
    unsafe fn not_equal(__return: *mut bool, a: LvalueRef<Const<Self>>, b: LvalueRef<Const<Self>>) {
        let a = (a.as_ptr() as *const Self);
        let b = (b.as_ptr() as *const Self);
        __return.write(
            ({
                let _a: *const Self = a;
                operator_ne_2(LvalueRef::bind(_a), LvalueRef::bind(b))
            }),
        );
    }
}
impl Constructor<(RvalueRef<Self>,)> for std_istreambuf_iterator_char__std_char_traits_char__ {
    unsafe fn construct(__return: *mut Self, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = (args.as_ptr() as *mut Self);
        __return.write((*args));
    }
}
pub unsafe fn __cpp2rust_init_globals() {}
