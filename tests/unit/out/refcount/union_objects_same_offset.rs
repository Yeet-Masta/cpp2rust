extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static in_place_index_0: Value<std_in_place_index_t_0_> =
        Rc::new(RefCell::new(<std_in_place_index_t_0_>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(32)]
pub struct N {
    #[offset(0)]
    #[byte_size(32)]
    pub n: Vec<i8>,
}
impl N {
    pub fn constructor_1(this: Ptr<Self>, s: ParameterObject<Vec<i8>>) {
        let s = s.as_pointer();
        field!(this, n).write(s.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
    pub fn constructor_2(this: Ptr<Self>, o: RvalueRef<N>) {
        let o = o.as_pointer();
        field!(this, n).write(field!(o, n).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
}
impl Destructible for N {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, n)));
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(32)]
pub struct U {
    #[offset(0)]
    #[byte_size(32)]
    #[array_len(32)]
    __bytes: Box<[u8]>,
    #[object]
    #[offset(0)]
    #[byte_size(32)]
    pub v: N,
    #[object]
    #[offset(0)]
    #[byte_size(32)]
    pub e: Vec<i8>,
    #[object]
    __active: ::libcc2rs::ActiveMember,
}
impl U {
    pub fn c(this: Ptr<Self>) -> Ptr<i8> {
        this.reinterpret_cast()
    }
    pub fn v(this: Ptr<Self>) -> Ptr<N> {
        this.set_active_member(|u| &u.__active, 1);
        field_ptr!(this, v)
    }
    pub fn e(this: Ptr<Self>) -> Ptr<Vec<i8>> {
        this.set_active_member(|u| &u.__active, 2);
        field_ptr!(this, e)
    }
}
impl U {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write({
            let __u: Value<U> = Rc::new(RefCell::new(<U as ZeroInitialization>::zero_init()));
            U::c(__u.as_pointer()).write(0_i8);
            Rc::try_unwrap(__u).ok().unwrap().into_inner()
        });
    }
}
impl Destructible for U {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(u, U::constructor_1());
    {
        construct_at_2(
            (U::e(u.as_pointer())).clone(),
            Ptr::<i8>::from_string_literal(b"err"),
        )
    };
    printf!(b"%s\n", U::e(u.as_pointer()).decay());
    Destructible::destroy(ReferenceBinding::bind_lvalue(
        (U::e(u.as_pointer())).clone(),
    ));
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"1")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
    {
        temporary!(__tmp_1: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_0: Value<N > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_0,
                N::constructor_1(
                    __tmp_0.as_pointer(),
                    ParameterObject::bind(temporary!(
                        __tmp_1 = Rc::new(RefCell::new({
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"v")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        }))
                    ))
                )
            );
            construct_at_3(
                (U::v(u.as_pointer())).clone(),
                RvalueRef::bind(__tmp_0.as_pointer()),
            )
        }
    };
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"2")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
    printf!(b"%s\n", field_ref!(U::v(u.as_pointer()), n).decay());
    {
        temporary!(__tmp_3: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_2: Value<N > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_2,
                N::constructor_1(
                    __tmp_2.as_pointer(),
                    ParameterObject::bind(temporary!(
                        __tmp_3 = Rc::new(RefCell::new({
                            let mut __bytes = (Ptr::<i8>::from_string_literal(b"w")).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        }))
                    ))
                )
            );
            assign!(*U::v(u.as_pointer()) = RvalueRef(__tmp_2))
        }
    };
    printf!(b"%s\n", field_ref!(U::v(u.as_pointer()), n).decay());
    {
        <N as Destructible>::destroy(LvalueRef::bind((U::v(u.as_pointer())).clone()))
    };
    {
        construct_at_2(
            (U::e(u.as_pointer())).clone(),
            Ptr::<i8>::from_string_literal(b"err"),
        )
    };
    printf!(b"%s\n", U::e(u.as_pointer()).decay());
    {
        let __s = (Ptr::<i8>::from_string_literal(b"uu")).to_c_bytes();
        U::e(u.as_pointer()).with_mut(|__v: &mut Vec<i8>| __v.replace_chars(0, usize::MAX, &__s));
    };
    printf!(b"%s\n", U::e(u.as_pointer()).decay());
    Destructible::destroy(ReferenceBinding::bind_lvalue(
        (U::e(u.as_pointer())).clone(),
    ));
    {
        temporary!(__tmp_4: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __p = ((U::v(u.as_pointer())).to_any()).reinterpret_cast::<N>();
            N::constructor_1(
                __p.clone(),
                ParameterObject::bind(temporary!(
                    __tmp_4 = Rc::new(RefCell::new({
                        let mut __bytes = (Ptr::<i8>::from_string_literal(b"z")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                )),
            );
            __p
        }
    };
    printf!(b"%s\n", field_ref!(U::v(u.as_pointer()), n).decay());
    object!(
        m,
        N::constructor_2(RvalueRef::bind((U::v(u.as_pointer())).clone()))
    );
    printf!(b"%s\n", field_ref!(m.as_pointer(), n).decay());
    0
}
pub fn raw_address_4(object: LvalueRef<Vec<i8>>) -> AnyPtr {
    let object = object.as_pointer();
    return (object).to_any();
}
pub fn raw_address_5(object: LvalueRef<N>) -> AnyPtr {
    let object = object.as_pointer();
    return (object).to_any();
}
pub fn construct_at_2(mut location: Ptr<Vec<i8>>, args: Ptr<i8>) -> Ptr<Vec<i8>> {
    {
        return {
            let __p = ({ raw_address_4(LvalueRef::bind((location).clone())) })
                .reinterpret_cast::<Vec<i8>>();
            (__p.clone()).write({
                let mut __bytes = (args).to_c_bytes();
                __bytes.push(0);
                __bytes
            });
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn construct_at_3(mut location: Ptr<N>, args: RvalueRef<N>) -> Ptr<N> {
    let args = args.as_pointer();
    {
        return {
            let __p =
                ({ raw_address_5(LvalueRef::bind((location).clone())) }).reinterpret_cast::<N>();
            N::constructor_2(__p.clone(), RvalueRef::bind((args).clone()));
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
#[derive(
    Clone,
    Copy,
    Default,
    ByteRepr,
    VaArg,
    FnPtrArg,
    ZeroInitialization,
    Destructible,
    TriviallyDestructible,
)]
#[byte_size(1)]
pub struct std_in_place_index_t_0_;
pub fn __cpp2rust_init_globals() {
    let _ = in_place_index_0.with(|_| ());
}
