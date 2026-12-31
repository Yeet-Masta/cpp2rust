extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn __invoke_0(f: LvalueRef<C>, args: LvalueRef<i32>) -> i32 {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        return ({ C::operator_call(LvalueRef::bind((f).clone()), (args.read())) });
    }
    panic!("ub: non-void function does not return a value")
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct C {
    #[offset(0)]
    pub n: i32,
}
impl C {
    pub fn operator_call(this: LvalueRef<Self>, mut x: i32) -> i32 {
        let this = this.as_pointer();
        {
            field!(this, n).with_mut(|__v| *__v = *__v + x)
        };
        return this.with(|__s| __s.n);
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for C {
    fn default() -> Self {
        { C { n: 0 } }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct H_std_reference_wrapper_C__ {
    #[offset(0)]
    #[byte_size(8)]
    pub f: Ptr<C>,
}
impl H_std_reference_wrapper_C__ {
    pub fn go(this: LvalueRef<Self>, x: i32) {
        let this = this.as_pointer();
        let x: Value<i32> = Rc::new(RefCell::new(x));
        ({
            reference_wrapper_operator_Call_1(
                LvalueRef::bind(field_ptr!(this, f)),
                LvalueRef::bind(x.as_pointer()),
            )
        });
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<H_std_reference_wrapper_C__>) {
        let _a0 = _a0.as_pointer();
        field!(this, f).write({ (*_a0.upgrade().deref()).f.clone() });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct H_void__ptr__const_char_ptr__ {
    #[offset(0)]
    #[byte_size(8)]
    pub f: FnPtr<fn(Ptr<i8>)>,
}
impl H_void__ptr__const_char_ptr__ {
    pub fn raw_(this: LvalueRef<Self>) -> AnyPtr {
        let this = this.as_pointer();
        return (field_ptr!(this, f)).to_any();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct H_C_ {
    #[offset(0)]
    #[byte_size(4)]
    pub f: C,
}
impl H_C_ {
    pub fn raw_(this: LvalueRef<Self>) -> AnyPtr {
        let this = this.as_pointer();
        return (field_ptr!(this, f)).to_any();
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for H_C_ {
    fn default() -> Self {
        { H_C_ { f: <C>::default() } }
    }
}
pub fn show_2(mut s: Ptr<i8>) {
    printf!(b"%s\n", (s).clone());
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let c: Value<C> = Rc::new(RefCell::new(<C>::default()));
    let h: Value<H_std_reference_wrapper_C__> =
        Rc::new(RefCell::new(H_std_reference_wrapper_C__ {
            f: ({ ref_3(LvalueRef::bind(c.as_pointer())) }),
        }));
    ({ H_std_reference_wrapper_C__::go(LvalueRef::bind(h.as_pointer()), 3) });
    ({ H_std_reference_wrapper_C__::go(LvalueRef::bind(h.as_pointer()), 4) });
    printf!(b"%d\n", { (*c.borrow()).n });
    let k: Value<H_void__ptr__const_char_ptr__> =
        Rc::new(RefCell::new(H_void__ptr__const_char_ptr__ {
            f: FnPtr::<fn(Ptr<i8>)>::new(show_2),
        }));
    ({ { (*k.borrow()).f.clone() }.call(Ptr::<i8>::from_string_literal(b"a")) });
    let mut v: AnyPtr = ({ H_void__ptr__const_char_ptr__::raw_(LvalueRef::bind(k.as_pointer())) });
    printf!(b"%d\n", ((!((v).is_null())) as i32));
    let hc: Value<H_C_> = Rc::new(RefCell::new(<H_C_>::default()));
    field!(
        ({ H_C_::raw_(LvalueRef::bind(hc.as_pointer()),) }).reinterpret_cast::<C>(),
        n
    )
    .write(7);
    printf!(
        b"%d\n",
        ({ C::operator_call(LvalueRef::bind(field_ptr!(hc.as_pointer(), f)), 1,) })
    );
    let mut len: FnPtr<fn(Ptr<i8>) -> usize> = FnPtr::<fn(Ptr<i8>) -> usize>::new(strlen_pointer_4);
    printf!(
        b"%d\n",
        (({ len.call(Ptr::<i8>::from_string_literal(b"four"),) }) as i32)
    );
    let mut cl: FnPtr<fn(Ptr<CFile>) -> i32> =
        FnPtr::<fn(Ptr<CFile>) -> i32>::new(fclose_pointer_5);
    printf!(
        b"%d\n",
        ({
            cl.call(
                match CFile::open(
                    &(Ptr::<i8>::from_string_literal(b"/dev/null")).to_c_u8_bytes(),
                    &(Ptr::<i8>::from_string_literal(b"r")).to_c_u8_bytes(),
                ) {
                    Some(__f) => Ptr::alloc(__f),
                    None => Ptr::null(),
                },
            )
        })
    );
    let mut pf: FnPtr<fn(Ptr<i8>) -> i32> = (FnPtr::<fn(Ptr<i8>) -> i32>::new(puts_pointer_6));
    ({ pf.call(Ptr::<i8>::from_string_literal(b"x")) });
    0
}
pub fn ref_3(object: LvalueRef<C>) -> Ptr<C> {
    let object = object.as_pointer();
    return ((object).clone()).bind_lvalue().as_pointer();
}
pub fn reference_wrapper_operator_Call_1(
    wrapper: LvalueRef<Const<Ptr<C>>>,
    args: LvalueRef<i32>,
) -> i32 {
    let wrapper = wrapper.const_cast();
    let args = args.as_pointer();
    return ({
        __invoke_0(
            LvalueRef::bind(({ (*wrapper.upgrade().deref()).clone() })),
            LvalueRef::bind((args).clone()),
        )
    });
}
pub fn strlen_pointer_4(mut arg0: Ptr<i8>) -> usize {
    return (arg0).to_c_string_iterator().count();
}
pub fn fclose_pointer_5(mut arg0: Ptr<CFile>) -> i32 {
    return libcc2rs::c_fclose(((arg0).clone()));
}
pub fn puts_pointer_6(mut arg0: Ptr<i8>) -> i32 {
    return {
        let mut __bytes = (arg0).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => 0,
            false => -1,
        }
    };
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
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {}
