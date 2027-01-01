extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Flex {
    #[offset(0)]
    pub n: i32,
    #[offset(4)]
    pub tag: i8,
    #[offset(6)]
    #[byte_size(0)]
    #[array_len(0)]
    pub items: Box<[i16]>,
}
thread_local!(
    pub static flex_0: Value<Flex> = Rc::new(RefCell::new(Flex {
        n: 3,
        tag: (('t' as i32) as i8),
        items: Box::<[_]>::from([10_i16, 20_i16, 30_i16]),
    }));
);
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct anon_1 {
    #[offset(0)]
    pub c: i8,
    #[offset(1)]
    #[byte_size(0)]
    #[array_len(0)]
    pub text: Box<[i8]>,
}
thread_local!(
    pub static name_2: Value<anon_1> = Rc::new(RefCell::new(anon_1 {
        c: (('x' as i32) as i8),
        text: i8::array_from_literal(b"hello\0"),
    }));
);
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(32)]
pub struct Args {
    #[offset(0)]
    pub n: i32,
    #[offset(8)]
    #[byte_size(24)]
    pub ap: Ptr<VaArg>,
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(24)]
pub struct Off {
    #[offset(0)]
    pub a: i32,
    #[offset(4)]
    #[byte_size(6)]
    #[array_len(6)]
    pub b: Box<[i8]>,
    #[offset(16)]
    pub c: f64,
}
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(5)]
pub struct Pk {
    #[offset(0)]
    pub c: i8,
    #[offset(1)]
    pub f: f32,
}
pub fn apply_3(mut f: FnPtr<fn() -> i32>, mut x: i32) -> i32 {
    return { f.cast::<fn(i32) -> i32>().call(x) };
}
pub fn twice_4(mut x: i32) -> i32 {
    return 2 * x;
}
pub fn seven_5() -> i32 {
    return 7;
}
pub fn handler_6() {
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"signal")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
}
pub fn half_7(mut x: f32) -> f32 {
    return x / 2_f32;
}
pub fn length_8(mut s: Ptr<u8>) -> i32 {
    let mut n: i32 = 0;
    'loop_: while (s.postfix_inc().read()) != 0 {
        n.postfix_inc();
    }
    return n;
}
pub fn bump_9(mut p: Ptr<u32>) {
    p.with_mut(|__v| {
        __v.prefix_inc();
    });
}
pub fn next_10(mut args: Ptr<Args>) -> i32 {
    return field!(args, ap).with_mut(|__v| __v.arg::<i32>());
}
pub fn total_11(n: i32, __args: Box<[VaArg]>) -> i32 {
    let __args: Value<Box<[VaArg]>> = Rc::new(RefCell::new(__args.into()));
    let n: Value<i32> = Rc::new(RefCell::new(n));
    let args: Value<Args> = <Value<Args>>::default();
    (*args.borrow_mut()).n = *n.borrow();
    (field_ptr!(args.as_pointer(), ap)).write(__args.decay());
    let mut sum: i32 = 0;
    'loop_: while { (*args.borrow_mut()).n.postfix_dec() } != 0 {
        sum = (sum * 10) + ({ next_10(args.as_pointer()) });
    }
    return sum;
}
pub fn wide_12(n: i32, __args: Box<[VaArg]>) -> i128 {
    let __args: Value<Box<[VaArg]>> = Rc::new(RefCell::new(__args.into()));
    let n: Value<i32> = Rc::new(RefCell::new(n));
    let ap: Value<Ptr<VaArg>> = Rc::new(RefCell::new(Ptr::<VaArg>::default()));
    (*ap.borrow_mut()) = __args.decay();
    let mut r: i128 =
        { (*ap.borrow_mut()).arg::<i128>() } + { (*ap.borrow_mut()).arg::<i32>() as i128 };
    return r;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    printf!(
        b"%d %c %d %d %d\n",
        { (*flex_0.with(Value::clone).borrow()).n },
        { (*flex_0.with(Value::clone).borrow()).tag } as i32,
        (array_elem!(flex_0.with(|v| v.as_pointer()), items, 0).read()) as i32,
        (array_elem!(flex_0.with(|v| v.as_pointer()), items, 1).read()) as i32,
        (array_elem!(flex_0.with(|v| v.as_pointer()), items, 2).read()) as i32
    );
    array_elem!(flex_0.with(|v| v.as_pointer()), items, 1).write({
        (((array_elem!(flex_0.with(|v| v.as_pointer()), items, 1).read()) as i32) + 5) as i16
    });
    printf!(
        b"%d %s\n",
        (array_elem!(flex_0.with(|v| v.as_pointer()), items, 1).read()) as i32,
        array_field_ptr!(name_2.with(|v| v.as_pointer()), text)
    );
    printf!(
        b"%d %d\n",
        {
            apply_3(
                FnPtr::<fn(i32) -> i32>::new(twice_4).cast::<fn() -> i32>(),
                21,
            )
        },
        { apply_3(FnPtr::<fn() -> i32>::new(seven_5), 1,) }
    );
    libcc2rs::set_signal_handler(10, FnPtr::<fn()>::new(handler_6).cast::<fn(i32)>());
    libcc2rs::raise_signal(10);
    printf!(b"%g\n", ({ half_7(5_f64 as f32,) }) as f64);
    printf!(b"%d\n", {
        length_8(Ptr::<i8>::from_string_literal(b"four").reinterpret_cast::<u8>())
    });
    let i: Value<i32> = Rc::new(RefCell::new(-1_i32));
    {
        bump_9((i.as_pointer()).reinterpret_cast::<u32>())
    };
    printf!(b"%d\n", *i.borrow());
    printf!(b"%d\n", {
        total_11(3, Box::new([(1).into(), (2).into(), (3).into()]))
    });
    printf!(
        b"%d\n",
        (({ wide_12(2, Box::new([((1 as i128) << 100).into(), (5).into(),])) }) >> 99) as i32
    );
    printf!(
        b"%zu %zu\n",
        (field_ptr!(Ptr::<Off>::null(), b)).to_int(),
        (field_ptr!(Ptr::<Off>::null(), c)).to_int()
    );
    let mut pk: Pk = Pk {
        c: (('a' as i32) as i8),
        f: 1.5_f32,
    };
    printf!(b"%d\n", ((pk.f == 1.5_f32) && (pk.f != 2_f32)) as i32);
    if (*i.borrow()) == 77 {
        printf!(
            b"%d %d\n",
            (*i.borrow()) / ::std::hint::black_box(0),
            (*i.borrow()) << ::std::hint::black_box(40)
        );
    }
    if (*i.borrow()) != 0 {
        &({
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"yes")).to_c_u8_bytes();
            __bytes.push(b'\n');
            match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                true => __bytes.len() as i32,
                false => -1,
            }
        });
    } else {
    };
    if (*i.borrow()) == 0 {
        (*i.borrow_mut()) = 5;
    } else {
    };
    printf!(b"%d\n", *i.borrow());
    return 0;
}
pub fn __cpp2rust_init_globals() {
    let _ = flex_0.with(|_| ());
    let _ = name_2.with(|_| ());
}
