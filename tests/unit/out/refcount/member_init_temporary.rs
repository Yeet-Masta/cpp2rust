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
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct X___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___ {
    #[offset(0)]
    #[byte_size(24)]
    pub v: CxxVector<i32>,
    #[offset(24)]
    pub n: i64,
}
impl X___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___ {
    pub fn constructor_1(
        this: Ptr<Self>,
        a: ParameterObject<RandomAccessIterator<i8>>,
        b: ParameterObject<RandomAccessIterator<i8>>,
    ) {
        let a = a.as_pointer();
        let b = b.as_pointer();
        CxxVector::construct((field_ptr!(this, v)), ((3_usize),));
        {
            temporary!(__tmp_0: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_1: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            field!(this, n).write(
                (({
                    temporary!(
                        __tmp_0,
                        Constructor::construct(
                            (__tmp_0.as_pointer()),
                            (((a).clone()).bind_lvalue_const(),)
                        )
                    );
                    temporary!(
                        __tmp_1,
                        Constructor::construct(
                            (__tmp_1.as_pointer()),
                            (((b).clone()).bind_lvalue_const(),)
                        )
                    );
                    distance_0(
                        ParameterObject::bind(__tmp_0.as_pointer()),
                        ParameterObject::bind(__tmp_1.as_pointer()),
                    )
                }) as i64),
            );
        }
    }
    pub fn constructor_4(
        this: Ptr<Self>,
        _a0: RvalueRef<X___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___>,
    ) {
        let _a0 = _a0.as_pointer();
        CxxVector::construct((field_ptr!(this, v)), ((field_ptr!(_a0, v)).bind_rvalue(),));
        field!(this, n).write({ (*_a0.upgrade().deref()).n });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct X_const_char_ptr_ {
    #[offset(0)]
    #[byte_size(24)]
    pub v: CxxVector<i32>,
    #[offset(24)]
    pub n: i64,
}
impl X_const_char_ptr_ {
    pub fn constructor_1(this: Ptr<Self>, mut a: Ptr<i8>, mut b: Ptr<i8>) {
        CxxVector::construct((field_ptr!(this, v)), ((3_usize),));
        field!(this, n).write((({ distance_1((a).clone(), (b).clone()) }) as i64));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<X_const_char_ptr_>) {
        let _a0 = _a0.as_pointer();
        CxxVector::construct((field_ptr!(this, v)), ((field_ptr!(_a0, v)).bind_rvalue(),));
        field!(this, n).write({ (*_a0.upgrade().deref()).n });
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let s: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"abc")).to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_s = DestroyGuard::new(&s);
    object!(
        x,
        (X___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___),
        |x| {
            temporary!(__tmp_2: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_3: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            X___gnu_cxx___normal_iterator_const_char_ptr__std_basic_string_char___::constructor_1(
                x.clone(),
                ParameterObject::bind(temporary!(
                    __tmp_2,
                    Constructor::construct(
                        (__tmp_2.as_pointer()),
                        (
                            ((Rc::new(RefCell::new(RandomAccessIterator::Vec((s.decay())))))
                                .as_pointer())
                            .bind_lvalue_const(),
                        )
                    )
                )),
                ParameterObject::bind(temporary!(
                    __tmp_3,
                    Constructor::construct(
                        (__tmp_3.as_pointer()),
                        (((Rc::new(RefCell::new(RandomAccessIterator::Vec(
                            (s.decay()).to_last()
                        ))))
                        .as_pointer())
                        .bind_lvalue_const(),)
                    )
                )),
            )
        }
    );
    printf!(b"%ld\n", { (*x.borrow()).n });
    object!(
        y,
        X_const_char_ptr_::constructor_1((s.decay()), (s.decay()).offset((2) as isize))
    );
    printf!(b"%ld\n", { (*y.borrow()).n });
    0
}
pub fn distance_between_2(
    first: ParameterObject<RandomAccessIterator<i8>>,
    last: ParameterObject<RandomAccessIterator<i8>>,
    _a2: RandomAccessIteratorTag,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let _a2: Value<RandomAccessIteratorTag> = Rc::new(RefCell::new(_a2));
    return {
        let __r: Value<isize> = Rc::new(RefCell::new(0));
        Subtraction::subtraction(
            __r.as_pointer(),
            ((last).clone()).bind_lvalue_const(),
            ((first).clone()).bind_lvalue_const(),
        );
        __r.as_pointer().read()
    };
}
pub fn distance_between_3(
    mut first: Ptr<i8>,
    mut last: Ptr<i8>,
    _a2: RandomAccessIteratorTag,
) -> isize {
    let _a2: Value<RandomAccessIteratorTag> = Rc::new(RefCell::new(_a2));
    return ((last - first) as i64 as isize);
}
pub fn distance_0(
    first: ParameterObject<RandomAccessIterator<i8>>,
    last: ParameterObject<RandomAccessIterator<i8>>,
) -> isize {
    let first = first.as_pointer();
    let last = last.as_pointer();
    {
        temporary!(__tmp_4: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_5: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        return ({
            temporary!(
                __tmp_4,
                Constructor::construct(
                    (__tmp_4.as_pointer()),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_5,
                Constructor::construct(
                    (__tmp_5.as_pointer()),
                    (((last).clone()).bind_lvalue_const(),)
                )
            );
            distance_between_2(
                ParameterObject::bind(__tmp_4.as_pointer()),
                ParameterObject::bind(__tmp_5.as_pointer()),
                RandomAccessIteratorTag,
            )
        });
    };
}
pub fn distance_1(mut first: Ptr<i8>, mut last: Ptr<i8>) -> isize {
    return ({ distance_between_3(first, last, RandomAccessIteratorTag) });
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {}
