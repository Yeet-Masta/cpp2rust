extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(24)]
pub struct Window {
    #[offset(0)]
    #[byte_size(8)]
    pub base: Ptr<u8>,
    #[offset(8)]
    #[byte_size(8)]
    pub next: Ptr<u8>,
    #[offset(16)]
    pub limit: u32,
}
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct Workspace {
    #[offset(0)]
    #[byte_size(8)]
    pub start: Ptr<i8>,
    #[offset(8)]
    #[byte_size(8)]
    pub used: Ptr<i8>,
}
pub fn reserve_0(mut ws: Ptr<Workspace>, mut n: usize) -> AnyPtr {
    let mut p: AnyPtr = (field!(ws, used).cloned()).to_any();
    {
        let _ptr = field!(ws, used);
        _ptr.write(_ptr.read() + n)
    };
    return p;
}
pub fn update_1(mut w: Ptr<Window>, mut src: Ptr<u8>, mut n: usize) {
    let mut distance: usize =
        (((field!(w, next).cloned() - field!(w, base).cloned()) as i64) as usize);
    field!(w, limit).write((distance as u32));
    field!(w, base).write(src.offset(-((distance) as isize)));
    field!(w, next).write(src.offset((n) as isize));
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let ws: Value<Workspace> = <Value<Workspace>>::default();
    (*ws.borrow_mut()).start = {
        {
            (*ws.borrow_mut()).used = libcc2rs::c_malloc((1024_usize)).reinterpret_cast::<i8>();
            { (*ws.borrow()).used.clone() }
        }
    };
    let mut w: Ptr<Window> =
        ({ reserve_0((ws.as_pointer()), 24usize) }).reinterpret_cast::<Window>();
    field!(w, base).write(Ptr::<i8>::from_string_literal(b" ").reinterpret_cast::<u8>());
    field!(w, next).write(field!(w, base).cloned().offset((2) as isize));
    let mut a: Ptr<u8> = libcc2rs::c_malloc((100_usize)).reinterpret_cast::<u8>();
    let mut b: Ptr<u8> = libcc2rs::c_malloc((50_usize)).reinterpret_cast::<u8>();
    {
        let mut i: i32 = 0;
        'loop_: while (i < 100) {
            'for_body: {
                elem!(a, i).write((i as u8));
            }
            i.postfix_inc();
        }
    }
    {
        let mut i: i32 = 0;
        'loop_: while (i < 50) {
            'for_body: {
                elem!(b, i).write(((200 + i) as u8));
            }
            i.postfix_inc();
        }
    }
    ({ update_1((w).clone(), (a).clone(), 100_usize) });
    let mut ip: Ptr<u8> = field!(w, base)
        .cloned()
        .offset((field!(w, limit).read()) as isize);
    printf!(
        b"%d %d %d\n",
        (({ (ip).clone() } == { (a).clone() }) as i32),
        ((ip.read()) as i32),
        ((elem!(
            field!(w, base).cloned(),
            (field!(w, limit).read()).wrapping_add(99_u32)
        )
        .read()) as i32)
    );
    ({ update_1((w).clone(), (b).clone(), 50_usize) });
    printf!(
        b"%u %d %d %d\n",
        field!(w, limit).read(),
        ((elem!(field!(w, base).cloned(), field!(w, limit).read()).read()) as i32),
        (({
            field!(w, base)
                .cloned()
                .offset((field!(w, limit).read()) as isize)
        } == { (b).clone() }) as i32),
        (({ field!(w, next).cloned() } == { b.offset((50) as isize) }) as i32)
    );
    printf!(
        b"%d\n",
        (((b.offset((50) as isize) - field!(w, base).cloned()) as i64) as i32)
    );
    libcc2rs::c_free(((a).to_any()));
    libcc2rs::c_free(((b).to_any()));
    libcc2rs::c_free((({ (*ws.borrow()).start.clone() }).to_any()));
    return 0;
}
pub fn __cpp2rust_init_globals() {}
