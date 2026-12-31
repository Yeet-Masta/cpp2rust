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
#[derive(VaArg, FnPtrArg, TriviallyCopyable, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(4)]
pub struct Num {
    #[offset(0)]
    #[byte_size(4)]
    #[array_len(4)]
    __bytes: Box<[u8]>,
}
impl Num {
    pub fn i(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn f(this: Ptr<Self>) -> Ptr<f32> {
        this.reinterpret_cast()
    }
    pub fn b(this: Ptr<Self>) -> Ptr<u8> {
        this.reinterpret_cast()
    }
}
impl Num {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write({
            let __u: Value<Num> = Rc::new(RefCell::new(<Num as ZeroInitialization>::zero_init()));
            Num::i(__u.as_pointer()).write(7);
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
    }
    pub fn construct_1(this: Ptr<Self>, mut x: f32) {
        this.write({
            let __u: Value<Num> = Rc::new(RefCell::new(<Num as ZeroInitialization>::zero_init()));
            Num::f(__u.as_pointer()).write(x);
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
    }
    pub fn construct_2(this: Ptr<Self>, mut a: i32, mut b: i32) {
        this.write({
            let __u: Value<Num> = Rc::new(RefCell::new(<Num as ZeroInitialization>::zero_init()));
            Num::i(__u.as_pointer()).write((a + b));
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
    }
    pub fn twice(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return ((Num::i(this.clone()).read()) * 2);
    }
    pub fn set(this: LvalueRef<Self>, mut v: i32) {
        let this = this.as_pointer();
        Num::i(this.clone()).write(v);
    }
    pub fn make() -> Num {
        return {
            let __v: Value<Num> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Num::construct_2(__v.as_pointer(), 1, 2);
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        };
    }
    pub fn operator_add_assign(this: LvalueRef<Self>, mut d: i32) -> LvalueRef<Num> {
        let this = this.as_pointer();
        {
            Num::i(this.clone()).with_mut(|__v| *__v = *__v + d)
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_eq(this: LvalueRef<Const<Self>>, o: LvalueRef<Const<Num>>) -> bool {
        let this = this.const_cast();
        let o = o.const_cast();
        return ({ (Num::i(this.clone()).read()) } == { (Num::i(o.clone()).read()) });
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(40)]
pub struct P {
    #[offset(0)]
    pub x: i32,
    #[offset(8)]
    #[byte_size(32)]
    pub n: Vec<i8>,
}
impl P {
    pub fn constructor_1(this: Ptr<Self>, mut x: i32, n: ParameterObject<Vec<i8>>) {
        let n = n.as_pointer();
        field!(this, x).write(x);
        field!(this, n).write((*n.upgrade().deref()).clone());
        {
            {
                let __bytes = (Ptr::<i8>::from_string_literal(b"P")).to_c_u8_bytes();
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((x)));
            }
        };
    }
    pub fn len(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return (((this.with(|__s| __s.x) as usize)
            .wrapping_add((((*this.upgrade().deref()).n).len() - 1))) as i32);
    }
}
impl Destructible for P {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            {
                let __bytes = (Ptr::<i8>::from_string_literal(b"~P")).to_c_u8_bytes();
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
            };
            {
                let mut __tmp_0 = { this.with(|__s| __s.x) };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_0)));
            }
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, n)));
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(40)]
pub struct Cell {
    #[offset(0)]
    #[byte_size(40)]
    #[array_len(40)]
    __bytes: Box<[u8]>,
    #[object]
    #[offset(0)]
    #[byte_size(40)]
    pub p: P,
    #[object]
    #[offset(0)]
    #[byte_size(24)]
    pub v: CxxVector<i32>,
}
impl Cell {
    pub fn e(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn p(this: Ptr<Self>) -> Ptr<P> {
        field_ptr!(this, p)
    }
    pub fn v(this: Ptr<Self>) -> Ptr<CxxVector<i32>> {
        field_ptr!(this, v)
    }
}
impl Cell {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write({
            let __u: Value<Cell> = Rc::new(RefCell::new(<Cell as ZeroInitialization>::zero_init()));
            Cell::e(__u.as_pointer()).write(0);
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
    }
    pub fn construct_1(this: Ptr<Self>, mut x: i32, mut s: Ptr<i8>) {
        this.write(<Cell as ZeroInitialization>::zero_init());
        {
            temporary!(__tmp_1: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            P::constructor_1(
                Cell::p(this.clone()),
                x,
                ParameterObject::bind(temporary!(
                    __tmp_1 = Rc::new(RefCell::new({
                        let mut __bytes = (s).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                )),
            )
        };
    }
}
impl Destructible for Cell {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
    }
}
#[derive(TypeTraits, CppRecord, Destructible)]
#[byte_size(40)]
pub struct anon_0 {
    #[offset(0)]
    #[byte_size(40)]
    #[array_len(40)]
    __bytes: Box<[u8]>,
    #[object]
    #[offset(0)]
    #[byte_size(40)]
    pub val: P,
}
impl anon_0 {
    pub fn val(this: Ptr<Self>) -> Ptr<P> {
        field_ptr!(this, val)
    }
    pub fn none(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
}
impl Default for anon_0 {
    fn default() -> Self {
        <anon_0 as ZeroInitialization>::zero_init()
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(48)]
pub struct Opt {
    #[offset(0)]
    pub has: bool,
    #[offset(8)]
    #[byte_size(40)]
    pub anon_0: anon_0,
}
impl Opt {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, has).write(false);
        field!(this, anon_0).write({
            let __u: Value<anon_0> =
                Rc::new(RefCell::new(<anon_0 as ZeroInitialization>::zero_init()));
            anon_0::none(__u.as_pointer()).write(0_i8);
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
    }
    pub fn constructor_2(this: Ptr<Self>, mut x: i32) {
        field!(this, has).write(true);
        field!(this, anon_0).write(<anon_0 as ZeroInitialization>::zero_init());
        {
            temporary!(__tmp_2: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            P::constructor_1(
                anon_0::val((field_ptr!(this, anon_0))),
                x,
                ParameterObject::bind(temporary!(
                    __tmp_2 = Rc::new(RefCell::new({
                        let mut __bytes = (Ptr::<i8>::from_string_literal(b"opt")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                )),
            )
        };
    }
    pub fn operator_arrow(this: LvalueRef<Self>) -> Ptr<P> {
        let this = this.as_pointer();
        return (anon_0::val(field_ptr!(this, anon_0))).clone();
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<P>> {
        let this = this.const_cast();
        return LvalueRef::bind((anon_0::val(field_ptr!(this, anon_0))).clone());
    }
}
impl Destructible for Opt {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if this.with(|__s| __s.has) {
            ({
                <P as Destructible>::destroy(LvalueRef::bind(
                    (anon_0::val(field_ptr!(this, anon_0))).clone(),
                ))
            });
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, anon_0)));
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(64)]
pub struct Arr {
    #[offset(0)]
    #[byte_size(64)]
    #[array_len(64)]
    __bytes: Box<[u8]>,
    #[object]
    #[offset(0)]
    #[byte_size(64)]
    #[array_len(2)]
    pub s: Box<[Vec<i8>]>,
}
impl Arr {
    pub fn s(this: Ptr<Self>) -> Ptr<Vec<i8>> {
        array_field_ptr!(this, s)
    }
    pub fn z(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
}
impl Arr {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write({
            let __u: Value<Arr> = Rc::new(RefCell::new(<Arr as ZeroInitialization>::zero_init()));
            Arr::z(__u.as_pointer()).write(1);
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
    }
}
impl Destructible for Arr {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(a, Num::constructor_1());
    object!(b, Num::construct_1(1.5_f32));
    object!(c, Num::construct_2(3, 4));
    {
        match (
            match (
                {
                    {
                        {
                            let mut __tmp_5 = { (Num::i(a.as_pointer()).read()) };
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_5)));
                        };
                        {
                            let mut __tmp_6 = { (Num::f(b.as_pointer()).read()) };
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_6)));
                        }
                    };
                    {
                        let mut __tmp_7 = { (Num::i(c.as_pointer()).read()) };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_7)));
                        libcc2rs::cout()
                    }
                },
                { ({ Num::twice(LvalueRef::bind(c.as_pointer())) }) },
            ) {
                (__tmp_4, mut __tmp_8) => {
                    __tmp_4.with_mut(|__v: &mut Stream| __v.put((__tmp_8)));
                    (__tmp_4).clone()
                }
            },
            {
                ({
                    Num::operator_eq(
                        LvalueRef::bind(a.as_pointer()),
                        LvalueRef::bind(c.as_pointer()),
                    )
                })
            },
        ) {
            (__tmp_3, mut __tmp_9) => {
                __tmp_3.with_mut(|__v: &mut Stream| __v.put((__tmp_9)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    ({ Num::set(LvalueRef::bind(c.as_pointer()), 5) });
    Num::operator_add_assign(LvalueRef::bind(c.as_pointer()), 6);
    {
        {
            match (
                {
                    let mut __tmp_11 = { (Num::i(c.as_pointer()).read()) };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_11)));
                    libcc2rs::cout()
                },
                { (Num::i((Rc::new(RefCell::new(({ Num::make() })))).as_pointer()).read()) },
            ) {
                (__tmp_10, mut __tmp_12) => {
                    __tmp_10.with_mut(|__v: &mut Stream| __v.put((__tmp_12)));
                }
            };
            {
                let mut __tmp_13 = { ((elem!(Num::b(b.as_pointer()), 3).read()) as i32) };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_13)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    let d: Value<Num> = Rc::new(RefCell::new((*c.borrow()).clone()));
    ({ Num::set(LvalueRef::bind(d.as_pointer()), 1) });
    {
        {
            {
                let mut __tmp_14 = { (Num::i(c.as_pointer()).read()) };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_14)));
            };
            {
                let mut __tmp_15 = { (Num::i(d.as_pointer()).read()) };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_15)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    {
        object!(x, Cell::constructor_1());
        Cell::e(x.as_pointer()).write(4);
        {
            let mut __tmp_16 = { (Cell::e(x.as_pointer()).read()) };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_16)));
        };
        {
            let __p = ((Cell::p(x.as_pointer())).to_any()).reinterpret_cast::<P>();
            {
                temporary!(__tmp_17: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                P::constructor_1(
                    __p.clone(),
                    2,
                    ParameterObject::bind(temporary!(
                        __tmp_17 = Rc::new(RefCell::new({
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"two")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        }))
                    )),
                )
            };
            __p
        };
        {
            {
                let mut __tmp_18 =
                    { ({ P::len(LvalueRef::bind((Cell::p(x.as_pointer())).clone())) }) };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_18)));
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                    __v.put_str(&string_bytes(
                        (&(*Cell::p(x.as_pointer()).upgrade().deref()).n),
                    ))
                });
            }
        };
        {
            let __s = (Ptr::<i8>::from_string_literal(b"!")).to_c_bytes();
            field!(Cell::p(x.as_pointer()), n).with_mut(|__v: &mut Vec<i8>| __v.append_chars(&__s));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| {
                __v.put_str(&string_bytes(
                    (&(*Cell::p(x.as_pointer()).upgrade().deref()).n),
                ))
            });
        };
        ({ <P as Destructible>::destroy(LvalueRef::bind((Cell::p(x.as_pointer())).clone())) });
        {
            let __p = ((Cell::v(x.as_pointer())).to_any()).reinterpret_cast::<CxxVector<i32>>();
            CxxVector::construct(
                (__p.clone()),
                (((Rc::new(RefCell::new(CxxInitializerList::new(
                    ((Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3])))).decay()),
                    3,
                ))))
                .as_pointer())
                .bind_parameter_object(),),
            );
            __p
        };
        CxxVector::push_back(((Cell::v(x.as_pointer())).clone()).bind_lvalue(), (4));
        match (
            {
                let mut __tmp_20 =
                    { (((*Cell::v(x.as_pointer()).upgrade().deref()).size()) as u64) };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_20)));
                libcc2rs::cout()
            },
            { (({ (*Cell::v(x.as_pointer()).upgrade().deref()).back() }).read()) },
        ) {
            (__tmp_19, mut __tmp_21) => {
                __tmp_19.with_mut(|__v: &mut Stream| __v.put((__tmp_21)));
            }
        };
        Destructible::destroy(ReferenceBinding::bind_lvalue(
            (Cell::v(x.as_pointer())).clone(),
        ));
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        };
        object!(
            y,
            Cell::construct_1(9, Ptr::<i8>::from_string_literal(b"nine"))
        );
        let mut q: Ptr<P> = (Cell::p(y.as_pointer())).clone();
        {
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                    __v.put_str(&string_bytes((&(*q.upgrade().deref()).n)))
                });
            };
            {
                let mut __tmp_22 = { q.with(|__s| __s.x) };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_22)));
            }
        };
        ({ <P as Destructible>::destroy(LvalueRef::bind((q).clone())) });
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        };
    }
    {
        object!(o, Opt::constructor_1());
        object!(r, Opt::constructor_2(5));
        match (
            match (
                {
                    let mut __tmp_25 = { { (*o.borrow()).has } };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_25)));
                    libcc2rs::cout()
                },
                {
                    ({ Opt::operator_arrow(LvalueRef::bind(r.as_pointer())) })
                        .with(|__s| __s.n.clone())
                },
            ) {
                (__tmp_24, mut __tmp_26) => {
                    __tmp_24.with_mut(|__v: &mut Stream| __v.put_str(&string_bytes((&__tmp_26))));
                    (__tmp_24).clone()
                }
            },
            {
                ({
                    P::len(LvalueRef::bind(
                        (({ Opt::operator_deref(LvalueRef::bind(r.as_pointer())) }).const_cast()),
                    ))
                })
            },
        ) {
            (__tmp_23, mut __tmp_27) => {
                __tmp_23.with_mut(|__v: &mut Stream| __v.put((__tmp_27)));
            }
        };
        match (field_ref!(
            ({ Opt::operator_arrow(LvalueRef::bind(r.as_pointer()),) }),
            n
        )
        .as_pointer(),)
        {
            (__tmp_28,) => {
                let __s = (Ptr::<i8>::from_string_literal(b"changed")).to_c_bytes();
                __tmp_28.with_mut(|__v: &mut Vec<i8>| __v.replace_chars(0, usize::MAX, &__s));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| {
                __v.put_str(&string_bytes(
                    (&(*({ Opt::operator_deref(LvalueRef::bind(r.as_pointer())) })
                        .const_cast()
                        .upgrade()
                        .deref())
                    .n),
                ))
            });
        };
    }
    {
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
    };
    object!(w, Arr::constructor_1());
    {
        let mut __tmp_29 = { (Arr::z(w.as_pointer()).read()) };
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_29)));
    };
    {
        let __p =
            ((Arr::s(w.as_pointer()).offset((0) as isize)).to_any()).reinterpret_cast::<Vec<i8>>();
        (__p.clone()).write({
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"a")).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
        __p
    };
    {
        let __p =
            ((Arr::s(w.as_pointer()).offset((1) as isize)).to_any()).reinterpret_cast::<Vec<i8>>();
        (__p.clone()).write({
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"bc")).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
        __p
    };
    {
        match (
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| {
                    __v.put_str(&string_bytes(
                        (&(*elem!(Arr::s(w.as_pointer()), 0).upgrade().deref())),
                    ))
                });
                libcc2rs::cout()
            },
            { (((*elem!(Arr::s(w.as_pointer()), 1).upgrade().deref()).len() - 1) as u64) },
        ) {
            (__tmp_30, mut __tmp_31) => {
                __tmp_30.with_mut(|__v: &mut Stream| __v.put((__tmp_31)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    Destructible::destroy(ReferenceBinding::bind_lvalue(
        Arr::s(w.as_pointer()).offset((0) as isize),
    ));
    Destructible::destroy(ReferenceBinding::bind_lvalue(
        Arr::s(w.as_pointer()).offset((1) as isize),
    ));
    0
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {}
