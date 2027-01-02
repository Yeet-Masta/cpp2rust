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
#[byte_size(8)]
pub struct Un {
    #[offset(0)]
    pub len: i32,
    #[offset(4)]
    #[byte_size(4)]
    #[array_len(1)]
    pub items: Box<[i32]>,
}
impl Un {
    pub fn at_1(this: LvalueRef<Const<Self>>, mut i: u32) -> LvalueRef<Const<i32>> {
        let this = this.const_cast();
        return LvalueRef::bind(array_field_ptr!(this, items).offset((i) as isize));
    }
    pub fn at_2(this: LvalueRef<Self>, mut i: u32) -> LvalueRef<i32> {
        let this = this.as_pointer();
        return LvalueRef::bind(array_field_ptr!(this, items).offset((i) as isize));
    }
}
pub fn twice_0(x: LvalueRef<Const<i32>>) -> i32 {
    let x = x.const_cast();
    return 2 * (x.read());
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(20)]
pub struct Big {
    #[offset(0)]
    #[byte_size(8)]
    pub u: Un,
    #[offset(8)]
    #[byte_size(12)]
    #[array_len(3)]
    pub more: Box<[i32]>,
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut u: Ptr<Un> = libcc2rs::c_malloc(
        (8usize as usize)
            .wrapping_add((3_usize).wrapping_mul(::std::mem::size_of::<i32>() as usize) as usize),
    )
    .reinterpret_cast::<Un>();
    field!(u, len).write(4);
    {
        let mut i: i32 = 0;
        'loop_: while i < 4 {
            'for_body: {
                let __rhs = 10 * i;
                ({ Un::at_2(LvalueRef::bind((u).clone()), i as u32) })
                    .as_pointer()
                    .write(__rhs);
            }
            i.postfix_inc();
        }
    }
    let mut c: Ptr<Un> = (u).clone();
    let mut s: i32 = 0;
    {
        let mut i: i32 = 0;
        'loop_: while { i } < { field!(c, len).read() } {
            'for_body: {
                let r: Ptr<i32> = array_field_ptr!(c, items).offset((i) as isize);
                s += {
                    ({ r.read() } + {
                        {
                            twice_0(LvalueRef::bind(
                                array_field_ptr!(c, items).offset((i) as isize),
                            ))
                        }
                    })
                } + {
                    ({ Un::at_1(LvalueRef::bind((c).clone()), i as u32) })
                        .const_cast()
                        .read()
                };
            }
            i.postfix_inc();
        }
    }
    printf!(b"%d\n", s);
    libcc2rs::c_free((u).to_any());
    0
}
pub fn __cpp2rust_init_globals() {}
