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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_compare_three_way {}
impl std_compare_three_way {
    pub fn operator_call_1_int_int(
        this: LvalueRef<Const<Self>>,
        t_: RvalueRef<i32>,
        u_: RvalueRef<i32>,
    ) -> libcc2rs::StrongOrdering {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        let u_ = u_.as_pointer();
        {
            return libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(&(t_.read()), &(u_.read())));
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_1_class_std_basic_string_char__class_std_basic_string_char_(
        this: LvalueRef<Const<Self>>,
        t_: RvalueRef<Vec<i8>>,
        u_: RvalueRef<Vec<i8>>,
    ) -> libcc2rs::StrongOrdering {
        let this = this.const_cast();
        let t_ = t_.as_pointer();
        let u_ = u_.as_pointer();
        {
            return StrongOrdering::from(
                (*t_.upgrade().deref()).compare_chars((*u_.upgrade().deref()).chars()),
            );
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(32)]
pub struct itimerspec {
    #[offset(0)]
    #[byte_size(16)]
    pub it_interval: libcc2rs::Timespec,
    #[offset(16)]
    #[byte_size(16)]
    pub it_value: libcc2rs::Timespec,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct sigval {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl sigval {
    pub fn sival_int(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn sival_ptr(this: Ptr<Self>) -> Ptr<AnyPtr> {
        this.reinterpret_cast()
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        temporary!(__tmp_2: Value<std_compare_three_way > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_3: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_4: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_6: Value<std_compare_three_way > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_7: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_8: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            match (
                {
                    let mut __tmp_1 = {
                        (libcc2rs::is_lt(
                            ({
                                temporary!(__tmp_3 = Rc::new(RefCell::new(1)));
                                temporary!(__tmp_4 = Rc::new(RefCell::new(2)));
                                std_compare_three_way::operator_call_1_int_int(
                                    LvalueRef::bind(temporary!(
                                        __tmp_2 = Rc::new(RefCell::new(
                                            <std_compare_three_way>::default()
                                        ))
                                    )),
                                    RvalueRef::bind(__tmp_3.as_pointer()),
                                    RvalueRef::bind(__tmp_4.as_pointer()),
                                )
                            }),
                        ))
                    };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_1)));
                    libcc2rs::cout()
                },
                {
                    (libcc2rs::is_gt(
                        ({
                            temporary!(
                                __tmp_7 = Rc::new(RefCell::new({
                                    let mut __bytes =
                                        (Ptr::<i8>::from_string_literal(b"b")).to_c_bytes();
                                    __bytes.push(0);
                                    __bytes
                                }))
                            );
                            temporary!(
                                __tmp_8 = Rc::new(RefCell::new({
                                    let mut __bytes =
                                        (Ptr::<i8>::from_string_literal(b"a")).to_c_bytes();
                                    __bytes.push(0);
                                    __bytes
                                }))
                            );
                            std_compare_three_way :: operator_call_1_class_std_basic_string_char__class_std_basic_string_char_ ( LvalueRef::bind(temporary!(__tmp_6 = Rc::new(RefCell::new(<std_compare_three_way >::default() )))) , RvalueRef ::bind ( __tmp_7.as_pointer() ) , RvalueRef ::bind ( __tmp_8.as_pointer() ) , )
                        }),
                    ))
                },
            ) {
                (__tmp_0, mut __tmp_5) => {
                    __tmp_0.with_mut(|__v: &mut Stream| __v.put((__tmp_5)));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
            }
        }
    };
    0
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {}
