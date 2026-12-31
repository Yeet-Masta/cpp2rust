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
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(40)]
pub struct M {
    #[offset(0)]
    #[byte_size(32)]
    pub s: Vec<i8>,
    #[offset(32)]
    pub moves: i32,
}
impl M {
    pub fn constructor_1(this: Ptr<Self>, mut c: Ptr<i8>) {
        field!(this, s).write({
            let mut __bytes = (c).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
        field!(this, moves).write(0);
    }
    pub fn constructor_2(this: Ptr<Self>, o: RvalueRef<M>) {
        let o = o.as_pointer();
        field!(this, s).write(field!(o, s).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        field!(this, moves).write((o.with(|__s| __s.moves) + 1));
    }
    pub fn constructor_3(this: Ptr<Self>, o: LvalueRef<Const<M>>) {
        let o = o.const_cast();
        field!(this, s).write(((*o.upgrade().deref()).s).clone());
        field!(this, moves).write((o.with(|__s| __s.moves) + 100));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct B {
    #[offset(0)]
    #[byte_size(32)]
    pub s: Vec<i8>,
    #[offset(32)]
    pub m: i32,
}
impl B {
    pub fn constructor_1(this: Ptr<Self>, x: ParameterObject<M>) {
        let x = x.as_pointer();
        field!(this, s).write(((*x.upgrade().deref()).s).clone());
        field!(this, m).write(x.with(|__s| __s.moves));
    }
    pub fn constructor_2(this: Ptr<Self>, mut a: i32, y: ParameterObject<M>) {
        let y = y.as_pointer();
        field!(this, s).write(((*y.upgrade().deref()).s).clone());
        field!(this, m).write((y.with(|__s| __s.moves) + a));
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<B>) {
        let _a0 = _a0.as_pointer();
        field!(this, s).write(field!(_a0, s).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        field!(this, m).write({ (*_a0.upgrade().deref()).m });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct D {
    #[offset(0)]
    #[byte_size(40)]
    pub __base: B,
    #[offset(36)]
    pub e: i32,
}
impl Upcast<B> for D {
    fn upcast(__p: Ptr<D>) -> Ptr<B> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<D> for B {
    fn downcast(__p: Ptr<B>) -> Ptr<D> {
        (__p).map_non_null(|__p| __p.derived_ptr::<D>(offset_of_field!(D, __base)))
    }
}
impl D {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<D>) {
        let _a0 = _a0.as_pointer();
        B::constructor_5(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(this, e).write({ (*_a0.upgrade().deref()).e });
    }
    pub fn constructor_4(this: Ptr<Self>, __a0: ParameterObject<M>) {
        let __a0 = __a0.as_pointer();
        B::constructor_1(field_ptr!(this, __base), ParameterObject::bind(__a0));
        field!(this, e).write(5);
    }
    pub fn constructor_5(this: Ptr<Self>, mut __a0: i32, __a1: ParameterObject<M>) {
        let __a1 = __a1.as_pointer();
        B::constructor_2(field_ptr!(this, __base), __a0, ParameterObject::bind(__a1));
        field!(this, e).write(5);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Swap {
    #[offset(0)]
    pub a: i32,
    #[offset(4)]
    pub b: i32,
}
pub fn sw_0(x: LvalueRef<i32>, y: LvalueRef<i32>) {
    let x = x.as_pointer();
    let y = y.as_pointer();
    let mut t: i32 = (x.read());
    x.write((y.read()));
    y.write(t);
}
pub fn acc_1(p: LvalueRef<Swap>, q: LvalueRef<i32>) {
    let p = p.as_pointer();
    let q = q.as_pointer();
    {
        let __rhs = (q.read());
        field!(p, a).with_mut(|__v| *__v = *__v + __rhs)
    };
    {
        let __rhs = (q.read());
        field!(p, a).with_mut(|__v| *__v = *__v + __rhs)
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct T {
    #[offset(0)]
    pub n: i32,
}
impl T {
    pub fn constructor_1(this: Ptr<Self>, mut n: i32) {
        field!(this, n).write(n);
        printf!(b"T%d ", n);
    }
    pub fn me(this: LvalueRef<Self>) -> Ptr<T> {
        let this = this.as_pointer();
        return (this).clone();
    }
}
impl Destructible for T {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        printf!(b"~T%d ", this.with(|__s| __s.n));
    }
}
pub fn go_2(mut k: i32) -> i32 {
    let i: Value<i32> = Rc::new(RefCell::new(0_i32));
    let t: Value<T> = <Value<T> as ZeroInitialization>::zero_init();
    let mut _dtor_t = None;
    let p: Value<Ptr<T>> = Rc::new(RefCell::new(Ptr::<T>::null()));
    goto_block!({
        '__entry: {
            *i.borrow_mut() = 0;
        }
        'again: {
            *t.borrow_mut() = {
                let __v: Value<T> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                T::constructor_1(__v.as_pointer(), { (*i.borrow()) });
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
            _dtor_t = Some(DestroyGuard::new(&t));
            *p.borrow_mut() = ({ T::me(LvalueRef::bind(t.as_pointer())) });
            if ((*i.borrow_mut()).postfix_inc() < k) {
                {
                    _dtor_t = None;
                    goto!('again);
                };
            }
            if ({ (*p.borrow()).clone() } != { (t.as_pointer()) }) {
                printf!(b"moved! ");
            }
            if ((*i.borrow()) > 5) {
                goto!('end);
            }
            {
                object!(u, T::constructor_1(100));
                if ((*i.borrow()) == 2) {
                    goto!('end);
                }
            }
        }
        'end: {
            printf!(b"end\n");
            return (*i.borrow());
        }
    });
    panic!("ub: non-void function does not return a value")
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(d, (D), |d| {
        temporary!(__tmp_0: Value<M > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        D::constructor_4(
            d.clone(),
            ParameterObject::bind(temporary!(
                __tmp_0,
                M::constructor_1(__tmp_0.as_pointer(), Ptr::<i8>::from_string_literal(b"x"))
            )),
        )
    });
    printf!(
        b"%s %d %d\n",
        (field_ref!(field_ptr!(d.as_pointer(), __base), s).decay()),
        { (*d.borrow()).__base.m },
        { (*d.borrow()).e }
    );
    object!(f, (D), |f| {
        temporary!(__tmp_1: Value<M > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        D::constructor_5(
            f.clone(),
            10,
            ParameterObject::bind(temporary!(
                __tmp_1,
                M::constructor_1(__tmp_1.as_pointer(), Ptr::<i8>::from_string_literal(b"y"))
            )),
        )
    });
    printf!(
        b"%s %d\n",
        (field_ref!(field_ptr!(f.as_pointer(), __base), s).decay()),
        { (*f.borrow()).__base.m }
    );
    let x: Value<i32> = Rc::new(RefCell::new(4));
    ({
        sw_0(
            LvalueRef::bind(x.as_pointer()),
            LvalueRef::bind(x.as_pointer()),
        )
    });
    let s: Value<Swap> = Rc::new(RefCell::new(Swap { a: 2, b: 3 }));
    ({
        acc_1(
            LvalueRef::bind(s.as_pointer()),
            LvalueRef::bind(field_ptr!(s.as_pointer(), a)),
        )
    });
    printf!(b"%d %d\n", (*x.borrow()), { (*s.borrow()).a });
    ({ go_2(1) });
    ({ go_2(2) });
    return 0;
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {}
