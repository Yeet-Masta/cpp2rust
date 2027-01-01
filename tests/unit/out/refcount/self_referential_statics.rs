extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct list {
    #[offset(0)]
    #[byte_size(8)]
    pub next: Ptr<list>,
    #[offset(8)]
    #[byte_size(8)]
    pub prev: Ptr<list>,
}
thread_local!(
    pub static head_0: Value<list> = <Value<list> as ZeroInitialization>::zero_init();
);
fn __init_head_0() {
    {
        (field_ptr!((head_0.with(Value::clone).as_pointer()), next))
            .write((head_0.with(|v| v.as_pointer())));
        (field_ptr!((head_0.with(Value::clone).as_pointer()), prev))
            .write((head_0.with(|v| v.as_pointer())));
    };
}
thread_local!(
    pub static other_1: Value<list> = <Value<list> as ZeroInitialization>::zero_init();
);
fn __init_other_1() {
    {
        (field_ptr!((other_1.with(Value::clone).as_pointer()), next))
            .write((other_1.with(|v| v.as_pointer())));
        (field_ptr!((other_1.with(Value::clone).as_pointer()), prev))
            .write((other_1.with(|v| v.as_pointer())));
    };
}
pub fn add_2(mut n: Ptr<list>, mut h: Ptr<list>) {
    field!(n, next).write(field!(h, next).cloned());
    field!(n, prev).write((h).clone());
    field!(field!(h, next).cloned(), prev).write((n).clone());
    field!(h, next).write((n).clone());
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(24)]
pub struct item {
    #[offset(0)]
    pub v: i32,
    #[offset(8)]
    #[byte_size(16)]
    pub l: list,
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(32)]
pub struct tree {
    #[offset(0)]
    #[byte_size(8)]
    pub n: Ptr<i8>,
    #[offset(8)]
    #[byte_size(8)]
    pub up: Ptr<tree>,
    #[offset(16)]
    #[byte_size(16)]
    #[array_len(2)]
    pub kid: Box<[Ptr<tree>]>,
}
thread_local!(
    pub static rt_4: Value<tree> = Rc::new(RefCell::new(tree {
        n: Ptr::<i8>::from_string_literal(b"rt"),
        up: Ptr::<tree>::null(),
        kid: Box::<[_]>::from([(lf_3.with(|v| v.as_pointer())), Ptr::<tree>::null()]),
    }));
);
thread_local!(
    pub static lf_3: Value<tree> = <Value<tree> as ZeroInitialization>::zero_init();
);
fn __init_lf_3() {
    {
        (field_ptr!((lf_3.with(Value::clone).as_pointer()), n))
            .write(Ptr::<i8>::from_string_literal(b"lf"));
        (field_ptr!((lf_3.with(Value::clone).as_pointer()), up))
            .write((rt_4.with(|v| v.as_pointer())));
        (field_ptr!((lf_3.with(Value::clone).as_pointer()), kid))
            .write(Box::<[_]>::from([Ptr::<tree>::null(), Ptr::<tree>::null()]));
    };
}
thread_local!(
    pub static self_5: Value<AnyPtr> = <Value<AnyPtr> as ZeroInitialization>::zero_init();
);
fn __init_self_5() {
    (self_5.with(Value::clone).as_pointer()).write((self_5.with(|v| v.as_pointer())).to_any());
}
thread_local!(
    pub static arr_6: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3])));
);
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct ring {
    #[offset(0)]
    #[byte_size(8)]
    pub n: Ptr<ring>,
    #[offset(8)]
    pub k: i32,
}
thread_local!(
    pub static rs_7: Value<Box<[ring]>> = Rc::new(RefCell::new(
        (0..3).map(|_| <ring>::default()).collect::<Box<[ring]>>(),
    ));
);
fn __init_rs_7() {
    {
        ((rs_7.with(Value::clone).as_pointer()).decay().offset(0)).write(ring {
            n: (rs_7.with(|v| v.decay()).offset(1)),
            k: 1,
        });
        ((rs_7.with(Value::clone).as_pointer()).decay().offset(1)).write(ring {
            n: (rs_7.with(|v| v.decay()).offset(2)),
            k: 2,
        });
        ((rs_7.with(Value::clone).as_pointer()).decay().offset(2)).write(ring {
            n: (rs_7.with(|v| v.decay()).offset(0)),
            k: 3,
        });
    };
}
thread_local!(
    pub static sz_8: Value<usize> = Rc::new(RefCell::new(::std::mem::size_of::<usize>()));
);
thread_local!(
    pub static buf_9: Value<Box<[i8]>> =
        Rc::new(RefCell::new((0..4).map(|_| 0_i8).collect::<Box<[i8]>>()));
);
thread_local!(
    pub static cur_10: Value<Ptr<i8>> =
        Rc::new(RefCell::new(buf_9.with(|v| v.decay()).offset((1) as isize)));
);
pub fn count_11(mut h: Ptr<list>) -> i32 {
    let mut c: i32 = 0;
    {
        let mut p: Ptr<list> = field!(h, next).cloned();
        'loop_: while ({ (p).clone() } != { (h).clone() }) {
            'for_body: {
                c += field!(
                    ((p.reinterpret_cast::<i8>().offset(-((8_usize) as isize)))
                        .reinterpret_cast::<item>()),
                    v
                )
                .read();
            }
            p = field!(p, next).cloned();
        }
    }
    return c;
}
pub fn once_12() -> i32 {
    let mut p: Ptr<list> = { (*loc_13.with(Value::clone).borrow()).next.clone() };
    return if ({ p } == { (loc_13.with(|v| v.as_pointer())) }) {
        (*(*n_14.with(Value::clone).borrow_mut()).prefix_inc())
    } else {
        -1_i32
    };
}
thread_local!(
    static loc_13: Value<list> = <Value<list> as ZeroInitialization>::zero_init();
);
fn __init_loc_13() {
    {
        (field_ptr!((loc_13.with(Value::clone).as_pointer()), next))
            .write((loc_13.with(|v| v.as_pointer())));
        (field_ptr!((loc_13.with(Value::clone).as_pointer()), prev))
            .write((loc_13.with(|v| v.as_pointer())));
    };
}
thread_local!(
    static n_14: Value<i32> = Rc::new(RefCell::new(0_i32));
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let a: Value<item> = Rc::new(RefCell::new(item {
        v: 5,
        l: <list>::default(),
    }));
    let b: Value<item> = Rc::new(RefCell::new(item {
        v: 6,
        l: <list>::default(),
    }));
    printf!(b"%d\n", ({ count_11((head_0.with(|v| v.as_pointer())),) }));
    ({
        add_2(
            (field_ptr!(a.as_pointer(), l)),
            (head_0.with(|v| v.as_pointer())),
        )
    });
    ({
        add_2(
            (field_ptr!(b.as_pointer(), l)),
            (head_0.with(|v| v.as_pointer())),
        )
    });
    printf!(
        b"%d %d\n",
        ({ count_11((head_0.with(|v| v.as_pointer())),) }),
        ({ count_11((other_1.with(|v| v.as_pointer())),) })
    );
    printf!(
        b"%s %s %s\n",
        field!(
            (array_elem!(rt_4.with(|v| v.as_pointer()), kid, 0).read()),
            n
        )
        .cloned(),
        field!({ (*lf_3.with(Value::clone).borrow()).up.clone() }, n).cloned(),
        field!(
            field!(
                array_elem!({ (*lf_3.with(Value::clone).borrow()).up.clone() }, kid, 0).cloned(),
                up
            )
            .cloned(),
            n
        )
        .cloned()
    );
    printf!(
        b"%d %zu %d\n",
        (((*self_5.with(Value::clone).borrow()) == (self_5.with(|v| v.as_pointer())).to_any())
            as i32),
        sz_8.with(|rc| *rc.borrow()),
        field!(
            field!(
                { (*rs_7.with(Value::clone).borrow())[(2) as usize].n.clone() },
                n
            )
            .cloned(),
            k
        )
        .read()
    );
    printf!(b"%d %d\n", ({ once_12() }), ({ once_12() }));
    elem!((*cur_10.with(Value::clone).borrow()), 0).write((('x' as i32) as i8));
    printf!(
        b"%c %d\n",
        (({
            let __idx0 = (1) as usize;
            buf_9.with(|rc| rc.borrow()[__idx0])
        }) as i32),
        ({
            let __idx0 = (1) as usize;
            arr_6.with(|rc| rc.borrow()[__idx0])
        })
    );
    return 0;
}
pub fn __cpp2rust_init_globals() {
    __init_head_0();
    __init_other_1();
    __init_lf_3();
    __init_self_5();
    __init_rs_7();
    __init_loc_13();
    let _ = head_0.with(|_| ());
    let _ = other_1.with(|_| ());
    let _ = rt_4.with(|_| ());
    let _ = lf_3.with(|_| ());
    let _ = self_5.with(|_| ());
    let _ = arr_6.with(|_| ());
    let _ = rs_7.with(|_| ());
    let _ = sz_8.with(|_| ());
    let _ = buf_9.with(|_| ());
    let _ = cur_10.with(|_| ());
}
