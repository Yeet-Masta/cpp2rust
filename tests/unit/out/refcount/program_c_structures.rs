extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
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
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct list_head {
    #[offset(0)]
    #[byte_size(8)]
    pub next: Ptr<list_head>,
    #[offset(8)]
    #[byte_size(8)]
    pub prev: Ptr<list_head>,
}
pub fn list_add_tail_0(mut n: Ptr<list_head>, mut h: Ptr<list_head>) {
    field!(n, prev).write(h.with(|__s| __s.prev.clone()));
    field!(n, next).write((h).clone());
    field!(h.with(|__s| __s.prev.clone()), next).write((n).clone());
    field!(h, prev).write((n).clone());
}
pub fn list_del_1(mut e: Ptr<list_head>) {
    field!(e.with(|__s| __s.prev.clone()), next).write(e.with(|__s| __s.next.clone()));
    field!(e.with(|__s| __s.next.clone()), prev).write(e.with(|__s| __s.prev.clone()));
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(48)]
pub struct task {
    #[offset(0)]
    pub id: i32,
    #[offset(4)]
    #[byte_size(16)]
    #[array_len(16)]
    pub name: Box<[i8]>,
    #[offset(24)]
    #[byte_size(16)]
    pub node: list_head,
    #[offset(40)]
    #[bits(320, 4)]
    pub prio: u32,
    #[offset(40)]
    #[bits(324, 2)]
    pub state: u32,
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(24)]
pub struct rb {
    #[offset(0)]
    #[byte_size(8)]
    pub l: Ptr<rb>,
    #[offset(8)]
    #[byte_size(8)]
    pub r: Ptr<rb>,
    #[offset(16)]
    pub h: i32,
    #[offset(20)]
    #[byte_size(1)]
    #[array_len(1)]
    pub key: Box<[i8]>,
}
pub fn h_2(mut n: Ptr<rb>) -> i32 {
    return if !(n).is_null() {
        n.with(|__s| __s.h)
    } else {
        0
    };
}
pub fn up_3(mut n: Ptr<rb>) {
    let mut a: i32 = ({ h_2(n.with(|__s| __s.l.clone())) });
    let mut b: i32 = ({ h_2(n.with(|__s| __s.r.clone())) });
    field!(n, h).write(((if (a > b) { a } else { b }) + 1));
}
pub fn rotr_4(mut y: Ptr<rb>) -> Ptr<rb> {
    let mut x: Ptr<rb> = y.with(|__s| __s.l.clone());
    field!(y, l).write(x.with(|__s| __s.r.clone()));
    field!(x, r).write((y).clone());
    ({ up_3((y).clone()) });
    ({ up_3((x).clone()) });
    return x;
}
pub fn rotl_5(mut x: Ptr<rb>) -> Ptr<rb> {
    let mut y: Ptr<rb> = x.with(|__s| __s.r.clone());
    field!(x, r).write(y.with(|__s| __s.l.clone()));
    field!(y, l).write((x).clone());
    ({ up_3((x).clone()) });
    ({ up_3((y).clone()) });
    return y;
}
pub fn ins_6(mut n: Ptr<rb>, mut k: Ptr<i8>) -> Ptr<rb> {
    if !(!(n).is_null()) {
        n = libcc2rs::c_malloc(
            ((24usize as usize).wrapping_add((k).to_c_string_iterator().count())),
        )
        .reinterpret_cast::<rb>();
        let __rhs = {
            field!(n, r).write(Ptr::<rb>::null());
            n.with(|__s| __s.r.clone())
        };
        field!(n, l).write(__rhs);
        field!(n, h).write(1);
        {
            let mut __tmp_0 = { array_field_ptr!(n, key) };
            let mut __s = (k).to_c_u8_bytes();
            __s.push(0);
            (__tmp_0).write_c_bytes(&__s);
            ((__tmp_0).clone())
        };
        return n;
    }
    let mut c: i32 = {
        let mut __it1 = (k).to_c_string_iterator();
        let mut __it2 = (array_field_ptr!(n, key)).to_c_string_iterator();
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
    };
    if (c < 0) {
        let __rhs = ({ ins_6(n.with(|__s| __s.l.clone()), (k).clone()) });
        field!(n, l).write(__rhs);
    } else if (c > 0) {
        let __rhs = ({ ins_6(n.with(|__s| __s.r.clone()), (k).clone()) });
        field!(n, r).write(__rhs);
    } else {
        return n;
    }
    ({ up_3((n).clone()) });
    let mut b: i32 =
        ({ ({ h_2(n.with(|__s| __s.l.clone())) }) } - { ({ h_2(n.with(|__s| __s.r.clone())) }) });
    if (b > 1) {
        if ({
            let mut __it1 = (k).to_c_string_iterator();
            let mut __it2 =
                (array_field_ptr!(n.with(|__s| __s.l.clone()), key)).to_c_string_iterator();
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
        } > 0)
        {
            let __rhs = ({ rotl_5(n.with(|__s| __s.l.clone())) });
            field!(n, l).write(__rhs);
        }
        return ({ rotr_4(n) });
    }
    if (b < -1_i32) {
        if ({
            let mut __it1 = (k).to_c_string_iterator();
            let mut __it2 =
                (array_field_ptr!(n.with(|__s| __s.r.clone()), key)).to_c_string_iterator();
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
        } < 0)
        {
            let __rhs = ({ rotr_4(n.with(|__s| __s.r.clone())) });
            field!(n, r).write(__rhs);
        }
        return ({ rotl_5(n) });
    }
    return n;
}
pub fn walk_7(mut n: Ptr<rb>, mut f: FnPtr<fn(Ptr<i8>, AnyPtr)>, mut ctx: AnyPtr) {
    if !(!(n).is_null()) {
        return;
    }
    ({ walk_7(n.with(|__s| __s.l.clone()), (f).clone(), (ctx).clone()) });
    ({ f.call(array_field_ptr!(n, key), (ctx).clone()) });
    ({ walk_7(n.with(|__s| __s.r.clone()), (f).clone(), (ctx).clone()) });
}
pub fn drop_8(mut n: Ptr<rb>) {
    if !(n).is_null() {
        ({ drop_8(n.with(|__s| __s.l.clone())) });
        ({ drop_8(n.with(|__s| __s.r.clone())) });
        libcc2rs::c_free(((n).to_any()));
    }
}
pub fn cat_9(mut k: Ptr<i8>, mut c: AnyPtr) {
    {
        let mut __tmp_1 = { c.reinterpret_cast::<i8>() };
        let mut __s = (k).to_c_u8_bytes();
        __s.push(0);
        (__tmp_1).offset((__tmp_1).c_str_len()).write_c_bytes(&__s);
        ((__tmp_1).clone())
    };
    {
        let mut __tmp_2 = { c.reinterpret_cast::<i8>() };
        let mut __s = (Ptr::<i8>::from_string_literal(b" ")).to_c_u8_bytes();
        __s.push(0);
        (__tmp_2).offset((__tmp_2).c_str_len()).write_c_bytes(&__s);
        ((__tmp_2).clone())
    };
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(24)]
pub struct buf_struct {
    #[offset(0)]
    #[byte_size(8)]
    pub b: Ptr<u8>,
    #[offset(8)]
    pub len: usize,
    #[offset(16)]
    pub cap: usize,
}
pub fn put_10(mut b: Ptr<buf_struct>, mut p: AnyPtr, mut n: usize) {
    if ({ (b.with(|__s| __s.len)).wrapping_add(n) } > { b.with(|__s| __s.cap) }) {
        field!(b, cap).write(((b.with(|__s| __s.cap)).wrapping_add(n)).wrapping_mul(2_usize));
        let __rhs = libcc2rs::c_realloc(
            ((b.with(|__s| __s.b.clone())).to_any()),
            (b.with(|__s| __s.cap)),
        )
        .reinterpret_cast::<u8>();
        field!(b, b).write(__rhs);
        assert!((!(b.with(|__s| __s.b.clone())).is_null()));
    }
    {
        let mut __tmp_3 = {
            (b.with(|__s| __s.b.clone())
                .offset((b.with(|__s| __s.len)) as isize))
            .to_any()
        };
        (__tmp_3).memcpy(&(p), (n));
        ((__tmp_3).clone())
    };
    field!(b, len).write({ (b.with(|__s| __s.len)).wrapping_add(n) });
}
pub fn put32_11(mut b: Ptr<buf_struct>, mut v: u32) {
    let t: Value<Box<[u8]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        ((v >> 24) as u8),
        ((v >> 16) as u8),
        ((v >> 8) as u8),
        (v as u8),
    ])));
    ({
        put_10(
            (b).clone(),
            (t.decay()).to_any(),
            ::std::mem::size_of::<[u8; 4]>(),
        )
    });
}
pub fn get32_12(mut p: Ptr<Ptr<u8>>) -> u32 {
    let mut v: u32 = ((((((elem!((p.read()), 0).read()) as u32) << 24)
        | ((((elem!((p.read()), 1).read()) as i32) << 16) as u32))
        | ((((elem!((p.read()), 2).read()) as i32) << 8) as u32))
        | ((elem!((p.read()), 3).read()) as u32));
    {
        let _ptr = p.clone();
        _ptr.write(_ptr.read() + 4)
    };
    return v;
}
pub fn strcasecmp_like_13(mut a: Ptr<i8>, mut b: Ptr<i8>) -> i32 {
    'loop_: while ((((a.read()) as i32) != 0)
        && ({ (((a.read()) as i32) | 32) } == { (((b.read()) as i32) | 32) }))
    {
        {
            a.postfix_inc();
            b.postfix_inc()
        };
    }
    return ({ (((a.read()) as i32) | 32) } - { (((b.read()) as i32) | 32) });
}
#[derive(VaArg, FnPtrArg, Trivial, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(4)]
pub struct anon_14 {
    #[offset(0)]
    #[byte_size(4)]
    #[array_len(4)]
    __bytes: Box<[u8]>,
}
impl anon_14 {
    pub fn f(this: Ptr<Self>) -> Ptr<f32> {
        this.reinterpret_cast()
    }
    pub fn u(this: Ptr<Self>) -> Ptr<u32> {
        this.reinterpret_cast()
    }
}
libcc2rs::shared_static!(
    pub static pun_15: Value<anon_14> = <Value<anon_14>>::default();
);
libcc2rs::shared_static!(
    pub static cmps_16: Value<Box<[FnPtr<fn(Ptr<i8>, Ptr<i8>) -> i32>]>> =
        Rc::new(RefCell::new(Box::<[_]>::from([
            FnPtr::<fn(Ptr<i8>, Ptr<i8>) -> i32>::new(strcmp_pointer_17),
            FnPtr::<fn(Ptr<i8>, Ptr<i8>) -> i32>::new(strcasecmp_like_13),
        ])));
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let q: Value<list_head> = <Value<list_head>>::default();
    let ts: Value<Box<[task]>> = Rc::new(RefCell::new(
        (0..4).map(|_| <task>::default()).collect::<Box<[task]>>(),
    ));
    let p: Value<Ptr<list_head>> = Rc::new(RefCell::new(Ptr::<list_head>::null()));
    let r: Value<Ptr<rb>> = Rc::new(RefCell::new(Ptr::<rb>::null()));
    let words: Value<Box<[i8]>> =
        Rc::new(RefCell::new((0..44).map(|_| 0_i8).collect::<Box<[i8]>>()));
    let o: Value<Box<[i8]>> = Rc::new(RefCell::new((0..64).map(|_| 0_i8).collect::<Box<[i8]>>()));
    let b: Value<buf_struct> = <Value<buf_struct>>::default();
    let c: Value<Ptr<u8>> = Rc::new(RefCell::new(Ptr::<u8>::null()));
    let a1: Value<u32> = Rc::new(RefCell::new(0_u32));
    let a2: Value<u32> = Rc::new(RefCell::new(0_u32));
    let fibn: Value<i32> = Rc::new(RefCell::new(0_i32));
    let m: Value<Box<[Box<[i32]>]>> = Rc::new(RefCell::new(
        (0..2)
            .map(|_| (0..3).map(|_| 0_i32).collect::<Box<[i32]>>())
            .collect::<Box<[Box<[i32]>]>>(),
    ));
    let row: Value<Ptr<Box<[i32]>>> = Rc::new(RefCell::new(Ptr::<Box<[i32]>>::null()));
    goto_block!({
        '__entry: {
            let __rhs = {
                field!((q.as_pointer()), prev).write((q.as_pointer()));
                (q.as_pointer()).with(|__s| __s.prev.clone())
            };
            field!((q.as_pointer()), next).write(__rhs);
            {
                let mut i: i32 = 0;
                'loop_: while (i < 4) {
                    'for_body: {
                        (*ts.borrow_mut())[(i) as usize] = task {
                            id: i,
                            name: Box::<[_]>::from([0; 16]),
                            node: <list_head>::default(),
                            prio: (((i * 5) as u32) & 0xf),
                            state: ((i as u32) & 0x3),
                        };
                        {
                            let mut __tmp_4 = { array_field_ptr!(ts.decay().offset(i), name) };
                            let __b = (Ptr::<i8>::from_string_literal(b"task-%02d")).with_c_bytes(
                                |__fmt| {
                                    libcc2rs::format_c(__fmt, &Box::<[VaArg]>::from([(i).into()]))
                                },
                            );
                            if (::std::mem::size_of::<[i8; 16]>()) > 0 {
                                let __n = ::std::cmp::min(
                                    __b.len(),
                                    (::std::mem::size_of::<[i8; 16]>()) - 1,
                                );
                                (__tmp_4).write_c_bytes(&__b[..__n]);
                                elem!((__tmp_4), __n).write(0);
                            }
                            __b.len() as i32
                        };
                        ({
                            list_add_tail_0(
                                (field_ptr!(ts.decay().offset(i), node)),
                                (q.as_pointer()),
                            )
                        });
                    }
                    i.postfix_inc();
                }
            }
            ({ list_del_1((field_ptr!(ts.decay().offset(1), node))) });
            (*p.borrow_mut()) = (q.as_pointer()).with(|__s| __s.next.clone());
            'loop_: while ({ (*p.borrow()).clone() } != { (q.as_pointer()) }) {
                'for_body: {
                    let mut t: Ptr<task> = (((*p.borrow())
                        .reinterpret_cast::<i8>()
                        .offset(-((24_usize) as isize)))
                    .reinterpret_cast::<task>());
                    printf!(
                        b"%s:%u:%u ",
                        array_field_ptr!(t, name),
                        (t.with(|__s| __s.prio) as i32),
                        (t.with(|__s| __s.state) as i32)
                    );
                }
                (*p.borrow_mut()) = { (*p.borrow()).with(|__s| __s.next.clone()) };
            }
            {
                let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_u8_bytes();
                __bytes.push(b'\n');
                match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                    true => 0,
                    false => -1,
                }
            };
            *r.borrow_mut() = Ptr::<rb>::null();
            *words.borrow_mut() =
                i8::array_from_literal(b"the quick brown fox jumps over the lazy dog\0");
            {
                let s: Value<Ptr<i8>> = Rc::new(RefCell::new(Ptr::<i8>::null()));
                let mut w: Ptr<i8> = libcc2rs::c_strtok_r(
                    (words.decay()),
                    (Ptr::<i8>::from_string_literal(b" ")),
                    (s.as_pointer()),
                );
                'loop_: while !(w).is_null() {
                    'for_body: {
                        let __rhs = ({ ins_6({ (*r.borrow()).clone() }, (w).clone()) });
                        (*r.borrow_mut()) = __rhs;
                    }
                    w = libcc2rs::c_strtok_r(
                        (Ptr::<i8>::null()),
                        (Ptr::<i8>::from_string_literal(b" ")),
                        (s.as_pointer()),
                    );
                }
            }
            *o.borrow_mut() = vec![0i8; 64].into_boxed_slice();
            ({
                walk_7(
                    { (*r.borrow()).clone() },
                    FnPtr::<fn(Ptr<i8>, AnyPtr)>::new(cat_9),
                    (o.decay()).to_any(),
                )
            });
            printf!(b"%s%d\n", o.decay(), (*r.borrow()).with(|__s| __s.h));
            ({ drop_8({ (*r.borrow()).clone() }) });
            *b.borrow_mut() = buf_struct {
                b: Ptr::<u8>::null(),
                len: 0_usize,
                cap: 0_usize,
            };
            ({ put32_11((b.as_pointer()), 3735928559_u32) });
            ({ put32_11((b.as_pointer()), 42_u32) });
            ({
                put_10(
                    (b.as_pointer()),
                    (Ptr::<i8>::from_string_literal(b"hi")).to_any(),
                    3_usize,
                )
            });
            *c.borrow_mut() = { (*b.borrow()).b.clone() };
            *a1.borrow_mut() = ({ get32_12((c.as_pointer())) });
            *a2.borrow_mut() = ({ get32_12((c.as_pointer())) });
            printf!(
                b"%08x %u %s %zu\n",
                (*a1.borrow()),
                (*a2.borrow()),
                (*c.borrow()).reinterpret_cast::<i8>(),
                { (*b.borrow()).len }
            );
            libcc2rs::c_free((({ (*b.borrow()).b.clone() }).to_any()));
            anon_14::f(pun_15.with(|v| v.as_pointer())).write(1.5_f32);
            printf!(
                b"%#x %d\n",
                (anon_14::u(pun_15.with(|v| v.as_pointer())).read()),
                (({
                    ({
                        let __idx0 = (0) as usize;
                        cmps_16.with(|rc| rc.borrow()[__idx0].clone())
                    })
                    .call(
                        Ptr::<i8>::from_string_literal(b"a"),
                        Ptr::<i8>::from_string_literal(b"a"),
                    )
                }) + ({
                    ({
                        let __idx0 = (1) as usize;
                        cmps_16.with(|rc| rc.borrow()[__idx0].clone())
                    })
                    .call(
                        Ptr::<i8>::from_string_literal(b"A"),
                        Ptr::<i8>::from_string_literal(b"a"),
                    )
                }))
            );
            *fibn.borrow_mut() = 0;
            {
                let mut i: i32 = 0;
                'loop_: while (i < 20) {
                    'for_body: {
                        (*fibn.borrow_mut()) = {
                            (*memo_18.with(Value::clone).borrow_mut())[(i) as usize] = if (i < 2) {
                                i
                            } else {
                                (({
                                    let __idx0 = (i - 1) as usize;
                                    memo_18.with(|rc| rc.borrow()[__idx0])
                                }) + ({
                                    let __idx0 = (i - 2) as usize;
                                    memo_18.with(|rc| rc.borrow()[__idx0])
                                }))
                            };
                            ({
                                let __idx0 = (i) as usize;
                                memo_18.with(|rc| rc.borrow()[__idx0])
                            })
                        };
                    }
                    i.postfix_inc();
                }
            }
            printf!(b"%d\n", (*fibn.borrow()));
            goto!('end);
        }
        'end: {
            *m.borrow_mut() = Box::<[_]>::from([
                Box::<[_]>::from([1, 2, 3]),
                Box::<[_]>::from([4, 0_i32, 0_i32]),
            ]);
            *row.borrow_mut() = m.decay();
            printf!(
                b"%d %d %zu\n",
                (elem!((*row.borrow()).offset((1) as isize).decay(), 0).read()),
                ((m.decay().offset((0) as isize)).read())[(2) as usize],
                (::std::mem::size_of::<[[i32; 3]; 2]>() as usize)
                    .wrapping_div((::std::mem::size_of::<[i32; 3]>() as usize))
            );
            return 0;
        }
    });
    panic!("ub: non-void function does not return a value")
}
libcc2rs::shared_static!(
    static memo_18: Value<Box<[i32]>> =
        Rc::new(RefCell::new((0..20).map(|_| 0_i32).collect::<Box<[i32]>>()));
);
pub fn strcmp_pointer_17(mut arg0: Ptr<i8>, mut arg1: Ptr<i8>) -> i32 {
    return {
        let mut __it1 = (arg0).to_c_string_iterator();
        let mut __it2 = (arg1).to_c_string_iterator();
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
    };
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {
    let _ = pun_15.with(|_| ());
    let _ = cmps_16.with(|_| ());
}
