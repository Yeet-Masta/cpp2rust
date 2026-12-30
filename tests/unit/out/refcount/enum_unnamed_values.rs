extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub type color = u32;
pub const color_RED: color = 0;
pub const color_GREEN: color = 5;
pub const color_BLUE: color = 6;
pub type xy_enum = u32;
pub const xy_enum_X: xy_enum = 1;
pub const xy_enum_Y: xy_enum = 2;
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct p {
    #[offset(0)]
    pub c: color,
    #[offset(4)]
    pub v: xy_enum,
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
fn main_0(argc: i32, argv: Ptr<Ptr<i8>>) -> i32 {
    let mut c: color = color_RED;
    c = ((argc + 7) as color);
    printf!(b"%d\n", (c as u32));
    let mut v: xy_enum = (((xy_enum_X as i32) | (xy_enum_Y as i32)) as xy_enum);
    v = { ((v as u32) | 8_u32) as xy_enum };
    printf!(b"%d\n", (v as u32));
    v.postfix_inc();
    printf!(b"%d\n", (v as u32));
    let mut q: p = p { c: 0_u32, v: 0_u32 };
    printf!(b"%d %d\n", (q.c as u32), (q.v as u32));
    c = color_GREEN;
    c.postfix_inc();
    printf!(
        b"%d\n",
        (((c as u32) == ((color_BLUE as i32) as u32)) as i32)
    );
    c = { ((c as u32).wrapping_add(2_u32)) as color };
    printf!(b"%d\n", (c as u32));
    switch!(match (c as u32) {
        __v if __v == ((color_RED as i32) as u32) => {
            {
                let mut __bytes = (Ptr::<i8>::from_string_literal(b"r")).to_c_u8_bytes();
                __bytes.push(b'\n');
                match libcc2rs::c_stdout().with_mut(|__f| __f.write(&__bytes)) == __bytes.len() {
                    true => 0,
                    false => -1,
                }
            };
            break;
        }
        __v if __v == 8_u32 => {
            {
                let mut __bytes = (Ptr::<i8>::from_string_literal(b"eight")).to_c_u8_bytes();
                __bytes.push(b'\n');
                match libcc2rs::c_stdout().with_mut(|__f| __f.write(&__bytes)) == __bytes.len() {
                    true => 0,
                    false => -1,
                }
            };
            break;
        }
        _ => {
            {
                let mut __bytes = (Ptr::<i8>::from_string_literal(b"d")).to_c_u8_bytes();
                __bytes.push(b'\n');
                match libcc2rs::c_stdout().with_mut(|__f| __f.write(&__bytes)) == __bytes.len() {
                    true => 0,
                    false => -1,
                }
            };
        }
    });
    let mut u: u32 = (v as u32);
    printf!(
        b"%u %d\n",
        u,
        if (((v as u32) & ((xy_enum_Y as i32) as u32)) != 0) {
            1
        } else {
            0
        }
    );
    let mut arr: [i32; 7] = [0_i32; 7];
    arr[(color_BLUE as i32) as usize] = 3;
    printf!(b"%d\n", arr[(color_BLUE as i32) as usize]);
    0
}
pub fn __cpp2rust_init_globals() {}
