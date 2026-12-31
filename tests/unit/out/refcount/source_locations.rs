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
#[byte_size(24)]
struct std_source_location___impl {
    #[offset(0)]
    #[byte_size(8)]
    pub _M_file_name: Ptr<i8>,
    #[offset(8)]
    #[byte_size(8)]
    pub _M_function_name: Ptr<i8>,
    #[offset(16)]
    pub _M_line: u32,
    #[offset(20)]
    pub _M_column: u32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(24)]
pub struct std_source_location {
    #[offset(0)]
    #[byte_size(24)]
    location_: std_source_location___impl,
}
impl std_source_location {
    pub fn current(mut location: Ptr<std_source_location___impl>) -> std_source_location {
        object!(result, std_source_location::constructor_1());
        (*result.borrow_mut()).location_ = {
            (*location
                .reinterpret_cast::<std_source_location___impl>()
                .upgrade()
                .deref())
            .clone()
        };
        return (*result.borrow()).clone();
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, location_).write(std_source_location___impl {
            _M_file_name: Ptr::<i8>::from_string_literal(b""),
            _M_function_name: Ptr::<i8>::from_string_literal(b""),
            _M_line: 0_u32,
            _M_column: 0_u32,
        });
    }
    pub fn line(this: LvalueRef<Const<Self>>) -> u32 {
        let this = this.const_cast();
        return this.with(|__s| __s.location_._M_line);
    }
    pub fn column(this: LvalueRef<Const<Self>>) -> u32 {
        let this = this.const_cast();
        return this.with(|__s| __s.location_._M_column);
    }
    pub fn file_name(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return this.with(|__s| __s.location_._M_file_name.clone());
    }
    pub fn function_name(this: LvalueRef<Const<Self>>) -> Ptr<i8> {
        let this = this.const_cast();
        return this.with(|__s| __s.location_._M_function_name.clone());
    }
}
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
#[byte_size(56)]
pub struct Entry_ {
    #[offset(0)]
    #[byte_size(32)]
    pub text: Vec<i8>,
    #[offset(32)]
    #[byte_size(24)]
    pub where_: std_source_location,
}
impl Entry_ {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Entry_>) {
        let _a0 = _a0.as_pointer();
        field!(this, text).write(field!(_a0, text).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, text)));
            }
        });
        field!(this, where_).write({ (*_a0.upgrade().deref()).where_.clone() });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, text).write(vec![0]);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, text)));
            }
        });
        std_source_location::constructor_1(field_ptr!(this, where_));
    }
}
libcc2rs::shared_static!(
    pub static entries_0: Value<CxxVector<Entry_>> = {
        let __static: Value<CxxVector<Entry_>> = Rc::new(RefCell::new({
            let __v: Value<CxxVector<Entry_>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            CxxVector::construct((__v.as_pointer()), ());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                entries_0.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
pub fn note_1(v: LvalueRef<Const<i32>>, mut l: std_source_location) {
    let v = v.const_cast();
    {
        temporary!(__tmp_0: Value<Entry_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back(
            (entries_0.with(|v| v.as_pointer())).bind_lvalue(),
            (temporary!(
                __tmp_0 = Rc::new(RefCell::new(Entry_ {
                    text: (v.read())
                        .format_into(&mut std::fmt::NumBuffer::new())
                        .bytes()
                        .map(|__b| __b as i8)
                        .chain([0])
                        .collect::<Vec<_>>(),
                    where_: (l).clone(),
                }))
            ))
            .bind_rvalue(),
        )
    };
}
pub fn note_2(v: LvalueRef<Const<f64>>, mut l: std_source_location) {
    let v = v.const_cast();
    {
        temporary!(__tmp_1: Value<Entry_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        CxxVector::push_back(
            (entries_0.with(|v| v.as_pointer())).bind_lvalue(),
            (temporary!(
                __tmp_1 = Rc::new(RefCell::new(Entry_ {
                    text: libcc2rs::format_c(b"%f", &[VaArg::Double((v.read()) as f64)])
                        .into_iter()
                        .map(|__b| __b as i8)
                        .chain([0])
                        .collect::<Vec<_>>(),
                    where_: (l).clone(),
                }))
            ))
            .bind_rvalue(),
        )
    };
}
pub fn line_of_3(mut l: i32) -> i32 {
    return l;
}
pub fn caller_4(mut f: Ptr<i8>) -> Ptr<i8> {
    return f;
}
pub fn file_5(mut f: Ptr<i8>) -> Ptr<i8> {
    let mut s: Ptr<i8> = {
        let __t = (('/' as i8) as i32) as i8;
        match (f)
            .to_c_string_iterator()
            .enumerate()
            .filter(|__e| __e.1 == __t)
            .last()
        {
            Some((__i, _)) => (f).offset(__i),
            None => {
                if __t == 0 {
                    (f).offset((f).to_c_string_iterator().count())
                } else {
                    Ptr::null()
                }
            }
        }
    };
    return if !(s).is_null() {
        s.offset((1) as isize)
    } else {
        f
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(32)]
pub struct Tracked {
    #[offset(0)]
    pub line: i32,
    #[offset(8)]
    #[byte_size(24)]
    pub at: std_source_location,
}
impl Tracked {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, line).write((29_u32 as i32));
        {
            temporary!(__tmp_2: Value<std_source_location___impl > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            field!(this, at).write(
                ({
                    std_source_location::current(
                        (temporary!(
                            __tmp_2 = Rc::new(RefCell::new(std_source_location___impl {
                                _M_file_name: Ptr::<i8>::from_string_literal(
                                    b"source_locations.cpp"
                                ),
                                _M_function_name: Ptr::<i8>::from_string_literal(
                                    b"Tracked::Tracked()"
                                ),
                                _M_line: 29_u32,
                                _M_column: 3_u32,
                            }))
                        )),
                    )
                }),
            );
        }
    }
    pub fn constructor_2(this: Ptr<Self>, mut _a0: i32) {
        field!(this, line).write(-1_i32);
        {
            temporary!(__tmp_3: Value<std_source_location___impl > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            field!(this, at).write(
                ({
                    std_source_location::current(
                        (temporary!(
                            __tmp_3 = Rc::new(RefCell::new(std_source_location___impl {
                                _M_file_name: Ptr::<i8>::from_string_literal(
                                    b"source_locations.cpp"
                                ),
                                _M_function_name: Ptr::<i8>::from_string_literal(
                                    b"Tracked::Tracked(int)"
                                ),
                                _M_line: 30_u32,
                                _M_column: 3_u32,
                            }))
                        )),
                    )
                }),
            );
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct Agg {
    #[offset(0)]
    pub v: i32,
    #[offset(4)]
    pub line: i32,
}
impl Agg {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Agg {
    fn default() -> Self {
        {
            Agg {
                v: 0_i32,
                line: (32_u32 as i32),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(56)]
pub struct Error {
    #[offset(0)]
    #[byte_size(32)]
    m_: Vec<i8>,
    #[offset(32)]
    #[byte_size(24)]
    l_: std_source_location,
}
impl Error {
    pub fn constructor_1(this: Ptr<Self>, m: ParameterObject<Vec<i8>>, mut l: std_source_location) {
        let m = m.as_pointer();
        field!(this, m_).write(m.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, m_)));
            }
        });
        field!(this, l_).write((l).clone());
    }
    pub fn print(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        printf!(
            b"%s at %u:%u\n",
            (field_ref!(this, m_).decay()),
            ({ std_source_location::line(LvalueRef::bind(field_ptr!(this, l_)),) }),
            ({ std_source_location::column(LvalueRef::bind(field_ptr!(this, l_)),) })
        );
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<Error>) {
        let _a0 = _a0.as_pointer();
        field!(this, m_).write(field!(_a0, m_).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, m_)));
            }
        });
        field!(this, l_).write({ (*_a0.upgrade().deref()).l_.clone() });
    }
}
pub fn fails_6() {
    ::libcc2rs::throw(
        {
            let __p = Ptr::alloc(<Error as ZeroInitialization>::zero_init());
            {
                temporary!(__tmp_4: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_5: Value<std_source_location___impl > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                Error::constructor_1(
                    __p.clone(),
                    ParameterObject::bind(temporary!(
                        __tmp_4 = Rc::new(RefCell::new({
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"bad")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        }))
                    )),
                    ({
                        std_source_location::current(
                            (temporary!(
                                __tmp_5 = Rc::new(RefCell::new(std_source_location___impl {
                                    _M_file_name: Ptr::<i8>::from_string_literal(
                                        b"source_locations.cpp"
                                    ),
                                    _M_function_name: Ptr::<i8>::from_string_literal(
                                        b"void fails()"
                                    ),
                                    _M_line: 50_u32,
                                    _M_column: 29_u32,
                                }))
                            )),
                        )
                    }),
                )
            };
            __p
        },
        "Error",
        [("5Error", |__p| Box::new(__p))],
    );
}
libcc2rs::shared_static!(
    pub static global_7: Value<std_source_location> = {
        temporary!(__tmp_6: Value<std_source_location___impl > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Rc::new(RefCell::new(
            ({
                std_source_location::current(
                    (temporary!(
                        __tmp_6 = Rc::new(RefCell::new(std_source_location___impl {
                            _M_file_name: Ptr::<i8>::from_string_literal(b"source_locations.cpp"),
                            _M_function_name: Ptr::<i8>::from_string_literal(b""),
                            _M_line: 51_u32,
                            _M_column: 38_u32,
                        }))
                    )),
                )
            }),
        ))
    };
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        temporary!(__tmp_7: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_8: Value<std_source_location___impl > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_7 = Rc::new(RefCell::new(1)));
            note_1(
                LvalueRef::bind(__tmp_7.as_pointer()),
                ({
                    std_source_location::current(
                        (temporary!(
                            __tmp_8 = Rc::new(RefCell::new(std_source_location___impl {
                                _M_file_name: Ptr::<i8>::from_string_literal(
                                    b"source_locations.cpp"
                                ),
                                _M_function_name: Ptr::<i8>::from_string_literal(b"int main()"),
                                _M_line: 53_u32,
                                _M_column: 3_u32,
                            }))
                        )),
                    )
                }),
            )
        })
    };
    {
        let mut i: i32 = 0;
        'loop_: while (i < 2) {
            'for_body: {
                {
                    temporary!(__tmp_9: Value<f64 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    temporary!(__tmp_10: Value<std_source_location___impl > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    ({
                        temporary!(__tmp_9 = Rc::new(RefCell::new(((i as f64) * 2.5_f64))));
                        note_2(
                            LvalueRef::bind(__tmp_9.as_pointer()),
                            ({
                                std_source_location::current(
                                    (temporary!(
                                        __tmp_10 =
                                            Rc::new(RefCell::new(std_source_location___impl {
                                                _M_file_name: Ptr::<i8>::from_string_literal(
                                                    b"source_locations.cpp"
                                                ),
                                                _M_function_name: Ptr::<i8>::from_string_literal(
                                                    b"int main()"
                                                ),
                                                _M_line: 55_u32,
                                                _M_column: 5_u32,
                                            }))
                                    )),
                                )
                            }),
                        )
                    })
                };
            }
            i.prefix_inc();
        }
    }
    {
        let __begin1: Value<RandomAccessIterator<Entry_>> = Rc::new(RefCell::new(
            (*entries_0.with(Value::clone).borrow()).begin(),
        ));
        let __end1: Value<RandomAccessIterator<Entry_>> =
            Rc::new(RefCell::new((*entries_0.with(Value::clone).borrow()).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let e: Ptr<Entry_> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            printf!(
                b"%s %u\n",
                (field_ref!(e, text).decay()),
                ({ std_source_location::line(LvalueRef::bind(field_ptr!(e, where_)),) })
            );
        }
    }
    printf!(
        b"%d %d %s %s\n",
        ({ line_of_3((58_u32 as i32),) }),
        ({ line_of_3(3,) }),
        ({ caller_4(Ptr::<i8>::from_string_literal(b"main"),) }),
        ({ file_5(Ptr::<i8>::from_string_literal(b"source_locations.cpp"),) })
    );
    printf!(b"%d\n", 59_u32);
    object!(t, Tracked::constructor_1());
    object!(u, Tracked::constructor_2(1));
    printf!(
        b"%d %u %d %u\n",
        { (*t.borrow()).line },
        ({ std_source_location::line(LvalueRef::bind(field_ptr!(t.as_pointer(), at)),) }),
        { (*u.borrow()).line },
        ({ std_source_location::line(LvalueRef::bind(field_ptr!(u.as_pointer(), at)),) })
    );
    let mut a: Agg = Agg {
        v: 1,
        line: (63_u32 as i32),
    };
    printf!(b"%d\n", a.line);
    match ::libcc2rs::catch::<()>(&["5Error"], || {
        ({ fails_6() });
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<Error>>("5Error") {
                let e: Ptr<Error> = (__thrown).clone();
                ({ Error::print(LvalueRef::bind((e).clone())) });
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    object!(none, std_source_location::constructor_1());
    printf!(
        b"[%s] [%s] %u\n",
        ({ std_source_location::file_name(LvalueRef::bind(none.as_pointer()),) }),
        ({ std_source_location::function_name(LvalueRef::bind(none.as_pointer()),) }),
        ({ std_source_location::line(LvalueRef::bind(none.as_pointer()),) })
    );
    let c: Value<std_source_location> = {
        temporary!(__tmp_11: Value<std_source_location___impl > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Rc::new(RefCell::new(
            ({
                std_source_location::current(
                    (temporary!(
                        __tmp_11 = Rc::new(RefCell::new(std_source_location___impl {
                            _M_file_name: Ptr::<i8>::from_string_literal(b"source_locations.cpp"),
                            _M_function_name: Ptr::<i8>::from_string_literal(b"int main()"),
                            _M_line: 73_u32,
                            _M_column: 22_u32,
                        }))
                    )),
                )
            }),
        ))
    };
    const _: () = assert!(true, "c.line() > 10");;
    printf!(
        b"%u %u\n",
        ({ std_source_location::line(LvalueRef::bind(c.as_pointer()),) }),
        ({ std_source_location::line(LvalueRef::bind(global_7.with(|v| v.as_pointer())),) })
    );
    let copy: Value<std_source_location> = Rc::new(RefCell::new((*c.borrow()).clone()));
    (*copy.borrow_mut()) = (*none.borrow()).clone();
    printf!(
        b"%u\n",
        ({ std_source_location::line(LvalueRef::bind(copy.as_pointer()),) })
    );
    let l: Value<FnPtr<fn(std_source_location) -> u32>> =
        Rc::new(RefCell::new(FnPtr::<fn(std_source_location) -> u32>::new(
            |s: std_source_location| -> u32 {
                {
                    let s: Value<std_source_location> = Rc::new(RefCell::new(s));
                    return ({ std_source_location::line(LvalueRef::bind(s.as_pointer())) });
                }
            },
        )));
    {
        temporary!(__tmp_12: Value<std_source_location___impl > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%u\n",
            (({
                (*l.borrow()).call(
                    ({
                        std_source_location::current(
                            (temporary!(
                                __tmp_12 = Rc::new(RefCell::new(std_source_location___impl {
                                    _M_file_name: Ptr::<i8>::from_string_literal(
                                        b"source_locations.cpp"
                                    ),
                                    _M_function_name: Ptr::<i8>::from_string_literal(b"int main()"),
                                    _M_line: 82_u32,
                                    _M_column: 29_u32,
                                }))
                            )),
                        )
                    }),
                )
            }) as u32)
        )
    };
    0
}
impl Constructor<(RvalueRef<Self>,)> for Entry_ {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        Entry_::constructor_3(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {
    let _ = entries_0.with(|_| ());
    let _ = global_7.with(|_| ());
}
