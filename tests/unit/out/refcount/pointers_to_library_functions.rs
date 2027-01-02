extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut fns: [FnPtr<fn(Ptr<i8>) -> Ptr<i8>>; 2] = [
        FnPtr::<fn(Ptr<i8>) -> Ptr<i8>>::new(__xpg_basename_pointer_0),
        FnPtr::<fn(Ptr<i8>) -> Ptr<i8>>::new(dirname_pointer_1),
    ];
    let a: Value<Box<[i8]>> = Rc::new(RefCell::new(i8::array_from_literal(b"/usr/lib/x.so\0")));
    let b: Value<Box<[i8]>> = Rc::new(RefCell::new(i8::array_from_literal(b"/usr/lib/x.so\0")));
    printf!(b"%s %s\n", { fns[(0) as usize].call(a.decay(),) }, {
        fns[(1) as usize].call(b.decay())
    });
    let mut d: FnPtr<fn(i32, i32) -> libcc2rs::DivResult<i32>> =
        FnPtr::<fn(i32, i32) -> libcc2rs::DivResult<i32>>::new(div_pointer_2);
    let r: Value<libcc2rs::DivResult<i32>> = Rc::new(RefCell::new({ d.call(17, 5) }));
    printf!(b"%d %d\n", { (*r.borrow()).quot }, { (*r.borrow()).rem });
    let mut ld: FnPtr<fn(i64, i64) -> libcc2rs::DivResult<i64>> =
        FnPtr::<fn(i64, i64) -> libcc2rs::DivResult<i64>>::new(ldiv_pointer_3);
    printf!(b"%ld\n", { ({ ld.call(100_i64, 7_i64,) }).rem });
    let mut hs: FnPtr<fn(TableEntry, u32) -> Ptr<TableEntry>> =
        FnPtr::<fn(TableEntry, u32) -> Ptr<TableEntry>>::new(hsearch_pointer_4);
    libcc2rs::c_hcreate(10_usize);
    let e: Value<TableEntry> = Rc::new(RefCell::new({
        let mut __record: TableEntry = <TableEntry>::zero_init();
        __record.key = Ptr::<i8>::from_string_literal(b"k");
        __record.data = (Ptr::<i8>::from_string_literal(b"v")).to_any();
        __record
    }));
    {
        hs.call({ (*e.borrow()).clone() }, 1_u32)
    };
    printf!(
        b"%s\n",
        field!({ hs.call({ (*e.borrow()).clone() }, 0_u32,) }, data)
            .cloned()
            .reinterpret_cast::<i8>()
    );
    libcc2rs::c_hdestroy();
    let mut gl: FnPtr<fn(Ptr<Ptr<i8>>, Ptr<usize>, Ptr<CFile>) -> isize> =
        FnPtr::<fn(Ptr<Ptr<i8>>, Ptr<usize>, Ptr<CFile>) -> isize>::new(getline_pointer_5);
    let line: Value<Ptr<i8>> = Rc::new(RefCell::new(Ptr::<i8>::null()));
    let n: Value<usize> = Rc::new(RefCell::new(0_usize));
    let mut f: Ptr<CFile> = libcc2rs::c_tmpfile();
    match (Ptr::<i8>::from_string_literal(b"one\ntwo\n"))
        .with_c_bytes(|__bytes| (f).write_stream(__bytes) == __bytes.len())
    {
        true => 1,
        false => -1,
    };
    (f).with_mut(|__f| __f.rewind());
    'loop_: while ({ gl.call(line.as_pointer(), n.as_pointer(), (f).clone()) }) > 0_isize {
        printf!(b"%s", (*line.borrow()).clone());
    }
    libcc2rs::c_free({ (*line.borrow()).to_any() });
    libcc2rs::c_fclose((f).clone());
    printf!(b"%d\n", 8_usize as i32);
    return 0;
}
pub fn __xpg_basename_pointer_0(mut arg0: Ptr<i8>) -> Ptr<i8> {
    return libcc2rs::c_basename((arg0).clone());
}
pub fn dirname_pointer_1(mut arg0: Ptr<i8>) -> Ptr<i8> {
    return libcc2rs::c_dirname((arg0).clone());
}
pub fn div_pointer_2(mut arg0: i32, mut arg1: i32) -> libcc2rs::DivResult<i32> {
    return libcc2rs::DivResult {
        quot: (arg0) / (arg1),
        rem: (arg0) % (arg1),
    };
}
pub fn ldiv_pointer_3(mut arg0: i64, mut arg1: i64) -> libcc2rs::DivResult<i64> {
    return libcc2rs::DivResult {
        quot: (arg0) / (arg1),
        rem: (arg0) % (arg1),
    };
}
pub fn hsearch_pointer_4(arg0: TableEntry, mut arg1: u32) -> Ptr<TableEntry> {
    let arg0: Value<TableEntry> = Rc::new(RefCell::new(arg0));
    return libcc2rs::c_hsearch({ (*arg0.borrow()).clone() }, arg1);
}
pub fn getline_pointer_5(
    mut arg0: Ptr<Ptr<i8>>,
    mut arg1: Ptr<usize>,
    mut arg2: Ptr<CFile>,
) -> isize {
    return libcc2rs::c_getdelim((arg0).clone(), (arg1).clone(), 10, (arg2).clone());
}
pub fn __cpp2rust_init_globals() {}
