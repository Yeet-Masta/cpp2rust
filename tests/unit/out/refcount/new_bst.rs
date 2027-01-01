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
#[byte_size(24)]
pub struct node_t {
    #[offset(0)]
    #[byte_size(8)]
    pub left: Ptr<node_t>,
    #[offset(8)]
    #[byte_size(8)]
    pub right: Ptr<node_t>,
    #[offset(16)]
    pub value: i32,
}
pub fn find_0(mut node: Ptr<node_t>, mut value: i32) -> Ptr<node_t> {
    if ({ value } < { field!(node, value).read() }) && (!((field!(node, left).cloned()).is_null()))
    {
        return { find_0(field!(node, left).cloned(), value) };
    } else if ({ value } > { field!(node, value).read() })
        && (!((field!(node, right).cloned()).is_null()))
    {
        return { find_0(field!(node, right).cloned(), value) };
    } else if { value } == { field!(node, value).read() } {
        return node;
    }
    return Ptr::<node_t>::null();
}
pub fn insert_1(mut node: Ptr<node_t>, mut value: i32) -> Ptr<node_t> {
    if (node).is_null() {
        return Ptr::alloc(node_t {
            left: Ptr::<node_t>::null(),
            right: Ptr::<node_t>::null(),
            value: value,
        });
    }
    if { value } < { field!(node, value).read() } {
        let __rhs = { insert_1(field!(node, left).cloned(), value) };
        field!(node, left).write(__rhs);
    } else if ({ value } > { field!(node, value).read() }) {
        let __rhs = { insert_1(field!(node, right).cloned(), value) };
        field!(node, right).write(__rhs);
    }
    return node;
}
pub fn del_2(mut node: Ptr<node_t>) {
    if !((field!(node, left).cloned()).is_null()) {
        {
            del_2(field!(node, left).cloned())
        };
    }
    if !((field!(node, right).cloned()).is_null()) {
        {
            del_2(field!(node, right).cloned())
        };
    }
    node.delete();
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut root: Ptr<node_t> = Ptr::alloc(node_t {
        left: Ptr::<node_t>::null(),
        right: Ptr::<node_t>::null(),
        value: 0,
    });
    root = { insert_1((root).clone(), 1) };
    root = { insert_1((root).clone(), 2) };
    root = { insert_1((root).clone(), 3) };
    root = { insert_1((root).clone(), 4) };
    let mut out: bool = (field!({ find_0((root).clone(), 0,) }, value).read() == 0)
        && (field!({ find_0((root).clone(), 1,) }, value).read() == 1)
        && (field!({ find_0((root).clone(), 2,) }, value).read() == 2)
        && (field!({ find_0((root).clone(), 3,) }, value).read() == 3)
        && (field!({ find_0((root).clone(), 4,) }, value).read() == 4)
        && (({ find_0((root).clone(), 5) }).is_null());
    {
        del_2((root).clone())
    };
    assert!(out);
    return 0;
}
pub fn __cpp2rust_init_globals() {}
