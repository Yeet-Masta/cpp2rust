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
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(8)]
pub struct Global {
    #[offset(0)]
    #[byte_size(8)]
    pub name: Ptr<i8>,
}
impl Global {
    pub fn constructor_1(this: Ptr<Self>, mut n: Ptr<i8>) {
        field!(this, name).write((n).clone());
        printf!(b"+%s\n", field!(this, name).cloned());
    }
}
impl Destructible for Global {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        printf!(b"-%s\n", field!(this, name).cloned());
    }
}
thread_local!(
    pub static ready_0: Value<i32> = Rc::new(RefCell::new(0_i32));
);
thread_local!(
    pub static first_1: Value<Global> = {
        let __static: Value<Global> = {
            let __v: Value<Global> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Global::constructor_1(__v.as_pointer(), Ptr::<i8>::from_string_literal(b"first"));
            __v
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                first_1.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
pub fn setup_2() {
    printf!(b"setup %d\n", ready_0.with(|rc| *rc.borrow()));
    ready_0.with(|rc| *rc.borrow_mut() = 1);
}
thread_local!(
    pub static second_3: Value<Global> = {
        let __static: Value<Global> = {
            let __v: Value<Global> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            Global::constructor_1(__v.as_pointer(), Ptr::<i8>::from_string_literal(b"second"));
            __v
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                second_3.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
pub fn early_4() {
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"early 200")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
}
pub fn earlier_5() {
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"early 150")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
}
pub fn after1_6() {
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"after 1")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
}
pub fn after2_7() {
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"after 2")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
}
pub fn last200_8() {
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"last 200")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
}
pub fn last150_9() {
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"last 150")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
}
pub fn both_10() {
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"both")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    libcc2rs::c_atexit(FnPtr::<fn()>::new(|| {
        {
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"atexit")).to_c_u8_bytes();
            __bytes.push(b'\n');
            match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
                true => __bytes.len() as i32,
                false => -1,
            }
        };
    }));
    printf!(b"main %d\n", ready_0.with(|rc| *rc.borrow()));
    0
}
pub fn __cpp2rust_init_globals() {
    ::libcc2rs::register_exit_handler(Box::new(|| {
        last150_9();
    }));
    ::libcc2rs::register_exit_handler(Box::new(|| {
        last200_8();
    }));
    ::libcc2rs::register_exit_handler(Box::new(|| {
        after1_6();
    }));
    ::libcc2rs::register_exit_handler(Box::new(|| {
        after2_7();
    }));
    ::libcc2rs::register_exit_handler(Box::new(|| {
        both_10();
    }));
    earlier_5();
    early_4();
    setup_2();
    both_10();
    let _ = ready_0.with(|_| ());
    let _ = first_1.with(|_| ());
    let _ = second_3.with(|_| ());
}
