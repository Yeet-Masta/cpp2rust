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
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct __mbstate_t {
    pub __count: i32,
    pub __value: u32,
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
pub unsafe fn operator_ne_0(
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
        let stream = stream.as_ptr() as *mut Stream;
        (&raw mut (*this).stream_).write(stream);
        (&raw mut (*this).delimiter_).write(delimiter);
    }
    pub unsafe fn operator_assign_3(
        this: LvalueRef<Self>,
        value: LvalueRef<Const<i32>>,
    ) -> LvalueRef<std_ostream_iterator_int__char__std_char_traits_char__> {
        let this = this.as_ptr() as *mut std_ostream_iterator_int__char__std_char_traits_char__;
        let value = value.as_ptr() as *const i32;
        {
            (*(*this).stream_).put(*value);
        };
        if !(((*this).delimiter_).is_null()) {
            {
                (*(*this).stream_).put_c_str(((*this).delimiter_) as *const libc::c_char);
            };
        }
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_deref(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_ostream_iterator_int__char__std_char_traits_char__> {
        let this = this.as_ptr() as *mut std_ostream_iterator_int__char__std_char_traits_char__;
        return LvalueRef::bind(&mut (*this));
    }
    pub unsafe fn operator_inc_5(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_ostream_iterator_int__char__std_char_traits_char__> {
        let this = this.as_ptr() as *mut std_ostream_iterator_int__char__std_char_traits_char__;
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
            ::std::ffi::CStr::from_ptr(fn_).to_bytes(),
            (Stream::OUT) | Stream::OUT,
        );
        let _dtor_f = DestroyGuard::new(&raw mut f);
        {
            {
                {
                    (f).put_c_str((c"hello ".as_ptr()) as *const libc::c_char);
                };
                {
                    (f).put(42);
                }
            };
            {
                (f).put_c_str((c"\nline two\n".as_ptr()) as *const libc::c_char);
            }
        };
        if (f).is_failed() {
            return 1;
        }
    }
    {
        let mut f: Stream = Stream::from_file(
            ::std::ffi::CStr::from_ptr(fn_).to_bytes(),
            (Stream::APP) | Stream::OUT,
        );
        let _dtor_f = DestroyGuard::new(&raw mut f);
        {
            {
                (f).put_c_str((c"more".as_ptr()) as *const libc::c_char);
            };
            {
                (f).endl();
            }
        };
        (f).close();
        {
            {
                let mut __tmp_0 = { (f).is_open() };
                (*libcc2rs::cout_unsafe()).put(__tmp_0);
            };
            {
                (*libcc2rs::cout_unsafe()).put_c_str((c"\n".as_ptr()) as *const libc::c_char);
            }
        };
    }
    {
        let mut f: Stream = Stream::from_file(
            ::std::ffi::CStr::from_ptr(fn_).to_bytes(),
            (Stream::IN) | Stream::IN,
        );
        let _dtor_f = DestroyGuard::new(&raw mut f);
        let mut l: Vec<libc::c_char> = vec![0];
        let _dtor_l = DestroyGuard::new(&raw mut l);
        let mut n: i32 = 0;
        'loop_: while !(*{
            (f).get_line(&mut l, b'\n');
            &mut (f)
        })
        .is_failed()
        {
            {
                {
                    {
                        {
                            let mut __tmp_1 = { *n.prefix_inc() };
                            (*libcc2rs::cout_unsafe()).put(__tmp_1);
                        };
                        {
                            (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                        }
                    };
                    {
                        (*libcc2rs::cout_unsafe()).put_str(&string_bytes(&l));
                    }
                };
                {
                    (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
                }
            };
        }
    }
    {
        let mut f: Stream = {
            temporary!(__tmp_2: Vec<libc::c_char> = ZeroInitialization::zero_init());
            Stream::from_file(
                &string_bytes(
                    &(*temporary!(
                        __tmp_2 = std::slice::from_raw_parts(
                            fn_,
                            (0..).take_while(|&i| *(fn_).add(i) != 0).count() + 1
                        )
                        .to_vec()
                    )),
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
                (f).extract_string(&mut w);
            };
            {
                (f).extract(&mut i);
            }
        };
        {
            {
                {
                    (*libcc2rs::cout_unsafe()).put_str(&string_bytes(&w));
                };
                {
                    (*libcc2rs::cout_unsafe()).put(i);
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        };
        {
            (f).ignore(100_i64, ('\n' as libc::c_char) as i32);
        };
        {
            (f).get_line(&mut w, b'\n');
        };
        {
            match (match ({
                (*libcc2rs::cout_unsafe()).put_str(&string_bytes(&w));
                &raw mut (*libcc2rs::cout_unsafe())
            } as *mut Stream,)
            {
                (__tmp_4,) => {
                    (*__tmp_4).put(((f).peek()) as libc::c_char);
                    &raw mut (*__tmp_4)
                }
            } as *mut Stream,)
            {
                (__tmp_3,) => {
                    (*__tmp_3).put((f).read_position());
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        };
    }
    {
        let mut f: Stream = Stream::from_file(
            ::std::ffi::CStr::from_ptr(fn_).to_bytes(),
            (Stream::IN) | Stream::IN,
        );
        let _dtor_f = DestroyGuard::new(&raw mut f);
        object!(all, Vec<libc::c_char>, |all| {
            temporary!(__tmp_5: CxxAllocator<libc::c_char> = ZeroInitialization::zero_init());
            {
                temporary!(__tmp_5 = CxxAllocator::zero_init());
                basic_string_construct_1(
                    all,
                    {
                        let mut __v: std_istreambuf_iterator_char__std_char_traits_char__ =
                            ZeroInitialization::zero_init();
                        std_istreambuf_iterator_char__std_char_traits_char__::constructor_2(
                            &raw mut __v,
                            LvalueRef::bind(&mut f),
                        );
                        __v
                    },
                    <std_istreambuf_iterator_char__std_char_traits_char__>::default(),
                    LvalueRef::bind(&mut __tmp_5),
                )
            }
        });
        {
            {
                (*libcc2rs::cout_unsafe()).put(((all).len() - 1) as u64);
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        };
    }
    {
        let mut f: Stream = Stream::from_file(
            ::std::ffi::CStr::from_ptr(fn_).to_bytes(),
            ((Stream::BINARY) | (Stream::ATE)) | Stream::IN,
        );
        let _dtor_f = DestroyGuard::new(&raw mut f);
        let mut sz: i64 = (f).read_position();
        {
            (f).seek_read(0_i64, 0);
        };
        object!(b, CxxVector<libc::c_char>, |b| Constructor::construct(
            b,
            ((sz) as usize,)
        ));
        {
            let mut __tmp_6 = { (b).data() };
            let __bytes = (f).read_bytes((sz) as usize);
            ::std::ptr::copy_nonoverlapping(
                __bytes.as_ptr() as *const libc::c_char,
                __tmp_6,
                __bytes.len(),
            );
        };
        {
            match (match ({
                {
                    (*libcc2rs::cout_unsafe()).put(sz);
                };
                {
                    (*libcc2rs::cout_unsafe()).put(' ' as libc::c_char);
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream,)
            {
                (__tmp_8,) => {
                    (*__tmp_8).put((f).count());
                    &raw mut (*__tmp_8)
                }
            } as *mut Stream,)
            {
                (__tmp_7,) => {
                    (*__tmp_7).put(*(b).element(1_usize));
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        };
    }
    {
        let mut f: Stream = Stream::from_file(
            ::std::ffi::CStr::from_ptr(c"/nonexistent/x".as_ptr()).to_bytes(),
            (Stream::IN) | Stream::IN,
        );
        let _dtor_f = DestroyGuard::new(&raw mut f);
        {
            match (match ({
                let mut __tmp_11 = { (f).is_open() };
                {
                    (*libcc2rs::cout_unsafe()).put(__tmp_11);
                    &raw mut (*libcc2rs::cout_unsafe())
                }
            } as *mut Stream,)
            {
                (__tmp_10,) => {
                    (*__tmp_10).put((f).is_failed());
                    &raw mut (*__tmp_10)
                }
            } as *mut Stream,)
            {
                (__tmp_9,) => {
                    (*__tmp_9).put((f).is_good());
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        };
    }
    {
        let mut f: Stream = Stream::from_file(
            ::std::ffi::CStr::from_ptr(fn_).to_bytes(),
            (Stream::IN) | (Stream::OUT),
        );
        let _dtor_f = DestroyGuard::new(&raw mut f);
        {
            (f).seek_write(0_i64, 0);
        };
        {
            (f).put_c_str((c"J".as_ptr()) as *const libc::c_char);
        };
        {
            (f).seek_read(0_i64, 0);
        };
        let mut c: libc::c_char = 0 as libc::c_char;
        let mut k: i32 = 0;
        'loop_: while !(*{
            (f).get_char(&mut c);
            &mut (f)
        })
        .is_failed()
        {
            k += ((c as i32) == (('J' as libc::c_char) as i32)) as i32;
        }
        {
            match ({
                (*libcc2rs::cout_unsafe()).put(k);
                &raw mut (*libcc2rs::cout_unsafe())
            } as *mut Stream,)
            {
                (__tmp_12,) => {
                    (*__tmp_12).put((f).is_eof());
                }
            };
            {
                (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
            }
        };
    }
    object!(v, CxxVector<i32>, |v| Constructor::construct(
        v,
        (
            (&mut (CxxInitializerList::new(&mut ([1, 2, 3,]) as *const i32, 3)))
                .bind_parameter_object(),
        )
    ));
    {
        temporary!(__tmp_13: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        temporary!(__tmp_14: RandomAccessIterator<i32> = ZeroInitialization::zero_init());
        {
            temporary!(__tmp_13 = (v).begin());
            temporary!(__tmp_14 = (v).end());
            copy_2(
                ParameterObject::bind(&mut __tmp_13),
                ParameterObject::bind(&mut __tmp_14),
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
        }
    };
    {
        (*libcc2rs::cout_unsafe()).put('\n' as libc::c_char);
    };
    libc::remove(fn_);
    0
}
pub unsafe fn copy_2(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut out: std_ostream_iterator_int__char__std_char_traits_char__,
) -> std_ostream_iterator_int__char__std_char_traits_char__ {
    let first = first.as_ptr() as *mut RandomAccessIterator<i32>;
    let last = last.as_ptr() as *mut RandomAccessIterator<i32>;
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
pub unsafe fn allocator_allocate_3(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut i32 {
    let self_ = self_.as_ptr() as *mut CxxAllocator<i32>;
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_allocate_4(
    self_: LvalueRef<CxxAllocator<libc::c_char>>,
    mut n: usize,
    mut _a2: *const ::libc::c_void,
) -> *mut libc::c_char {
    let self_ = self_.as_ptr() as *mut CxxAllocator<libc::c_char>;
    return <CxxAllocator<libc::c_char> as Cpp17Allocator>::allocate((self_).bind_lvalue(), n);
}
pub unsafe fn allocator_max_size_5(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<i32>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub unsafe fn allocator_max_size_6(_a0: LvalueRef<Const<CxxAllocator<libc::c_char>>>) -> usize {
    let _a0 = _a0.as_ptr() as *const CxxAllocator<libc::c_char>;
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<libc::c_char>() as u64) as usize;
}
pub unsafe fn allocator_construct_7(
    _a0: LvalueRef<CxxAllocator<libc::c_char>>,
    mut object: *mut libc::c_char,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<libc::c_char>;
    {
        let __p: *mut libc::c_char = (object as *mut ::libc::c_void).cast();
        (__p).write(0 as libc::c_char);
        __p
    };
}
pub unsafe fn allocator_construct_8(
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
pub unsafe fn allocator_construct_9(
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
pub unsafe fn allocator_destroy_10(_a0: LvalueRef<CxxAllocator<i32>>, mut object: *mut i32) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<i32>;
}
pub unsafe fn allocator_destroy_11(
    _a0: LvalueRef<CxxAllocator<libc::c_char>>,
    mut object: *mut libc::c_char,
) {
    let _a0 = _a0.as_ptr() as *mut CxxAllocator<libc::c_char>;
}
pub unsafe fn basic_string_construct_1(
    __return: *mut Vec<libc::c_char>,
    mut first: std_istreambuf_iterator_char__std_char_traits_char__,
    mut last: std_istreambuf_iterator_char__std_char_traits_char__,
    _a2: LvalueRef<Const<CxxAllocator<libc::c_char>>>,
) {
    let _a2 = _a2.as_ptr() as *const CxxAllocator<libc::c_char>;
    let mut string: Vec<libc::c_char> = vec![0];
    let _dtor_string = DestroyGuard::new(&raw mut string);
    'loop_: while {
        let _a: *const std_istreambuf_iterator_char__std_char_traits_char__ = &first;
        operator_ne_0(LvalueRef::bind(_a), LvalueRef::bind(&last))
    } {
        'for_body: {
            {
                let mut __tmp_15 = {
                    std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(
                        LvalueRef::bind(&raw const first),
                    )
                };
                (string).pop();
                (string).push(__tmp_15);
                (string).push(0)
            };
        }
        std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(LvalueRef::bind(
            &raw mut first,
        ));
    }
    __return.write(std::mem::replace(&mut string, vec![0]));
    return;
}
pub unsafe fn __cpp2rust_init_globals() {}
