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
        return field!(this, a).read();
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
        field!(this, b).write(x * 2);
    }
    pub fn id(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return (({ A::id(LvalueRef::bind(field_ptr!(this, __base))) }) * 100)
            + field!(this, b).read();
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
impl C {
    pub fn constructor_1(this: Ptr<Self>) {
        B::constructor_1(field_ptr!(this, __base), 7);
        field!(this, a).write(3);
    }
    pub fn both(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return (field!(this, a).read() * 1000)
            + field!(field!(field!(this, __base), __base), a).read();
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
pub fn up_1(mut c: Ptr<C>) -> Ptr<A> {
    return (c).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
}
pub fn sum_2(mut p: Ptr<P>) -> i32 {
    return if !(p).is_null() {
        ({ field!(p, x).read() } + { field!(p, y).read() })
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
        return field!(this, v).read();
    }
    pub fn twice(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return ({ Base_int_::get(LvalueRef::bind(this.clone())) })
            + ({ Base_int_::get(LvalueRef::bind(this.clone())) });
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
        return field!(this, v).read();
    }
    pub fn twice(this: LvalueRef<Self>) -> f64 {
        let this = this.as_pointer();
        return ({ Base_double_::get(LvalueRef::bind(this.clone())) })
            + ({ Base_double_::get(LvalueRef::bind(this.clone())) });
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
impl Der_int_ {
    pub fn thrice(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return ({ Base_int_::twice(LvalueRef::bind(field_ptr!(this, __base))) })
            + field!(field!(this, __base), v).read();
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
impl Der_double_ {
    pub fn thrice(this: LvalueRef<Self>) -> f64 {
        let this = this.as_pointer();
        return ({ Base_double_::twice(LvalueRef::bind(field_ptr!(this, __base))) })
            + field!(field!(this, __base), v).read();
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
        { B::id(LvalueRef::bind(field_ptr!(c.as_pointer(), __base)),) },
        { C::both(LvalueRef::bind(c.as_pointer()),) },
        {
            A::id(LvalueRef::bind(field_ptr!(
                field_ptr!(c.as_pointer(), __base),
                __base
            )))
        },
        field_ref!(field_ptr!(field_ptr!(c.as_pointer(), __base), __base), name).decay()
    );
    let mut a: Ptr<A> = { up_1(c.as_pointer()) };
    field!(a, a).write(9);
    {
        let __s = (Ptr::<i8>::from_string_literal(b"!")).to_c_bytes();
        field!(a, name).with_mut(|__v: &mut Vec<i8>| __v.append_chars(&__s));
    };
    printf!(
        b"%d %d %s %d\n",
        { B::id(LvalueRef::bind(field_ptr!(c.as_pointer(), __base)),) },
        { C::both(LvalueRef::bind(c.as_pointer()),) },
        field_ref!(field_ptr!(field_ptr!(c.as_pointer(), __base), __base), name).decay(),
        field!(
            (a).map_non_null(|__p| __p
                .derived_ptr::<B>(offset_of_field!(B, __base))
                .derived_ptr::<C>(offset_of_field!(C, __base))),
            a
        )
        .read()
    );
    let mut n: Ptr<A> = { up_1(Ptr::<C>::null()) };
    printf!(b"%d\n", ((n).is_null()) as i32);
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
        { { (*q.borrow()).__base }.x } + { (*q.borrow()).z },
        { { (*r.borrow()).__base }.y } + { (*r.borrow()).z },
        { sum_2(field_ptr!(q.as_pointer(), __base),) },
        ({ { (*t.borrow()).__base }.x } + { (*t.borrow()).z }) + { (*t.borrow()).w }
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
            s += { field!(p, x).read() } * { field!(p, y).read() };
            field!(p, x).with_mut(|__v| __v.postfix_inc());
        }
    }
    printf!(b"%d %d\n", s, {
        { (*arr.borrow())[(2) as usize].__base }.x
    });
    object!(mut v, CxxVector<Q>, |v| CxxVector::construct(v, (2_usize,)));
    field!(field!((v).element(1_usize), __base), x).write(8);
    field!((v).element(1_usize), z).write(2);
    let mut pp: Ptr<P> = field_ptr!((v).element(1_usize), __base);
    field!(pp, y).write(3);
    printf!(
        b"%d %d\n",
        { sum_2((pp).clone(),) },
        field!(
            (pp).map_non_null(|__p| __p.derived_ptr::<Q>(offset_of_field!(Q, __base))),
            z
        )
        .read()
    );
    let mut sl: P = field!((v).element(1_usize), __base).read();
    sl.x = 100;
    printf!(b"%d %d\n", sl.x, {
        field!((v).element(1_usize), __base).read().x
    });
    let f: Value<F> = Rc::new(RefCell::new(<F>::default()));
    (*f.borrow_mut()).v = 3;
    let e: Ptr<Empty> = field_ptr!(f.as_pointer(), __base);
    printf!(b"%d\n", { (*f.borrow()).v });
    let d: Value<Der_int_> = Rc::new(RefCell::new(<Der_int_>::default()));
    (*d.borrow_mut()).__base.v = 5;
    printf!(b"%d\n", {
        Der_int_::thrice(LvalueRef::bind(d.as_pointer()))
    });
    let dd: Value<Der_double_> = Rc::new(RefCell::new(<Der_double_>::default()));
    (*dd.borrow_mut()).__base.v = 1.5_f64;
    printf!(b"%.1f\n", {
        Der_double_::thrice(LvalueRef::bind(dd.as_pointer()))
    });
    let mut h: Ptr<C> = {
        let __p = Ptr::alloc(<C as ZeroInitialization>::zero_init());
        C::constructor_1(__p.clone());
        __p
    };
    let mut ha: Ptr<A> = (h).map_non_null(|__p| field_ptr!(field_ptr!(__p, __base), __base));
    field!(ha, a).write(1);
    printf!(b"%d\n", { C::both(LvalueRef::bind((h).clone()),) });
    {
        let __p = (h).clone();
        if !__p.is_null() {
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
            __p.delete();
        }
    };
    object!(cc, C::constructor_1());
    let ca: Ptr<A> = field_ptr!(field_ptr!(cc.as_pointer(), __base), __base);
    printf!(b"%d\n", { A::id(LvalueRef::bind((ca).clone()),) });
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
        field_ref!(
            field_ptr!(field_ptr!(c2.as_pointer(), __base), __base),
            name
        )
        .decay()
    );
    0
}
pub fn allocator_allocate_3(
    self_: LvalueRef<CxxAllocator<Q>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<Q> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<Q> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_max_size_4(_a0: LvalueRef<Const<CxxAllocator<Q>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(12usize as u64)
        as usize;
}
pub fn allocator_construct_5(_a0: LvalueRef<CxxAllocator<Q>>, mut object: Ptr<Q>) {
    let _a0 = _a0.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Q>();
        (__p.clone()).write(<Q>::default());
        __p
    };
}
pub fn allocator_destroy_6(_a0: LvalueRef<CxxAllocator<Q>>, mut object: Ptr<Q>) {
    let _a0 = _a0.as_pointer();
}
impl Constructor<()> for Q {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
pub fn __cpp2rust_init_globals() {}
