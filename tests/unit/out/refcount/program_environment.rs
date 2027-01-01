extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn operator_delete_0(mut p: AnyPtr) {
    printf!(b"delete\n");
    libcc2rs::c_free((p).clone());
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct S {
    #[offset(0)]
    pub a: i32,
}
impl S {
    pub fn operator_new(mut n: u64) -> AnyPtr {
        return libcc2rs::c_malloc(n as usize);
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for S {
    fn default() -> Self {
        { S { a: 3 } }
    }
}
pub fn move_1(mut a: i32) -> i32 {
    return a + 1;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct string {
    #[offset(0)]
    pub s: i32,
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
    libcc2rs::cpp2rust_exit(main_0(
        ::std::env::args().len() as i32,
        argv.decay(),
        libcc2rs::c_environ().read(),
    ));
}
fn main_0(argc: i32, argv: Ptr<Ptr<i8>>, envp: Ptr<Ptr<i8>>) -> i32 {
    let mut p: Ptr<i32> = {
        let __m = libcc2rs::c_malloc((4_usize) as usize);
        let __p = __m.offset(0).reinterpret_cast::<i32>();
        (__p.clone()).write(4);
        __p
    };
    printf!(b"%d %d\n", p.read(), (!((envp).is_null())) as i32);
    {
        let __p = (p).clone();
        if !__p.is_null() {
            {
                operator_delete_0(__p.to_any())
            };
        }
    };
    let mut s: Ptr<S> = {
        let __m = { S::operator_new((4_usize) as u64) };
        let __p = __m.offset(0).reinterpret_cast::<S>();
        (__p.clone()).write(<S>::default());
        __p
    };
    printf!(b"%d %d\n", field!(s, a).read(), { move_1(1,) });
    {
        let __p = (s).clone();
        if !__p.is_null() {
            {
                operator_delete_0(__p.to_any())
            };
        }
    };
    let mut q: AnyPtr = libcc2rs::c_malloc(8_usize);
    {
        operator_delete_0((q).clone())
    };
    let mut t: string = string { s: 5 };
    printf!(b"%d %d %d\n", t.s, false as i32, true as i32);
    let mut b: bool = true;
    if !(b) {
        std::process::abort();
    }
    return 0;
}
pub fn __cpp2rust_init_globals() {}
