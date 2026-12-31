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
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(24)]
pub struct Vec_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    #[offset(0)]
    #[byte_size(8)]
    d_: Ptr<Vec<i8>>,
    #[offset(8)]
    n_: usize,
    #[offset(16)]
    c_: usize,
}
impl Vec_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    fn grow(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        let mut c: usize = if (this.with(|__s| __s.c_) != 0) {
            (this.with(|__s| __s.c_)).wrapping_mul(2_usize)
        } else {
            2_usize
        };
        let mut d: Ptr<Vec<i8>> =
            libcc2rs::c_malloc(((c as u64).wrapping_mul((32usize as u64)) as usize))
                .reinterpret_cast::<Vec<i8>>();
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < this.with(|__s| __s.n_)) {
                'for_body: {
                    {
                        let __p = ((d.offset((i) as isize)).to_any()).reinterpret_cast::<Vec<i8>>();
                        (__p.clone()).write(
                            elem!(this.with(|__s| __s.d_.clone()), i)
                                .with_mut(|__v: &mut Vec<i8>| __v.take_chars()),
                        );
                        __p
                    };
                    Destructible::destroy(ReferenceBinding::bind_lvalue(
                        this.with(|__s| __s.d_.clone()).offset((i) as isize),
                    ));
                }
                i.prefix_inc();
            }
        }
        libcc2rs::c_free(((this.with(|__s| __s.d_.clone())).to_any()));
        field!(this, d_).write((d).clone());
        field!(this, c_).write(c);
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn pop(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        Destructible::destroy(ReferenceBinding::bind_lvalue(
            this.with(|__s| __s.d_.clone())
                .offset((field!(this, n_).with_mut(|__v| __v.prefix_dec().clone())) as isize),
        ));
    }
    pub fn operator_index(this: LvalueRef<Self>, mut i: usize) -> LvalueRef<Vec<i8>> {
        let this = this.as_pointer();
        return LvalueRef::bind(this.with(|__s| __s.d_.clone()).offset((i) as isize));
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return this.with(|__s| __s.n_);
    }
    pub fn begin(this: LvalueRef<Self>) -> Ptr<Vec<i8>> {
        let this = this.as_pointer();
        return this.with(|__s| __s.d_.clone());
    }
    pub fn end(this: LvalueRef<Self>) -> Ptr<Vec<i8>> {
        let this = this.as_pointer();
        return this
            .with(|__s| __s.d_.clone())
            .offset((this.with(|__s| __s.n_)) as isize);
    }
    pub fn emplace_4_class_std_basic_string_char__ref(
        this: LvalueRef<Self>,
        a: LvalueRef<Vec<i8>>,
    ) -> LvalueRef<Vec<i8>> {
        let this = this.as_pointer();
        let a = a.as_pointer();
        if (this.with(|__s| __s.n_) == this.with(|__s| __s.c_)) {
            ({
                Vec_std_basic_string_char__std_char_traits_char___std_allocator_char___::grow(
                    LvalueRef::bind(this.clone()),
                )
            });
        }
        let mut p: Ptr<Vec<i8>> = {
            let __p = ((this
                .with(|__s| __s.d_.clone())
                .offset((this.with(|__s| __s.n_)) as isize))
            .to_any())
            .reinterpret_cast::<Vec<i8>>();
            (__p.clone()).write({ (*a.upgrade().deref()).clone() });
            __p
        };
        field!(this, n_).with_mut(|__v| {
            __v.prefix_inc();
        });
        return LvalueRef::bind(p);
    }
    pub fn emplace_4_class_std_basic_string_char_(
        this: LvalueRef<Self>,
        a: RvalueRef<Vec<i8>>,
    ) -> LvalueRef<Vec<i8>> {
        let this = this.as_pointer();
        let a = a.as_pointer();
        if (this.with(|__s| __s.n_) == this.with(|__s| __s.c_)) {
            ({
                Vec_std_basic_string_char__std_char_traits_char___std_allocator_char___::grow(
                    LvalueRef::bind(this.clone()),
                )
            });
        }
        let mut p: Ptr<Vec<i8>> = {
            let __p = ((this
                .with(|__s| __s.d_.clone())
                .offset((this.with(|__s| __s.n_)) as isize))
            .to_any())
            .reinterpret_cast::<Vec<i8>>();
            (__p.clone()).write(a.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
            __p
        };
        field!(this, n_).with_mut(|__v| {
            __v.prefix_inc();
        });
        return LvalueRef::bind(p);
    }
    pub fn emplace_4_const_char__ref_arr3arr(
        this: LvalueRef<Self>,
        a: Ptr<i8>,
    ) -> LvalueRef<Vec<i8>> {
        let this = this.as_pointer();
        if (this.with(|__s| __s.n_) == this.with(|__s| __s.c_)) {
            ({
                Vec_std_basic_string_char__std_char_traits_char___std_allocator_char___::grow(
                    LvalueRef::bind(this.clone()),
                )
            });
        }
        let mut p: Ptr<Vec<i8>> = {
            let __p = ((this
                .with(|__s| __s.d_.clone())
                .offset((this.with(|__s| __s.n_)) as isize))
            .to_any())
            .reinterpret_cast::<Vec<i8>>();
            (__p.clone()).write({
                let mut __bytes = (a).to_c_bytes();
                __bytes.push(0);
                __bytes
            });
            __p
        };
        field!(this, n_).with_mut(|__v| {
            __v.prefix_inc();
        });
        return LvalueRef::bind(p);
    }
}
impl Destructible for Vec_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let mut i: usize = this.with(|__s| __s.n_);
            'loop_: while (i.postfix_dec() > 0_usize) {
                Destructible::destroy(ReferenceBinding::bind_lvalue(
                    this.with(|__s| __s.d_.clone()).offset((i) as isize),
                ));
            }
        }
        libcc2rs::c_free(((this.with(|__s| __s.d_.clone())).to_any()));
    }
}
impl Default for Vec_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
    fn default() -> Self {
        {
            Vec_std_basic_string_char__std_char_traits_char___std_allocator_char___ {
                d_: Ptr::<Vec<i8>>::null(),
                n_: 0_usize,
                c_: 0_usize,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(24)]
pub struct Vec_Rec_ {
    #[offset(0)]
    #[byte_size(8)]
    d_: Ptr<Rec>,
    #[offset(8)]
    n_: usize,
    #[offset(16)]
    c_: usize,
}
impl Vec_Rec_ {
    fn grow(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        let mut c: usize = if (this.with(|__s| __s.c_) != 0) {
            (this.with(|__s| __s.c_)).wrapping_mul(2_usize)
        } else {
            2_usize
        };
        let mut d: Ptr<Rec> =
            libcc2rs::c_malloc(((c as u64).wrapping_mul((64usize as u64)) as usize))
                .reinterpret_cast::<Rec>();
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < this.with(|__s| __s.n_)) {
                'for_body: {
                    {
                        let __p = ((d.offset((i) as isize)).to_any()).reinterpret_cast::<Rec>();
                        Rec::constructor_2(
                            __p.clone(),
                            RvalueRef::bind(this.with(|__s| __s.d_.clone()).offset((i) as isize)),
                        );
                        __p
                    };
                    ({
                        <Rec as Destructible>::destroy(LvalueRef::bind(
                            this.with(|__s| __s.d_.clone()).offset((i) as isize),
                        ))
                    });
                }
                i.prefix_inc();
            }
        }
        libcc2rs::c_free(((this.with(|__s| __s.d_.clone())).to_any()));
        field!(this, d_).write((d).clone());
        field!(this, c_).write(c);
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn operator_index(this: LvalueRef<Self>, mut i: usize) -> LvalueRef<Rec> {
        let this = this.as_pointer();
        return LvalueRef::bind(this.with(|__s| __s.d_.clone()).offset((i) as isize));
    }
    pub fn begin(this: LvalueRef<Self>) -> Ptr<Rec> {
        let this = this.as_pointer();
        return this.with(|__s| __s.d_.clone());
    }
    pub fn end(this: LvalueRef<Self>) -> Ptr<Rec> {
        let this = this.as_pointer();
        return this
            .with(|__s| __s.d_.clone())
            .offset((this.with(|__s| __s.n_)) as isize);
    }
    pub fn emplace_4_int_const_char__ref_arr4arr(
        this: LvalueRef<Self>,
        a_0: RvalueRef<i32>,
        a_1: Ptr<i8>,
    ) -> LvalueRef<Rec> {
        let this = this.as_pointer();
        let a_0 = a_0.as_pointer();
        if (this.with(|__s| __s.n_) == this.with(|__s| __s.c_)) {
            ({ Vec_Rec_::grow(LvalueRef::bind(this.clone())) });
        }
        let mut p: Ptr<Rec> = {
            let __p = ((this
                .with(|__s| __s.d_.clone())
                .offset((this.with(|__s| __s.n_)) as isize))
            .to_any())
            .reinterpret_cast::<Rec>();
            {
                temporary!(__tmp_0: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                Rec::constructor_1(
                    __p.clone(),
                    (a_0.read()),
                    ParameterObject::bind(temporary!(
                        __tmp_0 = Rc::new(RefCell::new({
                            let mut __bytes = (a_1).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        }))
                    )),
                )
            };
            __p
        };
        field!(this, n_).with_mut(|__v| {
            __v.prefix_inc();
        });
        return LvalueRef::bind(p);
    }
    pub fn emplace_4_int_const_char__ref_arr6arr(
        this: LvalueRef<Self>,
        a_0: RvalueRef<i32>,
        a_1: Ptr<i8>,
    ) -> LvalueRef<Rec> {
        let this = this.as_pointer();
        let a_0 = a_0.as_pointer();
        if (this.with(|__s| __s.n_) == this.with(|__s| __s.c_)) {
            ({ Vec_Rec_::grow(LvalueRef::bind(this.clone())) });
        }
        let mut p: Ptr<Rec> = {
            let __p = ((this
                .with(|__s| __s.d_.clone())
                .offset((this.with(|__s| __s.n_)) as isize))
            .to_any())
            .reinterpret_cast::<Rec>();
            {
                temporary!(__tmp_1: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                Rec::constructor_1(
                    __p.clone(),
                    (a_0.read()),
                    ParameterObject::bind(temporary!(
                        __tmp_1 = Rc::new(RefCell::new({
                            let mut __bytes = (a_1).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        }))
                    )),
                )
            };
            __p
        };
        field!(this, n_).with_mut(|__v| {
            __v.prefix_inc();
        });
        return LvalueRef::bind(p);
    }
}
impl Destructible for Vec_Rec_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let mut i: usize = this.with(|__s| __s.n_);
            'loop_: while (i.postfix_dec() > 0_usize) {
                ({
                    <Rec as Destructible>::destroy(LvalueRef::bind(
                        this.with(|__s| __s.d_.clone()).offset((i) as isize),
                    ))
                });
            }
        }
        libcc2rs::c_free(((this.with(|__s| __s.d_.clone())).to_any()));
    }
}
impl Default for Vec_Rec_ {
    fn default() -> Self {
        {
            Vec_Rec_ {
                d_: Ptr::<Rec>::null(),
                n_: 0_usize,
                c_: 0_usize,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(64)]
pub struct Rec {
    #[offset(0)]
    pub id: i32,
    #[offset(8)]
    #[byte_size(32)]
    pub name: Vec<i8>,
    #[offset(40)]
    #[byte_size(24)]
    pub tags: Vec_std_basic_string_char__std_char_traits_char___std_allocator_char___,
}
impl Rec {
    pub fn constructor_1(this: Ptr<Self>, mut i: i32, n: ParameterObject<Vec<i8>>) {
        let n = n.as_pointer();
        field!(this, id).write(i);
        field!(this, name).write(n.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        field!(this, tags).write(
            <Vec_std_basic_string_char__std_char_traits_char___std_allocator_char___>::default(),
        );
    }
    pub fn constructor_2(this: Ptr<Self>, o: RvalueRef<Rec>) {
        let o = o.as_pointer();
        field!(this, id).write(o.with(|__s| __s.id));
        field!(this, name).write(field!(o, name).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        field!(this, tags).write(
            <Vec_std_basic_string_char__std_char_traits_char___std_allocator_char___>::default(),
        );
        {
            let __begin1: Value<Ptr<Vec<i8>>> = Rc::new(RefCell::new(
                ({
                    Vec_std_basic_string_char__std_char_traits_char___std_allocator_char___::begin(
                        LvalueRef::bind(field_ptr!(o, tags)),
                    )
                }),
            ));
            let __end1: Value<Ptr<Vec<i8>>> = Rc::new(RefCell::new(
                ({
                    Vec_std_basic_string_char__std_char_traits_char___std_allocator_char___::end(
                        LvalueRef::bind(field_ptr!(o, tags)),
                    )
                }),
            ));
            'loop_: for _ in Iterator::new(
                (__begin1.as_pointer()).bind_lvalue(),
                (__end1.as_pointer()).bind_lvalue_const(),
            ) {
                let t: Ptr<Vec<i8>> = (*__begin1.borrow()).clone();
                ({
                    Vec_std_basic_string_char__std_char_traits_char___std_allocator_char___::emplace_4_class_std_basic_string_char__ref ( LvalueRef::bind(field_ptr!(this , tags) ) , LvalueRef ::bind ( (t ).clone() ) , )
                });
            }
        }
    }
    pub fn get(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<Vec<i8>>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ref!(this, name).as_pointer());
    }
}
impl Destructible for Rec {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            {
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('~' as i8)));
                };
                {
                    let mut __tmp_2 = { this.with(|__s| __s.id) };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_2)));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                    __v.put_str(&string_bytes((&(*this.upgrade().deref()).name)))
                });
            }
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, tags)));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, name)));
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let v: Value<Vec_std_basic_string_char__std_char_traits_char___std_allocator_char___> =
        Rc::new(RefCell::new(
            <Vec_std_basic_string_char__std_char_traits_char___std_allocator_char___>::default(),
        ));
    let _dtor_v = DestroyGuard::new(&v);
    {
        let mut i: i32 = 0;
        'loop_: while (i < 5) {
            'for_body: {
                {
                    temporary!(__tmp_3: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    ({
                        temporary!(
                            __tmp_3 = Rc::new(RefCell::new(
                                vec![
                                    (((('a' as i8) as i32) + i) as i8);
                                    ((i + 1) as usize) as usize
                                ]
                                .iter()
                                .cloned()
                                .chain(std::iter::once(0))
                                .collect::<Vec<_>>()
                            ))
                        );
                        Vec_std_basic_string_char__std_char_traits_char___std_allocator_char___::emplace_4_class_std_basic_string_char_ ( LvalueRef::bind(v .as_pointer() ) , RvalueRef ::bind ( __tmp_3.as_pointer() ) , )
                    })
                };
            }
            i.prefix_inc();
        }
    }
    match (({
        Vec_std_basic_string_char__std_char_traits_char___std_allocator_char___::operator_index(
            LvalueRef::bind(v.as_pointer()),
            1_usize,
        )
    })
    .as_pointer(),)
    {
        (__tmp_4,) => {
            let __s = (Ptr::<i8>::from_string_literal(b"!")).to_c_bytes();
            __tmp_4.with_mut(|__v: &mut Vec<i8>| __v.append_chars(&__s));
        }
    };
    match (({
        Vec_std_basic_string_char__std_char_traits_char___std_allocator_char___::operator_index(
            LvalueRef::bind(v.as_pointer()),
            0_usize,
        )
    })
    .as_pointer(),)
    {
        (__tmp_5,) => {
            let __s = (Ptr::<i8>::from_string_literal(b"zero")).to_c_bytes();
            __tmp_5.with_mut(|__v: &mut Vec<i8>| __v.replace_chars(0, usize::MAX, &__s));
        }
    };
    {
        let __begin1: Value<Ptr<Vec<i8>>> = Rc::new(RefCell::new(
            ({
                Vec_std_basic_string_char__std_char_traits_char___std_allocator_char___::begin(
                    LvalueRef::bind(v.as_pointer()),
                )
            }),
        ));
        let __end1: Value<Ptr<Vec<i8>>> = Rc::new(RefCell::new(
            ({
                Vec_std_basic_string_char__std_char_traits_char___std_allocator_char___::end(
                    LvalueRef::bind(v.as_pointer()),
                )
            }),
        ));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let s: Ptr<Vec<i8>> = (*__begin1.borrow()).clone();
            {
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                        __v.put_str(&string_bytes((&(*s.upgrade().deref()))))
                    });
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
                }
            };
        }
    }
    ({
        Vec_std_basic_string_char__std_char_traits_char___std_allocator_char___::pop(
            LvalueRef::bind(v.as_pointer()),
        )
    });
    {
        match (
            {
                let mut __tmp_7 = {
                    (({
                        Vec_std_basic_string_char__std_char_traits_char___std_allocator_char___::size ( LvalueRef::bind(v .as_pointer() ) , )
                    }) as u64)
                };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_7)));
                libcc2rs::cout()
            },
            {
                ( ( (((*(( { Vec_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_index ( LvalueRef::bind(v .as_pointer() ) , 3_usize , ) } ) ).as_pointer().upgrade().deref()) ).len() - 1) ) as u64 )
            },
        ) {
            (__tmp_6, mut __tmp_8) => {
                __tmp_6.with_mut(|__v: &mut Stream| __v.put((__tmp_8)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    let r: Value<Vec_Rec_> = Rc::new(RefCell::new(<Vec_Rec_>::default()));
    let _dtor_r = DestroyGuard::new(&r);
    {
        temporary!(__tmp_9: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            Vec_std_basic_string_char__std_char_traits_char___std_allocator_char___::emplace_4_const_char__ref_arr3arr ( LvalueRef::bind(field_ptr!((( { temporary!(__tmp_9 = Rc::new(RefCell::new(1 ))); Vec_Rec_::emplace_4_int_const_char__ref_arr4arr ( LvalueRef::bind(r .as_pointer() ) , RvalueRef ::bind ( __tmp_9.as_pointer() ) , Ptr::<i8 >::from_string_literal(b"one" ) , ) } ) ).as_pointer() , tags) ) , Ptr::<i8 >::from_string_literal(b"t1" ) , )
        })
    };
    {
        temporary!(__tmp_10: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_10 = Rc::new(RefCell::new(2)));
            Vec_Rec_::emplace_4_int_const_char__ref_arr4arr(
                LvalueRef::bind(r.as_pointer()),
                RvalueRef::bind(__tmp_10.as_pointer()),
                Ptr::<i8>::from_string_literal(b"two"),
            )
        })
    };
    {
        temporary!(__tmp_11: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_11 = Rc::new(RefCell::new(3)));
            Vec_Rec_::emplace_4_int_const_char__ref_arr6arr(
                LvalueRef::bind(r.as_pointer()),
                RvalueRef::bind(__tmp_11.as_pointer()),
                Ptr::<i8>::from_string_literal(b"three"),
            )
        })
    };
    {
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
    };
    let mut n: Ptr<Vec<i8>> = (field_ref!(
        ({ Vec_Rec_::operator_index(LvalueRef::bind(r.as_pointer()), 1_usize,) }).as_pointer(),
        name
    )
    .as_pointer());
    {
        let __s = (Ptr::<i8>::from_string_literal(b"2")).to_c_bytes();
        n.with_mut(|__v: &mut Vec<i8>| __v.append_chars(&__s));
    };
    field!(
        ({ Vec_Rec_::operator_index(LvalueRef::bind(r.as_pointer()), 2_usize,) }).as_pointer(),
        id
    )
    .write(7);
    {
        match (
            match (
                match (
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| {
                            __v.put_str(&string_bytes(
                                (&(*({
                                    Rec::get(LvalueRef::bind(
                                        ({
                                            Vec_Rec_::operator_index(
                                                LvalueRef::bind(r.as_pointer()),
                                                1_usize,
                                            )
                                        })
                                        .as_pointer(),
                                    ))
                                })
                                .const_cast()
                                .upgrade()
                                .deref())),
                            ))
                        });
                        libcc2rs::cout()
                    },
                    {
                        ({ Vec_Rec_::operator_index(LvalueRef::bind(r.as_pointer()), 2_usize) })
                            .as_pointer()
                            .with(|__s| __s.id)
                    },
                ) {
                    (__tmp_14, mut __tmp_15) => {
                        __tmp_14.with_mut(|__v: &mut Stream| __v.put((__tmp_15)));
                        (__tmp_14).clone()
                    }
                },
                {
                    ((*(( { Vec_std_basic_string_char__std_char_traits_char___std_allocator_char___ :: operator_index ( LvalueRef::bind(field_ptr!((( { Vec_Rec_ :: operator_index ( LvalueRef::bind(r .as_pointer() ) , 0_usize , ) } ) ).as_pointer() , tags) ) , 0_usize , ) } ) ).as_pointer().upgrade().deref()) ).clone()
                },
            ) {
                (__tmp_13, mut __tmp_16) => {
                    __tmp_13.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&__tmp_16))));
                    (__tmp_13).clone()
                }
            },
            {
                ((({ Vec_Rec_::end(LvalueRef::bind(r.as_pointer())) })
                    - ({ Vec_Rec_::begin(LvalueRef::bind(r.as_pointer())) }))
                    as i64)
            },
        ) {
            (__tmp_12, mut __tmp_17) => {
                __tmp_12.with_mut(|__v: &mut Stream| __v.put((__tmp_17)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    let mut q: Ptr<Rec> = ({ Vec_Rec_::begin(LvalueRef::bind(r.as_pointer())) });
    q.prefix_inc();
    {
        {
            match (
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                        __v.put_str(&string_bytes((&(*q.upgrade().deref()).name)))
                    });
                    libcc2rs::cout()
                },
                {
                    ({
                        (({ Vec_Rec_::operator_index(LvalueRef::bind(r.as_pointer()), 1_usize) })
                            .as_pointer())
                    } == { (q).clone() })
                },
            ) {
                (__tmp_18, mut __tmp_19) => {
                    __tmp_18.with_mut(|__v: &mut Stream| __v.put((__tmp_19)));
                }
            };
            {
                let mut __tmp_20 = { ({ (n).clone() } == { (field_ref!(q, name).as_pointer()) }) };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_20)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    let buf: Value<Box<[u8]>> = Rc::new(RefCell::new((0..64).map(|_| 0_u8).collect::<Box<[u8]>>()));
    let mut s: Ptr<Vec<i8>> = {
        let __p = ((buf.decay()).to_any()).reinterpret_cast::<Vec<i8>>();
        (__p.clone()).write({
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"first")).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
        __p
    };
    let mut t: Ptr<Vec<i8>> = {
        let __p = ((buf.decay().offset((32usize) as isize)).to_any()).reinterpret_cast::<Vec<i8>>();
        (__p.clone()).write({
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"second")).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
        __p
    };
    {
        {
            {
                match ({
                    libcc2rs::cout().with_mut(|__v: &mut Stream| {
                        __v.put_str(&string_bytes((&(*s.upgrade().deref()))))
                    });
                    libcc2rs::cout()
                },)
                {
                    (__tmp_21,) => {
                        __tmp_21.with_mut(|__v: &mut Stream| {
                            __v.put_str(&string_bytes(
                                (&(*(buf
                                    .decay()
                                    .offset((32usize) as isize)
                                    .reinterpret_cast::<Vec<i8>>())
                                .upgrade()
                                .deref())),
                            ))
                        });
                    }
                };
                {
                    libcc2rs::cout()
                        .with_mut(|__v: &mut Stream| __v.put((((t).clone() - (s).clone()) as i64)));
                }
            };
            {
                let mut __tmp_22 = { ({ (s).to_any() } == { (buf.decay()).to_any() }) };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_22)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    Destructible::destroy(ReferenceBinding::bind_lvalue((s).clone()));
    Destructible::destroy(ReferenceBinding::bind_lvalue((t).clone()));
    let mut m: AnyPtr = libcc2rs::c_malloc((64usize));
    let mut x: Ptr<Rec> = {
        let __p = (m).reinterpret_cast::<Rec>();
        {
            temporary!(__tmp_23: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            Rec::constructor_1(
                __p.clone(),
                9,
                ParameterObject::bind(temporary!(
                    __tmp_23 = Rc::new(RefCell::new({
                        let mut __bytes = (Ptr::<i8>::from_string_literal(b"nine")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                )),
            )
        };
        __p
    };
    {
        let __s = (Ptr::<i8>::from_string_literal(b"9")).to_c_bytes();
        field!(x, name).with_mut(|__v: &mut Vec<i8>| __v.append_chars(&__s));
    };
    {
        libcc2rs::cout().with_mut(|__v: &mut Stream| {
            __v.put_str(&string_bytes(
                (&(*({ Rec::get(LvalueRef::bind((x).clone())) })
                    .const_cast()
                    .upgrade()
                    .deref())),
            ))
        });
    };
    ({ <Rec as Destructible>::destroy(LvalueRef::bind((x).clone())) });
    libcc2rs::c_free(((m).clone()));
    {
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
    };
    0
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {}
