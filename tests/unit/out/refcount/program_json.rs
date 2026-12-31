extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub type jtype_enum = u32;
pub const jtype_enum_J_NULL: jtype_enum = 0;
pub const jtype_enum_J_BOOL: jtype_enum = 1;
pub const jtype_enum_J_NUM: jtype_enum = 2;
pub const jtype_enum_J_STR: jtype_enum = 3;
pub const jtype_enum_J_ARR: jtype_enum = 4;
pub const jtype_enum_J_OBJ: jtype_enum = 5;
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(32)]
pub struct anon_1 {
    #[offset(0)]
    #[byte_size(8)]
    pub items: Ptr<Ptr<json>>,
    #[offset(8)]
    #[byte_size(8)]
    pub keys: Ptr<Ptr<i8>>,
    #[offset(16)]
    pub len: usize,
    #[offset(24)]
    pub cap: usize,
}
#[derive(VaArg, FnPtrArg, Trivial, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(32)]
pub struct anon_0 {
    #[offset(0)]
    #[byte_size(32)]
    #[array_len(32)]
    __bytes: Box<[u8]>,
}
impl anon_0 {
    pub fn b(this: Ptr<Self>) -> Ptr<bool> {
        this.reinterpret_cast()
    }
    pub fn n(this: Ptr<Self>) -> Ptr<f64> {
        this.reinterpret_cast()
    }
    pub fn s(this: Ptr<Self>) -> Ptr<Ptr<i8>> {
        this.reinterpret_cast()
    }
    pub fn c(this: Ptr<Self>) -> Ptr<anon_1> {
        this.reinterpret_cast()
    }
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(40)]
pub struct json {
    #[offset(0)]
    pub type_: jtype_enum,
    #[offset(8)]
    #[byte_size(32)]
    pub u: anon_0,
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(80)]
pub struct parser_struct {
    #[offset(0)]
    #[byte_size(8)]
    pub p: Ptr<i8>,
    #[offset(8)]
    #[byte_size(64)]
    #[array_len(64)]
    pub err: Box<[i8]>,
    #[offset(72)]
    pub depth: i32,
}
pub fn fail_2(mut ps: Ptr<parser_struct>, fmt: Ptr<i8>, __args: Box<[VaArg]>) -> Ptr<json> {
    let __args: Value<Box<[VaArg]>> = Rc::new(RefCell::new(__args.into()));
    let fmt: Value<Ptr<i8>> = Rc::new(RefCell::new(fmt));
    let ap: Value<Ptr<VaArg>> = Rc::new(RefCell::new(Ptr::<VaArg>::default()));
    (*ap.borrow_mut()) = __args.decay();
    if !((array_elem!(ps, err, 0).read()) != 0) {
        libcc2rs::c_vsnprintf(
            (array_field_ptr!(ps, err)),
            (::std::mem::size_of::<[i8; 64]>()),
            ({ (*fmt.borrow()).clone() }),
            ({ (*ap.borrow()).clone() }),
        );
    };
    return Ptr::<json>::null();
}
pub fn mk_3(mut t: jtype_enum) -> Ptr<json> {
    let mut j: Ptr<json> = libcc2rs::c_calloc((1_usize), (40usize)).reinterpret_cast::<json>();
    if !(!(j).is_null()) {
        std::process::abort();
    }
    field!(j, type_).write(t);
    return j;
}
pub fn ws_4(mut p: Ptr<parser_struct>) {
    'loop_: while ((((p.with(|__s| __s.p.clone()).read()) as i32) != 0)
        && (libcc2rs::ctype::isspace((((p.with(|__s| __s.p.clone()).read()) as u8) as i32)) != 0))
    {
        field!(p, p).with_mut(|__v| __v.postfix_inc());
    }
}
pub fn jfree_5(mut j: Ptr<json>) {
    if !(!(j).is_null()) {
        return;
    }
    'switch: {
        match { (j.with(|__s| __s.type_) as u32) } {
            __v if __v == ((jtype_enum_J_STR as i32) as u32) => {
                libcc2rs::c_free(((anon_0::s(field_ptr!(j, u)).read()).to_any()));
                break 'switch;
            }
            __v if __v == ((jtype_enum_J_ARR as i32) as u32)
                || __v == ((jtype_enum_J_OBJ as i32) as u32) =>
            {
                {
                    let mut i: usize = 0_usize;
                    'loop_: while ({ i } < { anon_0::c(field_ptr!(j, u)).with(|__s| __s.len) }) {
                        'for_body: {
                            ({
                                jfree_5(
                                    (elem!(
                                        anon_0::c(field_ptr!(j, u)).with(|__s| __s.items.clone()),
                                        i
                                    )
                                    .read()),
                                )
                            });
                            if !(anon_0::c(field_ptr!(j, u)).with(|__s| __s.keys.clone())).is_null()
                            {
                                libcc2rs::c_free(
                                    ((elem!(
                                        anon_0::c(field_ptr!(j, u)).with(|__s| __s.keys.clone()),
                                        i
                                    )
                                    .read())
                                    .to_any()),
                                );
                            }
                        }
                        i.postfix_inc();
                    }
                }
                libcc2rs::c_free(
                    ((anon_0::c(field_ptr!(j, u)).with(|__s| __s.items.clone())).to_any()),
                );
                libcc2rs::c_free(
                    ((anon_0::c(field_ptr!(j, u)).with(|__s| __s.keys.clone())).to_any()),
                );
                break 'switch;
            }
            _ => {
                break 'switch;
            }
        }
    };
    libcc2rs::c_free(((j).to_any()));
}
pub fn push_6(mut c: Ptr<json>, mut k: Ptr<i8>, mut v: Ptr<json>) {
    if ({ anon_0::c(field_ptr!(c, u)).with(|__s| __s.len) } == {
        anon_0::c(field_ptr!(c, u)).with(|__s| __s.cap)
    }) {
        field!(anon_0::c(field_ptr!(c, u)), cap).write(
            if (anon_0::c(field_ptr!(c, u)).with(|__s| __s.cap) != 0) {
                (anon_0::c(field_ptr!(c, u)).with(|__s| __s.cap)).wrapping_mul(2_usize)
            } else {
                2_usize
            },
        );
        let __rhs = libcc2rs::c_realloc(
            ((anon_0::c(field_ptr!(c, u)).with(|__s| __s.items.clone())).to_any()),
            ((anon_0::c(field_ptr!(c, u)).with(|__s| __s.cap) as u64).wrapping_mul((8usize as u64))
                as usize),
        )
        .reinterpret_cast::<Ptr<json>>();
        field!(anon_0::c(field_ptr!(c, u)), items).write(__rhs);
        if ((c.with(|__s| __s.type_) as u32) == ((jtype_enum_J_OBJ as i32) as u32)) {
            let __rhs = libcc2rs::c_realloc(
                ((anon_0::c(field_ptr!(c, u)).with(|__s| __s.keys.clone())).to_any()),
                ((anon_0::c(field_ptr!(c, u)).with(|__s| __s.cap) as u64)
                    .wrapping_mul((8usize as u64)) as usize),
            )
            .reinterpret_cast::<Ptr<i8>>();
            field!(anon_0::c(field_ptr!(c, u)), keys).write(__rhs);
        }
    }
    if !(k).is_null() {
        elem!(
            anon_0::c(field_ptr!(c, u)).with(|__s| __s.keys.clone()),
            anon_0::c(field_ptr!(c, u)).with(|__s| __s.len)
        )
        .write((k).clone());
    }
    elem!(
        anon_0::c(field_ptr!(c, u)).with(|__s| __s.items.clone()),
        field!(anon_0::c(field_ptr!(c, u)), len).with_mut(|__v| __v.postfix_inc())
    )
    .write((v).clone());
}
pub fn str_7(mut p: Ptr<parser_struct>) -> Ptr<i8> {
    if (((p.with(|__s| __s.p.clone()).read()) as i32) != ('\"' as i32)) {
        ({
            fail_2(
                (p).clone(),
                Ptr::<i8>::from_string_literal(b"expected string near \'%.5s\'"),
                Box::new([(p.with(|__s| __s.p.clone())).into()]),
            )
        });
        return Ptr::<i8>::null();
    }
    let mut s: Ptr<i8> = field!(p, p).with_mut(|__v| __v.prefix_inc().clone());
    let mut n: usize = 0_usize;
    'loop_: while ((((p.with(|__s| __s.p.clone()).read()) as i32) != 0)
        && (((p.with(|__s| __s.p.clone()).read()) as i32) != ('\"' as i32)))
    {
        if (((p.with(|__s| __s.p.clone()).read()) as i32) == ('\\' as i32)) {
            field!(p, p).with_mut(|__v| __v.postfix_inc());
        }
        field!(p, p).with_mut(|__v| __v.postfix_inc());
        n.postfix_inc();
    }
    let mut out: Ptr<i8> = libcc2rs::c_malloc(((n).wrapping_add(1_usize))).reinterpret_cast::<i8>();
    let mut w: Ptr<i8> = (out).clone();
    'loop_: while ({ (s).clone() } < { p.with(|__s| __s.p.clone()) }) {
        'for_body: {
            if (((s.read()) as i32) == ('\\' as i32)) {
                switch!(match (((*s.prefix_inc()).read()) as i32) {
                    __v if __v == ('n' as i32) => {
                        w.postfix_inc().write((('\n' as i32) as i8));
                        break;
                    }
                    __v if __v == ('t' as i32) => {
                        w.postfix_inc().write((('\t' as i32) as i8));
                        break;
                    }
                    _ => {
                        w.postfix_inc().write((s.read()));
                    }
                });
            } else {
                w.postfix_inc().write((s.read()));
            }
        }
        s.postfix_inc();
    }
    w.write(0_i8);
    field!(p, p).with_mut(|__v| __v.postfix_inc());
    return out;
}
pub fn value_8(mut p: Ptr<parser_struct>) -> Ptr<json> {
    let j: Value<Ptr<json>> = Rc::new(RefCell::new(Ptr::<json>::null()));
    let c: Value<i8> = Rc::new(RefCell::new(0_i8));
    goto_block!({
        '__entry: {
            ({ ws_4((p).clone()) });
            if (field!(p, depth).with_mut(|__v| __v.prefix_inc().clone()) > 16) {
                return ({ fail_2(p, Ptr::<i8>::from_string_literal(b"too deep"), Box::new([])) });
            }
            *j.borrow_mut() = Ptr::<json>::null();
            *c.borrow_mut() = (p.with(|__s| __s.p.clone()).read());
            if (((*c.borrow()) as i32) == ('\"' as i32)) {
                let mut s: Ptr<i8> = ({ str_7((p).clone()) });
                if !(s).is_null() {
                    let __rhs = ({ mk_3(jtype_enum_J_STR) });
                    (*j.borrow_mut()) = __rhs;
                    anon_0::s(field_ptr!((*j.borrow()), u)).write((s).clone());
                }
            } else if ((((*c.borrow()) as i32) == ('[' as i32))
                || (((*c.borrow()) as i32) == ('{' as i32)))
            {
                let mut close: i8 = (if (((*c.borrow()) as i32) == ('[' as i32)) {
                    (']' as i32)
                } else {
                    ('}' as i32)
                } as i8);
                let __rhs = ({
                    mk_3(
                        ((if (((*c.borrow()) as i32) == ('[' as i32)) {
                            (jtype_enum_J_ARR as i32)
                        } else {
                            (jtype_enum_J_OBJ as i32)
                        }) as jtype_enum),
                    )
                });
                (*j.borrow_mut()) = __rhs;
                field!(p, p).with_mut(|__v| __v.postfix_inc());
                ({ ws_4((p).clone()) });
                if ({ ((p.with(|__s| __s.p.clone()).read()) as i32) } == { (close as i32) }) {
                    field!(p, p).with_mut(|__v| __v.postfix_inc());
                } else {
                    'loop_: while true {
                        let mut k: Ptr<i8> = Ptr::<i8>::null();
                        ({ ws_4((p).clone()) });
                        if ((close as i32) == ('}' as i32)) {
                            k = ({ str_7((p).clone()) });
                            if !(!(k).is_null()) {
                                goto!('bad);
                            }
                            ({ ws_4((p).clone()) });
                            if (((field!(p, p).with_mut(|__v| __v.postfix_inc()).read()) as i32)
                                != (':' as i32))
                            {
                                libcc2rs::c_free(((k).to_any()));
                                ({
                                    fail_2(
                                        (p).clone(),
                                        Ptr::<i8>::from_string_literal(b"expected \':\'"),
                                        Box::new([]),
                                    )
                                });
                                goto!('bad);
                            }
                        }
                        let mut v: Ptr<json> = ({ value_8((p).clone()) });
                        if !(!(v).is_null()) {
                            libcc2rs::c_free(((k).to_any()));
                            goto!('bad);
                        }
                        ({ push_6({ (*j.borrow()).clone() }, (k).clone(), (v).clone()) });
                        ({ ws_4((p).clone()) });
                        if (((p.with(|__s| __s.p.clone()).read()) as i32) == (',' as i32)) {
                            field!(p, p).with_mut(|__v| __v.postfix_inc());
                            continue 'loop_;
                        }
                        if ({ ((p.with(|__s| __s.p.clone()).read()) as i32) } == { (close as i32) })
                        {
                            field!(p, p).with_mut(|__v| __v.postfix_inc());
                            break;
                        }
                        ({
                            fail_2(
                                (p).clone(),
                                Ptr::<i8>::from_string_literal(b"expected \',\' or \'%c\'"),
                                Box::new([(close as i32).into()]),
                            )
                        });
                        goto!('bad);
                    }
                }
            } else if ((!({
                let mut __it1 = (p.with(|__s| __s.p.clone()))
                    .to_c_string_iterator()
                    .take((4_usize));
                let mut __it2 = (Ptr::<i8>::from_string_literal(b"true"))
                    .to_c_string_iterator()
                    .take((4_usize));
                loop {
                    let __c1 = __it1.next();
                    let __c2 = __it2.next();
                    if __c1 != __c2 {
                        break (__c1.unwrap_or(0) as u8 as i32) - (__c2.unwrap_or(0) as u8 as i32);
                    }
                    if __c1.is_none() {
                        break 0;
                    }
                }
            } != 0))
                || (!({
                    let mut __it1 = (p.with(|__s| __s.p.clone()))
                        .to_c_string_iterator()
                        .take((4_usize));
                    let mut __it2 = (Ptr::<i8>::from_string_literal(b"null"))
                        .to_c_string_iterator()
                        .take((4_usize));
                    loop {
                        let __c1 = __it1.next();
                        let __c2 = __it2.next();
                        if __c1 != __c2 {
                            break (__c1.unwrap_or(0) as u8 as i32)
                                - (__c2.unwrap_or(0) as u8 as i32);
                        }
                        if __c1.is_none() {
                            break 0;
                        }
                    }
                } != 0)))
            {
                let __rhs = ({
                    mk_3(
                        ((if (((*c.borrow()) as i32) == ('t' as i32)) {
                            (jtype_enum_J_BOOL as i32)
                        } else {
                            (jtype_enum_J_NULL as i32)
                        }) as jtype_enum),
                    )
                });
                (*j.borrow_mut()) = __rhs;
                anon_0::b(field_ptr!((*j.borrow()), u))
                    .write({ (((*c.borrow()) as i32) == ('t' as i32)) });
                {
                    let _ptr = field!(p, p);
                    _ptr.write(_ptr.read() + 4)
                };
            } else if !({
                let mut __it1 = (p.with(|__s| __s.p.clone()))
                    .to_c_string_iterator()
                    .take((5_usize));
                let mut __it2 = (Ptr::<i8>::from_string_literal(b"false"))
                    .to_c_string_iterator()
                    .take((5_usize));
                loop {
                    let __c1 = __it1.next();
                    let __c2 = __it2.next();
                    if __c1 != __c2 {
                        break (__c1.unwrap_or(0) as u8 as i32) - (__c2.unwrap_or(0) as u8 as i32);
                    }
                    if __c1.is_none() {
                        break 0;
                    }
                }
            } != 0)
            {
                let __rhs = ({ mk_3(jtype_enum_J_BOOL) });
                (*j.borrow_mut()) = __rhs;
                {
                    let _ptr = field!(p, p);
                    _ptr.write(_ptr.read() + 5)
                };
            } else {
                let end: Value<Ptr<i8>> = Rc::new(RefCell::new(Ptr::<i8>::null()));
                let mut d: f64 =
                    libcc2rs::c_strtod((p.with(|__s| __s.p.clone())), (end.as_pointer()));
                if ({ (*end.borrow()).clone() } == { p.with(|__s| __s.p.clone()) }) {
                    return ({
                        fail_2(
                            p,
                            Ptr::<i8>::from_string_literal(b"unexpected \'%c\' (%d)"),
                            Box::new([
                                ((*c.borrow()) as i32).into(),
                                ((*c.borrow()) as i32).into(),
                            ]),
                        )
                    });
                }
                let __rhs = ({ mk_3(jtype_enum_J_NUM) });
                (*j.borrow_mut()) = __rhs;
                anon_0::n(field_ptr!((*j.borrow()), u)).write(d);
                field!(p, p).write({ (*end.borrow()).clone() });
            }
            field!(p, depth).with_mut(|__v| __v.postfix_dec());
            return (*j.borrow()).clone();
        }
        'bad: {
            ({ jfree_5({ (*j.borrow()).clone() }) });
            return Ptr::<json>::null();
        }
    });
    panic!("ub: non-void function does not return a value")
}
pub fn out_9(mut buf: Ptr<i8>, mut n: usize, mut j: Ptr<json>) -> i32 {
    let mut w: i32 = 0;
    switch!(match (j.with(|__s| __s.type_) as u32) {
        __v if __v == ((jtype_enum_J_NULL as i32) as u32) => {
            w += {
                let mut __tmp_0 = {
                    if !(buf).is_null() {
                        buf.offset((w) as isize)
                    } else {
                        Ptr::<i8>::null()
                    }
                };
                let mut __tmp_1 = {
                    if !(buf).is_null() {
                        (n).wrapping_sub((w as usize))
                    } else {
                        0_usize
                    }
                };
                let __b = (Ptr::<i8>::from_string_literal(b"null"))
                    .with_c_bytes(|__fmt| libcc2rs::format_c(__fmt, &Box::<[VaArg]>::from([])));
                if (__tmp_1) > 0 {
                    let __n = ::std::cmp::min(__b.len(), (__tmp_1) - 1);
                    (__tmp_0).write_c_bytes(&__b[..__n]);
                    elem!((__tmp_0), __n).write(0);
                }
                __b.len() as i32
            };
            break;
        }
        __v if __v == ((jtype_enum_J_BOOL as i32) as u32) => {
            w += {
                let mut __tmp_2 = {
                    if !(buf).is_null() {
                        buf.offset((w) as isize)
                    } else {
                        Ptr::<i8>::null()
                    }
                };
                let mut __tmp_3 = {
                    if !(buf).is_null() {
                        (n).wrapping_sub((w as usize))
                    } else {
                        0_usize
                    }
                };
                let __b = (Ptr::<i8>::from_string_literal(b"%s")).with_c_bytes(|__fmt| {
                    libcc2rs::format_c(
                        __fmt,
                        &Box::<[VaArg]>::from([(if (((anon_0::b(field_ptr!(j, u)).read()) as i32)
                            != 0)
                        {
                            Ptr::<i8>::from_string_literal(b"true")
                        } else {
                            Ptr::<i8>::from_string_literal(b"false")
                        })
                        .into()]),
                    )
                });
                if (__tmp_3) > 0 {
                    let __n = ::std::cmp::min(__b.len(), (__tmp_3) - 1);
                    (__tmp_2).write_c_bytes(&__b[..__n]);
                    elem!((__tmp_2), __n).write(0);
                }
                __b.len() as i32
            };
            break;
        }
        __v if __v == ((jtype_enum_J_NUM as i32) as u32) => {
            w += {
                let mut __tmp_4 = {
                    if !(buf).is_null() {
                        buf.offset((w) as isize)
                    } else {
                        Ptr::<i8>::null()
                    }
                };
                let mut __tmp_5 = {
                    if !(buf).is_null() {
                        (n).wrapping_sub((w as usize))
                    } else {
                        0_usize
                    }
                };
                let __b = (Ptr::<i8>::from_string_literal(b"%g")).with_c_bytes(|__fmt| {
                    libcc2rs::format_c(
                        __fmt,
                        &Box::<[VaArg]>::from([(anon_0::n(field_ptr!(j, u)).read()).into()]),
                    )
                });
                if (__tmp_5) > 0 {
                    let __n = ::std::cmp::min(__b.len(), (__tmp_5) - 1);
                    (__tmp_4).write_c_bytes(&__b[..__n]);
                    elem!((__tmp_4), __n).write(0);
                }
                __b.len() as i32
            };
            break;
        }
        __v if __v == ((jtype_enum_J_STR as i32) as u32) => {
            w += {
                let mut __tmp_6 = {
                    if !(buf).is_null() {
                        buf.offset((w) as isize)
                    } else {
                        Ptr::<i8>::null()
                    }
                };
                let mut __tmp_7 = {
                    if !(buf).is_null() {
                        (n).wrapping_sub((w as usize))
                    } else {
                        0_usize
                    }
                };
                let __b = (Ptr::<i8>::from_string_literal(b"\"%s\"")).with_c_bytes(|__fmt| {
                    libcc2rs::format_c(
                        __fmt,
                        &Box::<[VaArg]>::from([(anon_0::s(field_ptr!(j, u)).read()).into()]),
                    )
                });
                if (__tmp_7) > 0 {
                    let __n = ::std::cmp::min(__b.len(), (__tmp_7) - 1);
                    (__tmp_6).write_c_bytes(&__b[..__n]);
                    elem!((__tmp_6), __n).write(0);
                }
                __b.len() as i32
            };
            break;
        }
        _ => {
            w += {
                let mut __tmp_8 = {
                    if !(buf).is_null() {
                        buf.offset((w) as isize)
                    } else {
                        Ptr::<i8>::null()
                    }
                };
                let mut __tmp_9 = {
                    if !(buf).is_null() {
                        (n).wrapping_sub((w as usize))
                    } else {
                        0_usize
                    }
                };
                let __b = (Ptr::<i8>::from_string_literal(b"%c")).with_c_bytes(|__fmt| {
                    libcc2rs::format_c(
                        __fmt,
                        &Box::<[VaArg]>::from([(if ((j.with(|__s| __s.type_) as u32)
                            == ((jtype_enum_J_ARR as i32) as u32))
                        {
                            ('[' as i32)
                        } else {
                            ('{' as i32)
                        })
                        .into()]),
                    )
                });
                if (__tmp_9) > 0 {
                    let __n = ::std::cmp::min(__b.len(), (__tmp_9) - 1);
                    (__tmp_8).write_c_bytes(&__b[..__n]);
                    elem!((__tmp_8), __n).write(0);
                }
                __b.len() as i32
            };
            {
                let mut i: usize = 0_usize;
                'loop_: while ({ i } < { anon_0::c(field_ptr!(j, u)).with(|__s| __s.len) }) {
                    'for_body: {
                        if (i != 0) {
                            w += {
                                let mut __tmp_10 = {
                                    if !(buf).is_null() {
                                        buf.offset((w) as isize)
                                    } else {
                                        Ptr::<i8>::null()
                                    }
                                };
                                let mut __tmp_11 = {
                                    if !(buf).is_null() {
                                        (n).wrapping_sub((w as usize))
                                    } else {
                                        0_usize
                                    }
                                };
                                let __b =
                                    (Ptr::<i8>::from_string_literal(b",")).with_c_bytes(|__fmt| {
                                        libcc2rs::format_c(__fmt, &Box::<[VaArg]>::from([]))
                                    });
                                if (__tmp_11) > 0 {
                                    let __n = ::std::cmp::min(__b.len(), (__tmp_11) - 1);
                                    (__tmp_10).write_c_bytes(&__b[..__n]);
                                    elem!((__tmp_10), __n).write(0);
                                }
                                __b.len() as i32
                            };
                        }
                        if ((j.with(|__s| __s.type_) as u32) == ((jtype_enum_J_OBJ as i32) as u32))
                        {
                            w += {
                                let mut __tmp_12 = {
                                    if !(buf).is_null() {
                                        buf.offset((w) as isize)
                                    } else {
                                        Ptr::<i8>::null()
                                    }
                                };
                                let mut __tmp_13 = {
                                    if !(buf).is_null() {
                                        (n).wrapping_sub((w as usize))
                                    } else {
                                        0_usize
                                    }
                                };
                                let __b = (Ptr::<i8>::from_string_literal(b"\"%s\":"))
                                    .with_c_bytes(|__fmt| {
                                        libcc2rs::format_c(
                                            __fmt,
                                            &Box::<[VaArg]>::from([(elem!(
                                                anon_0::c(field_ptr!(j, u))
                                                    .with(|__s| __s.keys.clone()),
                                                i
                                            )
                                            .read())
                                            .into()]),
                                        )
                                    });
                                if (__tmp_13) > 0 {
                                    let __n = ::std::cmp::min(__b.len(), (__tmp_13) - 1);
                                    (__tmp_12).write_c_bytes(&__b[..__n]);
                                    elem!((__tmp_12), __n).write(0);
                                }
                                __b.len() as i32
                            };
                        }
                        w += ({
                            out_9(
                                if !(buf).is_null() {
                                    buf.offset((w) as isize)
                                } else {
                                    Ptr::<i8>::null()
                                },
                                if !(buf).is_null() {
                                    (n).wrapping_sub((w as usize))
                                } else {
                                    0_usize
                                },
                                (elem!(
                                    anon_0::c(field_ptr!(j, u)).with(|__s| __s.items.clone()),
                                    i
                                )
                                .read()),
                            )
                        });
                    }
                    i.postfix_inc();
                }
            }
            w += {
                let mut __tmp_14 = {
                    if !(buf).is_null() {
                        buf.offset((w) as isize)
                    } else {
                        Ptr::<i8>::null()
                    }
                };
                let mut __tmp_15 = {
                    if !(buf).is_null() {
                        (n).wrapping_sub((w as usize))
                    } else {
                        0_usize
                    }
                };
                let __b = (Ptr::<i8>::from_string_literal(b"%c")).with_c_bytes(|__fmt| {
                    libcc2rs::format_c(
                        __fmt,
                        &Box::<[VaArg]>::from([(if ((j.with(|__s| __s.type_) as u32)
                            == ((jtype_enum_J_ARR as i32) as u32))
                        {
                            (']' as i32)
                        } else {
                            ('}' as i32)
                        })
                        .into()]),
                    )
                });
                if (__tmp_15) > 0 {
                    let __n = ::std::cmp::min(__b.len(), (__tmp_15) - 1);
                    (__tmp_14).write_c_bytes(&__b[..__n]);
                    elem!((__tmp_14), __n).write(0);
                }
                __b.len() as i32
            };
        }
    });
    return w;
}
pub fn cmp_10(mut a: AnyPtr, mut b: AnyPtr) -> i32 {
    let mut x: Ptr<Ptr<json>> = a.reinterpret_cast::<Ptr<json>>();
    let mut y: Ptr<Ptr<json>> = b.reinterpret_cast::<Ptr<json>>();
    let mut d: f64 = ({ (anon_0::n(field_ptr!((x.read()), u)).read()) } - {
        (anon_0::n(field_ptr!((y.read()), u)).read())
    });
    return (((d > 0_f64) as i32) - ((d < 0_f64) as i32));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let tests: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Ptr::<i8>::from_string_literal(
            b"{\"a\": [3, 1.5, -2e2], \"b\": {\"c\": null, \"d\": true}, \"e\": \"x\\ty\"}",
        ),
        Ptr::<i8>::from_string_literal(b"[]"),
        Ptr::<i8>::from_string_literal(b"[1, 2"),
        Ptr::<i8>::from_string_literal(b"{\"k\" 1}"),
        Ptr::<i8>::from_string_literal(b"?"),
        Ptr::<i8>::from_string_literal(b"[[[[[[[[[[[[[[[[[1]]]]]]]]]]]]]]]]]"),
        Ptr::<i8>::from_string_literal(b"[false,{}]"),
    ])));
    {
        let mut i: usize = 0_usize;
        'loop_: while (i < (56usize as usize).wrapping_div((8usize as usize))) {
            'for_body: {
                let p: Value<parser_struct> = Rc::new(RefCell::new(parser_struct {
                    p: ((*tests.borrow())[(i) as usize]).clone(),
                    err: Box::<[_]>::from([0; 64]),
                    depth: 0_i32,
                }));
                let mut j: Ptr<json> = ({ value_8((p.as_pointer())) });
                if !(!(j).is_null()) {
                    printf!(b"error: %s\n", array_field_ptr!(p.as_pointer(), err));
                    break 'for_body;
                }
                if ((j.with(|__s| __s.type_) as u32) == ((jtype_enum_J_OBJ as i32) as u32)) {
                    {
                        let mut __tmp_16 = {
                            anon_0::c(field_ptr!(
                                (elem!(
                                    anon_0::c(field_ptr!(j, u)).with(|__s| __s.items.clone()),
                                    0
                                )
                                .read()),
                                u
                            ))
                            .with(|__s| __s.len)
                        };
                        let __base = ((anon_0::c(field_ptr!(
                            (elem!(anon_0::c(field_ptr!(j, u)).with(|__s| __s.items.clone()), 0)
                                .read()),
                            u
                        ))
                        .with(|__s| __s.items.clone()))
                        .to_any())
                        .reinterpret_cast::<u8>();
                        for __i in 0..(__tmp_16) {
                            let mut __min = __i;
                            for __j in (__i + 1)..(__tmp_16) {
                                if (FnPtr::<fn(AnyPtr, AnyPtr) -> i32>::new(cmp_10)).call(
                                    __base.offset(__j * (8usize)).to_any(),
                                    __base.offset(__min * (8usize)).to_any(),
                                ) < 0
                                {
                                    __min = __j;
                                }
                            }
                            if __min != __i {
                                for __b in 0..(8usize) {
                                    let __x = __base.offset(__i * (8usize) + __b).read();
                                    let __y = __base.offset(__min * (8usize) + __b).read();
                                    elem!(__base, __i * (8usize) + __b).write(__y);
                                    elem!(__base, __min * (8usize) + __b).write(__x);
                                }
                            }
                        }
                    };
                }
                let mut n: i32 = ({ out_9(Ptr::<i8>::null(), 0_usize, (j).clone()) });
                let mut b: Ptr<i8> =
                    libcc2rs::c_malloc(((n + 1) as usize)).reinterpret_cast::<i8>();
                ({ out_9((b).clone(), ((n + 1) as usize), (j).clone()) });
                printf!(b"%d %s\n", n, (b).clone());
                libcc2rs::c_free(((b).to_any()));
                ({ jfree_5((j).clone()) });
            }
            i.postfix_inc();
        }
    }
    return 0;
}
pub fn __cpp2rust_init_globals() {}
