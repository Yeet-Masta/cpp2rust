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
#[byte_size(36)]
pub struct G {
    #[offset(0)]
    #[byte_size(12)]
    #[array_len(3)]
    pub a: Box<[i32]>,
    #[offset(12)]
    #[byte_size(24)]
    #[array_len(2, 3)]
    pub b: Box<[Box<[i32]>]>,
}
pub fn sum_0(mut p: Ptr<i32>, mut e: Ptr<i32>) -> i32 {
    let mut s: i32 = 0;
    'loop_: while ({ (p).clone() } != { (e).clone() }) {
        s += (p.postfix_inc().read());
    }
    return s;
}
pub fn main() {
    let size: usize = ::std::env::args().map(|arg| arg.len() + 1).sum();
    let args: Value<Box<[i8]>> = Rc::new(RefCell::new(vec![0; size].into_boxed_slice()));
    let args_ptr: Ptr<i8> = args.decay();
    let mut off = 0;
    let argv: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(
        ::std::env::args()
            .map(|arg| {
                let ptr = args_ptr.offset(off);
                ptr.write_c_bytes(arg.as_bytes());
                off += arg.len() + 1;
                ptr
            })
            .chain(::std::iter::once(Ptr::null()))
            .collect(),
    ));
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0(::std::env::args().len() as i32, argv.decay()));
}
fn main_0(argc: i32, _a1: Ptr<Ptr<i8>>) -> i32 {
    let a: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3])));
    let mut n: i32 = (argc + 2);
    printf!(
        b"%d %d\n",
        ({ sum_0(a.decay(), (a.decay().offset(3)),) }),
        ({ sum_0(a.decay(), (a.decay().offset(n)),) })
    );
    let m: Value<Box<[Box<[i32]>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Box::<[_]>::from([1, 2, 3]),
        Box::<[_]>::from([4, 5, 6]),
    ])));
    let mut k: i32 = (argc + 1);
    printf!(
        b"%d %d %d\n",
        ({ sum_0(m.decay().offset(1).decay(), m.decay().offset(k).decay(),) }),
        ({
            sum_0(
                (m.decay().offset(1).decay().offset(0)),
                (m.decay().offset(k).decay().offset(0)),
            )
        }),
        ({
            sum_0(
                m.decay().offset(1).decay(),
                (m.decay().offset(1).decay().offset(n)),
            )
        })
    );
    let g: Value<G> = Rc::new(RefCell::new(G {
        a: Box::<[_]>::from([1, 2, 3]),
        b: Box::<[_]>::from([Box::<[_]>::from([4, 5, 6]), Box::<[_]>::from([7, 8, 9])]),
    }));
    let mut q: Ptr<G> = (g.as_pointer());
    printf!(
        b"%d %d %d\n",
        ({
            sum_0(
                array_field_ptr!(g.as_pointer(), a),
                (array_field_ptr!(g.as_pointer(), a).offset((n) as isize)),
            )
        }),
        ({
            sum_0(
                array_field_ptr!(q, b).offset(1).decay(),
                array_field_ptr!(q, b).offset(k).decay(),
            )
        }),
        ({
            sum_0(
                (array_field_ptr!(q, b).offset(1).decay().offset(0)),
                (array_field_ptr!(q, b).offset(k).decay().offset(0)),
            )
        })
    );
    0
}
pub fn __cpp2rust_init_globals() {}
