#![allow(unsafe_op_in_unsafe_fn)]
extern crate libc;
use libc::*;
extern crate libcc2rs;
use libcc2rs::unsafe_model::*;
use std::collections::BTreeMap;
use std::io::{Read, Seek, Write};
use std::os::fd::{AsFd, FromRawFd, IntoRawFd};
use std::rc::Rc;
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct G {
    pub v: i32,
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, TriviallyCopyable)]
pub struct Ser {
    pub o: G,
}
impl Ser {
    pub unsafe fn copy(
        this: LvalueRef<Self>,
        base: LvalueRef<Const<*const G>>,
        mut add: i32,
    ) -> LvalueRef<Const<G>> {
        let this = this.as_ptr() as *mut Ser;
        let base = base.as_ptr() as *const *const G;
        (*this).o.v = ((*(*base)).v) + (add);
        return LvalueRef::bind(&(*this).o);
    }
    pub unsafe fn constructor_1(this: *mut Self) {
        (&raw mut (*this).o).write(G { v: 3 });
    }
    pub unsafe fn ser_1_struct_G_ptrref(
        this: LvalueRef<Self>,
        mut k: i32,
        ds: LvalueRef<*mut G>,
    ) -> LvalueRef<Const<G>> {
        let this = this.as_ptr() as *mut Ser;
        let ds = ds.as_ptr() as *mut *mut G;
        return LvalueRef::bind(
            (Ser::copy(
                LvalueRef::bind(this),
                LvalueRef::bind(ds as *const *const G),
                1,
            ))
            .as_ptr() as *const G,
        );
    }
    pub unsafe fn ser_1_struct_G_ptrref_int(
        this: LvalueRef<Self>,
        mut k: i32,
        ds_1: LvalueRef<*mut G>,
        ds_2: RvalueRef<i32>,
    ) -> LvalueRef<Const<G>> {
        let this = this.as_ptr() as *mut Ser;
        let ds_1 = ds_1.as_ptr() as *mut *mut G;
        let ds_2 = ds_2.as_ptr() as *mut i32;
        return LvalueRef::bind(
            (Ser::copy(
                LvalueRef::bind(this),
                LvalueRef::bind(ds_1 as *const *const G),
                *ds_2,
            ))
            .as_ptr() as *const G,
        );
    }
    pub unsafe fn ser_1_struct_G_ptr_int(
        this: LvalueRef<Self>,
        mut k: i32,
        ds_1: RvalueRef<*mut G>,
        ds_2: RvalueRef<i32>,
    ) -> LvalueRef<Const<G>> {
        let this = this.as_ptr() as *mut Ser;
        let ds_1 = ds_1.as_ptr() as *mut *mut G;
        let ds_2 = ds_2.as_ptr() as *mut i32;
        return LvalueRef::bind(
            (Ser::copy(
                LvalueRef::bind(this),
                LvalueRef::bind(ds_1 as *const *const G),
                *ds_2,
            ))
            .as_ptr() as *const G,
        );
    }
}
pub unsafe fn twice_0(p: LvalueRef<Const<*const G>>) -> i32 {
    let p = p.as_ptr() as *const *const G;
    return ((*(*p)).v) * (2);
}
pub unsafe fn rv_1(p: RvalueRef<*const G>) -> i32 {
    let p = p.as_ptr() as *mut *const G;
    return (*(*p)).v;
}
#[repr(C)]
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, VaArg, CppRecord, Trivial)]
pub struct Offs {
    pub x: i32,
}
impl Offs {
    pub unsafe fn go_1_struct_G_ptrref(
        this: LvalueRef<Self>,
        mut s: *mut Ser,
        mut b: *const ::libc::c_void,
        ds: LvalueRef<*mut G>,
    ) -> bool {
        let this = this.as_ptr() as *mut Offs;
        let ds = ds.as_ptr() as *mut *mut G;
        return ((*((Ser::ser_1_struct_G_ptrref(
            LvalueRef::bind(&raw mut (*s)),
            (*this).x,
            LvalueRef::bind(ds),
        ))
        .as_ptr() as *const G))
            .v)
            > (3);
    }
    pub unsafe fn go_1_struct_G_ptr_int(
        this: LvalueRef<Self>,
        mut s: *mut Ser,
        mut b: *const ::libc::c_void,
        ds_2: RvalueRef<*mut G>,
        ds_3: RvalueRef<i32>,
    ) -> bool {
        let this = this.as_ptr() as *mut Offs;
        let ds_2 = ds_2.as_ptr() as *mut *mut G;
        let ds_3 = ds_3.as_ptr() as *mut i32;
        return ((*((Ser::ser_1_struct_G_ptr_int(
            LvalueRef::bind(&raw mut (*s)),
            (*this).x,
            RvalueRef::bind(ds_2),
            RvalueRef::bind(ds_3),
        ))
        .as_ptr() as *const G))
            .v)
            > (3);
    }
}
pub fn main() {
    unsafe {
        __cpp2rust_init_globals();
        libcc2rs::cpp2rust_exit(main_0() as i32);
    }
}
unsafe fn main_0() -> i32 {
    let mut g: G = G { v: 4 };
    let mut p: *mut G = &mut g as *mut G;
    object!(s, Ser::constructor_1());
    {
        temporary!(__tmp_0: i32 = ZeroInitialization::zero_init());
        libc:: printf ( c"%d %d %d\n" .as_ptr() as *const libc::c_char ,   ( * ((Ser::ser_1_struct_G_ptrref ( LvalueRef::bind(&raw mut s ) , 1 , LvalueRef ::bind ( & mut p ) , ) ).as_ptr() as *const G ) ) . v   ,   ( * ((  { temporary!(__tmp_0 = 5 ); Ser::ser_1_struct_G_ptrref_int ( LvalueRef::bind(&raw mut s ) , 1 , LvalueRef ::bind ( & mut p ) , RvalueRef ::bind ( & mut __tmp_0 ) , ) }   ).as_ptr() as *const G ) ) . v   ,   twice_0 ( LvalueRef ::bind ( & ( p ) .cast_const() ) , )   , )
    };
    {
        temporary!(__tmp_1: *const G = ZeroInitialization::zero_init());
        temporary!(__tmp_2: *const G = ZeroInitialization::zero_init());
        libc::printf(
            c"%d %d\n".as_ptr() as *const libc::c_char,
            {
                temporary!(__tmp_1 = (&raw mut g as *mut G).cast_const());
                rv_1(RvalueRef::bind(&mut __tmp_1))
            },
            {
                temporary!(__tmp_2 = (&raw mut g as *mut G).cast_const());
                rv_1(RvalueRef::bind(&mut __tmp_2))
            },
        )
    };
    let mut f: Offs = Offs { x: 1 };
    libc::printf(
        c"%d\n".as_ptr() as *const libc::c_char,
        Offs::go_1_struct_G_ptrref(
            LvalueRef::bind(&raw mut f),
            &mut s as *mut Ser,
            (&mut g as *mut G) as *const ::libc::c_void,
            LvalueRef::bind(&mut p),
        ) as i32,
    );
    {
        temporary!(__tmp_3: *mut G = ZeroInitialization::zero_init());
        temporary!(__tmp_4: i32 = ZeroInitialization::zero_init());
        libc::printf(
            c"%d\n".as_ptr() as *const libc::c_char,
            ({
                let _b: *const ::libc::c_void = (&mut g as *mut G) as *const ::libc::c_void;
                temporary!(__tmp_3 = &mut g as *mut G);
                temporary!(__tmp_4 = 2);
                Offs::go_1_struct_G_ptr_int(
                    LvalueRef::bind(&raw mut f),
                    &mut s as *mut Ser,
                    _b,
                    RvalueRef::bind(&mut __tmp_3),
                    RvalueRef::bind(&mut __tmp_4),
                )
            }) as i32,
        )
    };
    0
}
pub unsafe fn __cpp2rust_init_globals() {}
