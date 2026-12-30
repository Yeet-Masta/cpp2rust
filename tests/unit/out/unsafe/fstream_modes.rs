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
pub struct std_ostream_iterator_int__char__std_char_traits_char__ {
    stream_: *mut Stream,
    delimiter_: *const libc::c_char,
}
impl std_ostream_iterator_int__char__std_char_traits_char__ {
    pub unsafe fn constructor_2(
        this: *mut Self,
        stream: LvalueRef<Stream>,
        mut delimiter: *const libc::c_char,
    ) {
        let stream = (stream.as_ptr() as *mut Stream);
        (&raw mut (*this).stream_).write((stream));
        (&raw mut (*this).delimiter_).write(delimiter);
    }
    pub unsafe fn operator_assign_3(
        this: LvalueRef<Self>,
        value: LvalueRef<Const<i32>>,
    ) -> LvalueRef<std_ostream_iterator_int__char__std_char_traits_char__> {
        let this = (this.as_ptr() as *mut std_ostream_iterator_int__char__std_char_traits_char__);
        let value = (value.as_ptr() as *const i32);
        {
            (*(*this).stream_).put((*value));
        };
        if !(((*this).delimiter_).is_null()) {
            {
                (*(*this).stream_).put_str(
                    ::std::ffi::CStr::from_ptr(((*this).delimiter_) as *const libc::c_char)
                        .to_bytes(),
                );
            };
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_ostream_iterator_int__char__std_char_traits_char__> {
        let this = (this.as_ptr() as *mut std_ostream_iterator_int__char__std_char_traits_char__);
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_inc_5(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_ostream_iterator_int__char__std_char_traits_char__> {
        let this = (this.as_ptr() as *mut std_ostream_iterator_int__char__std_char_traits_char__);
        return LvalueRef::bind(&mut (*this));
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
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut fn_: *const libc::c_char = c"test_fstream_modes.txt".as_ptr();
    {
        let mut f: Stream = Stream::from_file(
            ::std::ffi::CStr::from_ptr((fn_)).to_bytes(),
            (Stream::OUT) | Stream::OUT,
        );
        let _dtor_f = DestroyGuard::new(&raw mut f);
        {
            {
                {
                    (f).put_str(
                        ::std::ffi::CStr::from_ptr((c"hello ".as_ptr()) as *const libc::c_char)
                            .to_bytes(),
                    );
                };
                {
                    (f).put((42));
                }
            };
            {
                (f).put_str(
                    ::std::ffi::CStr::from_ptr((c"\nline two\n".as_ptr()) as *const libc::c_char)
                        .to_bytes(),
                );
            }
        };
        if (f).is_failed() {
            return 1;
        }
    }
    {
        let mut f: Stream = Stream::from_file(
            ::std::ffi::CStr::from_ptr((fn_)).to_bytes(),
            (Stream::APP) | Stream::OUT,
        );
        let _dtor_f = DestroyGuard::new(&raw mut f);
        {
            {
                (f).put_str(
                    ::std::ffi::CStr::from_ptr((c"more".as_ptr()) as *const libc::c_char)
                        .to_bytes(),
                );
            };
            {
                (f).endl();
            }
        };
        (f).close();
        {
            {
                let mut __tmp_0 = { (f).is_open() };
                (*libcc2rs::cout_unsafe()).put((__tmp_0));
            };
            {
                (*libcc2rs::cout_unsafe()).put_str(
                    ::std::ffi::CStr::from_ptr((c"\n".as_ptr()) as *const libc::c_char).to_bytes(),
                );
            }
        };
    }
    {
        let mut f: Stream = Stream::from_file(
            ::std::ffi::CStr::from_ptr((fn_)).to_bytes(),
            (Stream::IN) | Stream::IN,
        );
        let _dtor_f = DestroyGuard::new(&raw mut f);
        let mut l: Vec<libc::c_char> = vec![0];
        let _dtor_l = DestroyGuard::new(&raw mut l);
        let mut n: i32 = 0;
        'loop_: while !(*{
            (f).get_line((&mut l), b'\n');
            &mut (f)
        })
        .is_failed()
        {
            {
                {
                    {
                        {
                            let mut __tmp_1 = { (*n.prefix_inc()) };
                            (*libcc2rs::cout_unsafe()).put((__tmp_1));
                        };
                        {
                            (*libcc2rs::cout_unsafe()).put((' ' as libc::c_char));
                        }
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put_str(&string_bytes((&l)));
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
                }
            };
        }
    }
    {
        let mut f: Stream = {
            temporary!(__tmp_2: Vec<libc::c_char> = ZeroInitialization::zero_init());
            Stream::from_file(
                &string_bytes(
                    (&(*temporary!(
                        __tmp_2 = std::slice::from_raw_parts(
                            (fn_),
                            (0..).take_while(|&i| *(fn_).add(i) != 0).count() + 1
                        )
                        .to_vec()
                    ))),
                ),
                (Stream::IN) | Stream::IN,
            )
        };
        let _dtor_f = DestroyGuard::new(&raw mut f);
        let mut w: Vec<libc::c_char> = vec![0];
        let _dtor_w = DestroyGuard::new(&raw mut w);
        let mut i: i32 = 0_i32;
        {
            {
                (f).extract_string((&mut w));
            };
            {
                (f).extract((&mut i));
            }
        };
        {
            {
                {
                    (*libcc2rs::cout_unsafe()).put_str(&string_bytes((&w)));
                };
                {
                    (*libcc2rs::cout_unsafe()).put((i));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        };
        {
            (f).ignore((100_i64), (('\n' as libc::c_char) as i32));
        };
        {
            (f).get_line((&mut w), b'\n');
        };
        {
            match ((match (({
                (*libcc2rs::cout_unsafe()).put_str(&string_bytes((&w)));
                &raw mut (*libcc2rs::cout_unsafe())
            } as *mut Stream),)
            {
                (__tmp_4,) => {
                    (*__tmp_4).put((((f).peek()) as libc::c_char));
                    &raw mut (*__tmp_4)
                }
            } as *mut Stream),)
            {
                (__tmp_3,) => {
                    (*__tmp_3).put(((f).read_position()));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        };
    }
    {
        let mut f: Stream = Stream::from_file(
            ::std::ffi::CStr::from_ptr((fn_)).to_bytes(),
            (Stream::IN) | Stream::IN,
        );
        let _dtor_f = DestroyGuard::new(&raw mut f);
        let mut all: Vec<libc::c_char> =
            bytes_to_string((*((&mut f).bind_lvalue().as_ptr())).read_to_end());
        let _dtor_all = DestroyGuard::new(&raw mut all);
        {
            {
                (*libcc2rs::cout_unsafe()).put((((all).len() - 1) as u64));
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        };
    }
    {
        let mut f: Stream = Stream::from_file(
            ::std::ffi::CStr::from_ptr((fn_)).to_bytes(),
            ((Stream::BINARY) | (Stream::ATE)) | Stream::IN,
        );
        let _dtor_f = DestroyGuard::new(&raw mut f);
        let mut sz: i64 = (f).read_position();
        {
            (f).seek_read((0_i64), (0));
        };
        object!(b, (CxxVector<libc::c_char>), |b| Constructor::construct(
            (b),
            (((sz) as usize),)
        ));
        {
            let mut __tmp_5 = { (b).data() };
            let __bytes = (f).read_bytes((sz) as usize);
            ::std::ptr::copy_nonoverlapping(
                __bytes.as_ptr() as *const libc::c_char,
                (__tmp_5),
                __bytes.len(),
            );
        };
        {
            match ((match (({
                {
                    (*libcc2rs::cout_unsafe()).put((sz));
                };
                {
                    (*libcc2rs::cout_unsafe()).put((' ' as libc::c_char));
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream),)
            {
                (__tmp_7,) => {
                    (*__tmp_7).put(((f).count()));
                    &raw mut (*__tmp_7)
                }
            } as *mut Stream),)
            {
                (__tmp_6,) => {
                    (*__tmp_6).put((*(b).element((1_usize))));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        };
    }
    {
        let mut f: Stream = Stream::from_file(
            ::std::ffi::CStr::from_ptr((c"/nonexistent/x".as_ptr())).to_bytes(),
            (Stream::IN) | Stream::IN,
        );
        let _dtor_f = DestroyGuard::new(&raw mut f);
        {
            match ((match (({
                let mut __tmp_10 = { (f).is_open() };
                {
                    (*libcc2rs::cout_unsafe()).put((__tmp_10));
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream),)
            {
                (__tmp_9,) => {
                    (*__tmp_9).put(((f).is_failed()));
                    &raw mut (*__tmp_9)
                }
            } as *mut Stream),)
            {
                (__tmp_8,) => {
                    (*__tmp_8).put(((f).is_good()));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        };
    }
    {
        let mut f: Stream = Stream::from_file(
            ::std::ffi::CStr::from_ptr((fn_)).to_bytes(),
            ((Stream::IN) | (Stream::OUT)),
        );
        let _dtor_f = DestroyGuard::new(&raw mut f);
        {
            (f).seek_write((0_i64), 0);
        };
        {
            (f).put_str(
                ::std::ffi::CStr::from_ptr((c"J".as_ptr()) as *const libc::c_char).to_bytes(),
            );
        };
        {
            (f).seek_read((0_i64), 0);
        };
        let mut c: libc::c_char = (0 as libc::c_char);
        let mut k: i32 = 0;
        'loop_: while !(*{
            (f).get_char((&mut c));
            &mut (f)
        })
        .is_failed()
        {
            k += (((c as i32) == (('J' as libc::c_char) as i32)) as i32);
        }
        {
            match (({
                (*libcc2rs::cout_unsafe()).put((k));
                &raw mut (*libcc2rs::cout_unsafe())
            } as *mut Stream),)
            {
                (__tmp_11,) => {
                    (*__tmp_11).put(((f).is_eof()));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
            }
        };
    }
    object!(v, (CxxVector<i32>), |v| Constructor::construct(
        (v),
        (
            (&mut (CxxInitializerList::new((&mut ([1, 2, 3,]) as *const i32), 3)))
                .bind_parameter_object(),
        )
    ));
    {
        temporary!(__tmp_12: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_13: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        ({
            temporary!(__tmp_12 = (v).begin());
            temporary!(__tmp_13 = (v).end());
            copy_0(
                ParameterObject::bind(&mut __tmp_12),
                ParameterObject::bind(&mut __tmp_13),
                {
                    let mut __v: std_ostream_iterator_int__char__std_char_traits_char__ =
                        ZeroInitialization::zero_init();
                    std_ostream_iterator_int__char__std_char_traits_char__::constructor_2(
                        &raw mut __v,
                        LvalueRef::bind(&mut (*libcc2rs::cout_unsafe())),
                        c", ".as_ptr(),
                    );
                    __v
                },
            )
        })
    };
    {
        (*libcc2rs::cout_unsafe()).put(('\n' as libc::c_char));
    };
    libc::remove((fn_));
    0
}
pub unsafe fn copy_0(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut out: std_ostream_iterator_int__char__std_char_traits_char__,
) -> std_ostream_iterator_int__char__std_char_traits_char__ {
    let first = (first.as_ptr() as *mut RandomAccessIterator<i32>);
    let last = (last.as_ptr() as *mut RandomAccessIterator<i32>);
    'loop_: while NotEqualComparable::is_not_equal(
        (first).bind_lvalue_const(),
        (last).bind_lvalue_const(),
    ) {
        'for_body: {
            std_ostream_iterator_int__char__std_char_traits_char__ :: operator_assign_3 ( LvalueRef::bind(&raw mut ( * ((std_ostream_iterator_int__char__std_char_traits_char__ :: operator_deref ( LvalueRef::bind(&raw mut out ) , ) ).as_ptr() as *mut std_ostream_iterator_int__char__std_char_traits_char__ ) ) ) , LvalueRef ::bind ( & ( * ((Indirection::indirection((first ).bind_lvalue_const())).as_ptr() as *mut i32 ) ) ) , ) ;
            std_ostream_iterator_int__char__std_char_traits_char__::operator_inc_5(
                LvalueRef::bind(&raw mut out),
            );
        }
        PrefixIncrement::prefix_increment((first).bind_lvalue()).as_ptr();
    }
    return out;
}
pub unsafe fn __cpp2rust_init_globals() {}
