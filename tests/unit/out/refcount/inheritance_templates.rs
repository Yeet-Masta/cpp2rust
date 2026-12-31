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
#[byte_size(40)]
pub struct A {
    #[offset(0)]
    pub a: i32,
    #[offset(8)]
    #[byte_size(32)]
    pub name: Vec<i8>,
}
impl A {
    pub fn constructor_1(this: Ptr<Self>, mut a: i32, n: ParameterObject<Vec<i8>>) {
        let n = n.as_pointer();
        field!(this, a).write(a);
        field!(this, name).write((*n.upgrade().deref()).clone());
    }
    pub fn id(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return this.with(|__s| __s.a);
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<A>) {
        let _a0 = _a0.as_pointer();
        field!(this, a).write({ (*_a0.upgrade().deref()).a });
        field!(this, name).write(field!(_a0, name).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(48)]
pub struct B {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: A,
    #[offset(40)]
    pub b: i32,
}
impl Upcast<A> for B {
    fn upcast(__p: Ptr<B>) -> Ptr<A> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<B> for A {
    fn downcast(__p: Ptr<A>) -> Ptr<B> {
        (__p).map_non_null(|__p| __p.derived_ptr::<B>(offset_of_field!(B, __base)))
    }
}
impl B {
    pub fn constructor_1(this: Ptr<Self>, mut x: i32) {
        {
            temporary!(__tmp_0: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            A::constructor_1(
                field_ptr!(this, __base),
                x,
                ParameterObject::bind(temporary!(
                    __tmp_0 = Rc::new(RefCell::new({
                        let mut __bytes = (Ptr::<i8>::from_string_literal(b"B")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                )),
            )
        };
        field!(this, b).write((x * 2));
    }
    pub fn id(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return ((({ A::id(LvalueRef::bind(field_ptr!(this, __base))) }) * 100)
            + this.with(|__s| __s.b));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<B>) {
        let _a0 = _a0.as_pointer();
        A::constructor_4(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(this, b).write({ (*_a0.upgrade().deref()).b });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(48)]
pub struct C {
    #[offset(0)]
    #[byte_size(48)]
    pub __base: B,
    #[offset(44)]
    pub a: i32,
}
impl Upcast<B> for C {
    fn upcast(__p: Ptr<C>) -> Ptr<B> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<C> for B {
    fn downcast(__p: Ptr<B>) -> Ptr<C> {
        (__p).map_non_null(|__p| __p.derived_ptr::<C>(offset_of_field!(C, __base)))
    }
}
impl Upcast<A> for C {
    fn upcast(__p: Ptr<C>) -> Ptr<A> {
        (__p).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base))
    }
}
impl Downcast<C> for A {
    fn downcast(__p: Ptr<A>) -> Ptr<C> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<B>(offset_of_field!(B, __base))
                .derived_ptr::<C>(offset_of_field!(C, __base))
        })
    }
}
impl C {
    pub fn constructor_1(this: Ptr<Self>) {
        B::constructor_1(field_ptr!(this, __base), 7);
        field!(this, a).write(3);
    }
    pub fn both(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return ((this.with(|__s| __s.a) * 1000) + this.with(|__s| __s.__base.__base.a));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<C>) {
        let _a0 = _a0.as_pointer();
        B::constructor_4(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(this, a).write({ (*_a0.upgrade().deref()).a });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct P {
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    pub y: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(12)]
pub struct Q {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: P,
    #[offset(8)]
    pub z: i32,
}
impl Upcast<P> for Q {
    fn upcast(__p: Ptr<Q>) -> Ptr<P> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<Q> for P {
    fn downcast(__p: Ptr<P>) -> Ptr<Q> {
        (__p).map_non_null(|__p| __p.derived_ptr::<Q>(offset_of_field!(Q, __base)))
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct Q2 {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: P,
    #[offset(8)]
    pub z: i32,
    #[offset(12)]
    pub w: i32,
}
impl Upcast<P> for Q2 {
    fn upcast(__p: Ptr<Q2>) -> Ptr<P> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<Q2> for P {
    fn downcast(__p: Ptr<P>) -> Ptr<Q2> {
        (__p).map_non_null(|__p| __p.derived_ptr::<Q2>(offset_of_field!(Q2, __base)))
    }
}
impl Q2 {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Q2 {
    fn default() -> Self {
        {
            Q2 {
                __base: <P>::default(),
                z: 5,
                w: 6,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Empty {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct F {
    #[offset(0)]
    #[byte_size(1)]
    pub __base: Empty,
    #[offset(0)]
    pub v: i32,
}
impl Upcast<Empty> for F {
    fn upcast(__p: Ptr<F>) -> Ptr<Empty> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<F> for Empty {
    fn downcast(__p: Ptr<Empty>) -> Ptr<F> {
        (__p).map_non_null(|__p| __p.derived_ptr::<F>(offset_of_field!(F, __base)))
    }
}
pub fn up_0(mut c: Ptr<C>) -> Ptr<A> {
    return (c).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
}
pub fn sum_1(mut p: Ptr<P>) -> i32 {
    return if !(p).is_null() {
        ({ p.with(|__s| __s.x) } + { p.with(|__s| __s.y) })
    } else {
        -1_i32
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Base_int_ {
    #[offset(0)]
    pub v: i32,
}
impl Base_int_ {
    pub fn get(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return this.with(|__s| __s.v);
    }
    pub fn twice(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return (({ Base_int_::get(LvalueRef::bind(this.clone())) })
            + ({ Base_int_::get(LvalueRef::bind(this.clone())) }));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Base_double_ {
    #[offset(0)]
    pub v: f64,
}
impl Base_double_ {
    pub fn get(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.const_cast();
        return this.with(|__s| __s.v);
    }
    pub fn twice(this: LvalueRef<Self>) -> f64 {
        let this = this.as_pointer();
        return (({ Base_double_::get(LvalueRef::bind(this.clone())) })
            + ({ Base_double_::get(LvalueRef::bind(this.clone())) }));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Der_int_ {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: Base_int_,
}
impl Upcast<Base_int_> for Der_int_ {
    fn upcast(__p: Ptr<Der_int_>) -> Ptr<Base_int_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<Der_int_> for Base_int_ {
    fn downcast(__p: Ptr<Base_int_>) -> Ptr<Der_int_> {
        (__p).map_non_null(|__p| __p.derived_ptr::<Der_int_>(offset_of_field!(Der_int_, __base)))
    }
}
impl Der_int_ {
    pub fn thrice(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return (({ Base_int_::twice(LvalueRef::bind(field_ptr!(this, __base))) })
            + this.with(|__s| __s.__base.v));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Der_double_ {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: Base_double_,
}
impl Upcast<Base_double_> for Der_double_ {
    fn upcast(__p: Ptr<Der_double_>) -> Ptr<Base_double_> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<Der_double_> for Base_double_ {
    fn downcast(__p: Ptr<Base_double_>) -> Ptr<Der_double_> {
        (__p).map_non_null(|__p| {
            __p.derived_ptr::<Der_double_>(offset_of_field!(Der_double_, __base))
        })
    }
}
impl Der_double_ {
    pub fn thrice(this: LvalueRef<Self>) -> f64 {
        let this = this.as_pointer();
        return (({ Base_double_::twice(LvalueRef::bind(field_ptr!(this, __base))) })
            + this.with(|__s| __s.__base.v));
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(c, C::constructor_1());
    printf!(
        b"%d %d %d %s\n",
        ({ B::id(LvalueRef::bind(field_ptr!(c.as_pointer(), __base)),) }),
        ({ C::both(LvalueRef::bind(c.as_pointer()),) }),
        ({
            A::id(LvalueRef::bind(field_ptr!(
                field_ptr!(c.as_pointer(), __base),
                __base
            )))
        }),
        (field_ref!(field_ptr!(field_ptr!(c.as_pointer(), __base), __base), name).decay())
    );
    let mut a: Ptr<A> = ({ up_0((c.as_pointer())) });
    field!(a, a).write(9);
    {
        let __s = (Ptr::<i8>::from_string_literal(b"!")).to_c_bytes();
        field!(a, name).with_mut(|__v: &mut Vec<i8>| __v.append_chars(&__s));
    };
    printf!(
        b"%d %d %s %d\n",
        ({ B::id(LvalueRef::bind(field_ptr!(c.as_pointer(), __base)),) }),
        ({ C::both(LvalueRef::bind(c.as_pointer()),) }),
        (field_ref!(field_ptr!(field_ptr!(c.as_pointer(), __base), __base), name).decay()),
        (a).map_non_null(|__p| __p
            .derived_ptr::<B>(offset_of_field!(B, __base))
            .derived_ptr::<C>(offset_of_field!(C, __base)))
            .with(|__s| __s.a)
    );
    let mut n: Ptr<A> = ({ up_0(Ptr::<C>::null()) });
    printf!(b"%d\n", (((n).is_null()) as i32));
    let q: Value<Q> = Rc::new(RefCell::new(Q {
        __base: P { x: 1, y: 2 },
        z: 3,
    }));
    let r: Value<Q> = Rc::new(RefCell::new(Q {
        __base: P { x: 4, y: 5 },
        z: 6,
    }));
    let t: Value<Q2> = Rc::new(RefCell::new(Q2 {
        __base: P { x: 1, y: 1 },
        z: 5,
        w: 6,
    }));
    printf!(
        b"%d %d %d %d\n",
        ({ { (*q.borrow()).__base }.x } + { (*q.borrow()).z }),
        ({ { (*r.borrow()).__base }.y } + { (*r.borrow()).z }),
        ({ sum_1((field_ptr!(q.as_pointer(), __base)),) }),
        (({ { (*t.borrow()).__base }.x } + { (*t.borrow()).z }) + { (*t.borrow()).w })
    );
    let arr: Value<Box<[Q]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Q {
            __base: P { x: 1, y: 2 },
            z: 3,
        },
        Q {
            __base: P { x: 4, y: 5 },
            z: 6,
        },
        Q {
            __base: P { x: 7, y: 8 },
            z: 9,
        },
    ])));
    let mut s: i32 = 0;
    {
        let __begin1: Value<Ptr<Q>> = Rc::new(RefCell::new(arr.decay()));
        let __end1: Value<Ptr<Q>> = Rc::new(RefCell::new(arr.decay().offset((3_i64) as isize)));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let e: Ptr<Q> = (*__begin1.borrow()).clone();
            let p: Ptr<P> = field_ptr!(e, __base);
            s += ({ p.with(|__s| __s.x) } * { p.with(|__s| __s.y) });
            field!(p, x).with_mut(|__v| __v.postfix_inc());
        }
    }
    printf!(b"%d %d\n", s, {
        { (*arr.borrow())[(2) as usize].__base }.x
    });
    object!(mut v, (CxxVector<Q>), |v| CxxVector::construct(
        (v),
        ((2_usize),)
    ));
    field!(field!((v).element((1_usize)), __base), x).write(8);
    field!((v).element((1_usize)), z).write(2);
    let mut pp: Ptr<P> = (field_ptr!((v).element((1_usize)), __base));
    field!(pp, y).write(3);
    printf!(
        b"%d %d\n",
        ({ sum_1((pp).clone(),) }),
        (pp).map_non_null(|__p| __p.derived_ptr::<Q>(offset_of_field!(Q, __base)))
            .with(|__s| __s.z)
    );
    let mut sl: P = (v).element((1_usize)).with(|__s| __s.__base);
    sl.x = 100;
    printf!(b"%d %d\n", sl.x, {
        (v).element((1_usize)).with(|__s| __s.__base).x
    });
    let f: Value<F> = Rc::new(RefCell::new(<F>::default()));
    (*f.borrow_mut()).v = 3;
    let e: Ptr<Empty> = field_ptr!(f.as_pointer(), __base);
    printf!(b"%d\n", { (*f.borrow()).v });
    let d: Value<Der_int_> = Rc::new(RefCell::new(<Der_int_>::default()));
    (*d.borrow_mut()).__base.v = 5;
    printf!(
        b"%d\n",
        ({ Der_int_::thrice(LvalueRef::bind(d.as_pointer()),) })
    );
    let dd: Value<Der_double_> = Rc::new(RefCell::new(<Der_double_>::default()));
    (*dd.borrow_mut()).__base.v = 1.5_f64;
    printf!(
        b"%.1f\n",
        ({ Der_double_::thrice(LvalueRef::bind(dd.as_pointer()),) })
    );
    let mut h: Ptr<C> = {
        let __p = Ptr::alloc(<C as ZeroInitialization>::zero_init());
        C::constructor_1(__p.clone());
        __p
    };
    let mut ha: Ptr<A> = (h).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
    field!(ha, a).write(1);
    printf!(b"%d\n", ({ C::both(LvalueRef::bind((h).clone()),) }));
    {
        let __p = h;
        if !__p.is_null() {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        }
    };
    object!(cc, C::constructor_1());
    let ca: Ptr<A> = field_ptr!(field_ptr!(cc.as_pointer(), __base), __base);
    printf!(b"%d\n", ({ A::id(LvalueRef::bind((ca).clone()),) }));
    let c2: Value<C> = Rc::new(RefCell::new((*c.borrow()).clone()));
    let _dtor_c2 = DestroyGuard::new(&c2);
    (*c2.borrow_mut()).__base.__base.a = 50;
    printf!(b"%d %d\n", { (*c.borrow()).__base.__base.a }, {
        (*c2.borrow()).__base.__base.a
    });
    assign!(c2 = c);
    printf!(b"%d\n", { (*c2.borrow()).__base.__base.a });
    assign!(c2 = RvalueRef(c));
    printf!(
        b"%s\n",
        (field_ref!(
            field_ptr!(field_ptr!(c2.as_pointer(), __base), __base),
            name
        )
        .decay())
    );
    0
}
impl Constructor<()> for Q {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {}
