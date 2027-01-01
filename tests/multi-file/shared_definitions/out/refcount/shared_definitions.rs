extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub type lib_Mode = i32;
pub const lib_Mode_kFast: lib_Mode = 0;
pub const lib_Mode_kSlow: lib_Mode = 5;
pub type lib_Error = u32;
pub const lib_Error_kNone: lib_Error = 0;
pub const lib_Error_kBad: lib_Error = 1;
pub type lib_Parser_State = u32;
pub const lib_Parser_State_kStart: lib_Parser_State = 0;
pub const lib_Parser_State_kEnd: lib_Parser_State = 1;
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct lib_Parser {
    #[offset(0)]
    pub state: lib_Parser_State,
}
impl lib_Parser {
    pub fn next(this: LvalueRef<Self>, mut mode: lib_Mode) -> lib_Mode {
        let this = this.as_pointer();
        field!(this, state).write(lib_Parser_State_kEnd);
        return if (mode == lib_Mode_kFast) {
            lib_Mode_kSlow
        } else {
            lib_Mode_kFast
        };
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for lib_Parser {
    fn default() -> Self {
        {
            lib_Parser {
                state: lib_Parser_State_kStart,
            }
        }
    }
}
pub fn message_0(mut error: lib_Error) -> Ptr<i8> {
    return if ((error as i32) == (lib_Error_kBad as i32)) {
        Ptr::<i8>::from_string_literal(b"bad")
    } else {
        Ptr::<i8>::from_string_literal(b"ok")
    };
}
pub fn counter_1() -> i32 {
    return (*(*count_2.with(Value::clone).borrow_mut()).prefix_inc());
}
pub fn twice_3(mut value: i32) -> i32 {
    return (value + value);
}
thread_local!(
    static count_2: Value<i32> = Rc::new(RefCell::new(0));
);
pub fn local_4() -> i32 {
    return 1;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let parser: Value<lib_Parser> = Rc::new(RefCell::new(<lib_Parser>::default()));
    printf!(
        b"%d %d\n",
        (({ lib_Parser::next(LvalueRef::bind(parser.as_pointer()), lib_Mode_kFast,) }) as i32),
        ({ (*parser.borrow()).state } as i32)
    );
    printf!(
        b"%s %d %d\n",
        ({ message_0(lib_Error_kBad,) }),
        ({ counter_1() }),
        ({ twice_3(4,) })
    );
    printf!(b"%d\n", (({ other_5(lib_Error_kNone,) }) as i32));
    printf!(b"%d %d\n", ({ counter_1() }), ({ local_4() }));
    0
}
pub fn local_6() -> i32 {
    return 2;
}
pub fn other_5(mut error: lib_Error) -> lib_Mode {
    let parser: Value<lib_Parser> = Rc::new(RefCell::new(<lib_Parser>::default()));
    printf!(
        b"%s %d %d %d %d\n",
        ({ message_0(error,) }),
        ({ counter_1() }),
        ({ local_6() }),
        ({ twice_3(5,) }),
        ({ (*parser.borrow()).state } as i32)
    );
    return ({ lib_Parser::next(LvalueRef::bind(parser.as_pointer()), lib_Mode_kFast) });
}
pub fn __cpp2rust_init_globals() {}
