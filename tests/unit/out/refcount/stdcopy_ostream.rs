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
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_ostream_iterator_char__char__std_char_traits_char__ {
    #[offset(0)]
    #[byte_size(8)]
    stream_: Ptr<Stream>,
    #[offset(8)]
    #[byte_size(8)]
    delimiter_: Ptr<i8>,
}
impl std_ostream_iterator_char__char__std_char_traits_char__ {
    pub fn constructor_1(this: Ptr<Self>, stream: LvalueRef<Stream>) {
        let stream = stream.as_pointer();
        field!(this, stream_).write((stream).clone());
        field!(this, delimiter_).write(Ptr::<i8>::null());
    }
    pub fn operator_assign_3(
        this: LvalueRef<Self>,
        value: LvalueRef<Const<i8>>,
    ) -> LvalueRef<std_ostream_iterator_char__char__std_char_traits_char__> {
        let this = this.as_pointer();
        let value = value.const_cast();
        {
            let mut __tmp_0 = { (value.read()) };
            this.with(|__s| __s.stream_.clone())
                .with_mut(|__v: &mut Stream| __v.put((__tmp_0)));
        };
        if !((this.with(|__s| __s.delimiter_.clone())).is_null()) {
            {
                let mut __tmp_1 = { this.with(|__s| __s.delimiter_.clone()) };
                let __bytes = (__tmp_1).to_c_u8_bytes();
                this.with(|__s| __s.stream_.clone())
                    .with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
            };
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_deref(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_ostream_iterator_char__char__std_char_traits_char__> {
        let this = this.as_pointer();
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_inc_5(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_ostream_iterator_char__char__std_char_traits_char__> {
        let this = this.as_pointer();
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits for std_ostream_iterator_char__char__std_char_traits_char__ {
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
    let str: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"Hello, world!\n")).to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_str = DestroyGuard::new(&str);
    let file: Value<Box<[i8]>> = Rc::new(RefCell::new(i8::array_from_literal(
        b"test_stdcopy_ostream\xc3\xa9.txt\0",
    )));
    {
        let ofs: Value<Stream> =
            Rc::new(RefCell::new((file.decay()).with_c_bytes(|__path| {
                Stream::from_file(__path, (Stream::BINARY) | Stream::OUT)
            })));
        let _dtor_ofs = DestroyGuard::new(&ofs);
        {
            temporary!(__tmp_2: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_3: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            ({
                temporary!(
                    __tmp_2 = Rc::new(RefCell::new(RandomAccessIterator::Vec((str.decay()))))
                );
                temporary!(
                    __tmp_3 = Rc::new(RefCell::new(RandomAccessIterator::Vec(
                        (str.decay()).to_last()
                    )))
                );
                copy_0(
                    ParameterObject::bind(__tmp_2.as_pointer()),
                    ParameterObject::bind(__tmp_3.as_pointer()),
                    {
                        let __v: Value<std_ostream_iterator_char__char__std_char_traits_char__> =
                            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        std_ostream_iterator_char__char__std_char_traits_char__::constructor_1(
                            __v.as_pointer(),
                            LvalueRef::bind(ofs.as_pointer()),
                        );
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    },
                )
            })
        };
        {
            (*ofs.borrow_mut()).put((42));
        };
    }
    let mut f: Ptr<CFile> = match CFile::open(
        &(file.decay()).to_c_u8_bytes(),
        &(Ptr::<i8>::from_string_literal(b"rb")).to_c_u8_bytes(),
    ) {
        Some(__f) => Ptr::alloc(__f),
        None => Ptr::null(),
    };
    let buf: Value<Box<[i8]>> = Rc::new(RefCell::new(Box::<[_]>::from([0_i8; 32])));
    let mut n: usize = libcc2rs::c_fread(
        ((buf.decay()).to_any()),
        (1_usize),
        (::std::mem::size_of::<[i8; 32]>()),
        ((f).clone()),
    );
    libcc2rs::c_fclose(((f).clone()));
    assert!((n == 16_usize));
    assert!(
        ({
            (((*buf.borrow())[(14) as usize] as i32) == (('4' as i8) as i32))
                && (((*buf.borrow())[(15) as usize] as i32) == (('2' as i8) as i32))
        })
    );
    match (file.decay()).with_c_bytes(|__path| nix::unistd::unlink(__path)) {
        Ok(()) => 0,
        Err(__e) => {
            libcc2rs::cpp2rust_errno().write(__e as i32);
            -1
        }
    };
    return 0;
}
pub fn copy_0(
    first: ParameterObject<RandomAccessIterator<i8>>,
    last: ParameterObject<RandomAccessIterator<i8>>,
    out: std_ostream_iterator_char__char__std_char_traits_char__,
) -> std_ostream_iterator_char__char__std_char_traits_char__ {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let out: Value<std_ostream_iterator_char__char__std_char_traits_char__> =
        Rc::new(RefCell::new(out));
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            std_ostream_iterator_char__char__std_char_traits_char__::operator_assign_3(
                LvalueRef::bind(
                    ({
                        std_ostream_iterator_char__char__std_char_traits_char__::operator_deref(
                            LvalueRef::bind(out.as_pointer()),
                        )
                    })
                    .as_pointer(),
                ),
                LvalueRef::bind(
                    (Indirection::indirection(((first).clone()).bind_lvalue_const())).as_pointer(),
                ),
            );
            std_ostream_iterator_char__char__std_char_traits_char__::operator_inc_5(
                LvalueRef::bind(out.as_pointer()),
            );
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    return (*out.borrow()).clone();
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {}
