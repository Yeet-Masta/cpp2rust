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
#[byte_size(4)]
pub struct G {
    #[offset(0)]
    pub v: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct Ser {
    #[offset(0)]
    #[byte_size(4)]
    pub o: G,
}
impl Ser {
    pub fn copy(
        this: LvalueRef<Self>,
        base: LvalueRef<Const<Ptr<G>>>,
        mut add: i32,
    ) -> LvalueRef<Const<G>> {
        let this = this.as_pointer();
        let base = base.const_cast();
        field!(field!(this, o), v).write({ field!(base.read(), v).read() } + { add });
        return LvalueRef::bind(field_ptr!(this, o));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, o).write(G { v: 3 });
    }
    pub fn ser_1_struct_G_ptrref(
        this: LvalueRef<Self>,
        mut k: i32,
        ds: LvalueRef<Ptr<G>>,
    ) -> LvalueRef<Const<G>> {
        let this = this.as_pointer();
        let ds = ds.as_pointer();
        return LvalueRef::bind(
            ({
                Ser::copy(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((ds).clone()),
                    1,
                )
            })
            .const_cast(),
        );
    }
    pub fn ser_1_struct_G_ptrref_int(
        this: LvalueRef<Self>,
        mut k: i32,
        ds_1: LvalueRef<Ptr<G>>,
        ds_2: RvalueRef<i32>,
    ) -> LvalueRef<Const<G>> {
        let this = this.as_pointer();
        let ds_1 = ds_1.as_pointer();
        let ds_2 = ds_2.as_pointer();
        return LvalueRef::bind(
            ({
                Ser::copy(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((ds_1).clone()),
                    ds_2.read(),
                )
            })
            .const_cast(),
        );
    }
    pub fn ser_1_struct_G_ptr_int(
        this: LvalueRef<Self>,
        mut k: i32,
        ds_1: RvalueRef<Ptr<G>>,
        ds_2: RvalueRef<i32>,
    ) -> LvalueRef<Const<G>> {
        let this = this.as_pointer();
        let ds_1 = ds_1.as_pointer();
        let ds_2 = ds_2.as_pointer();
        return LvalueRef::bind(
            ({
                Ser::copy(
                    LvalueRef::bind(this.clone()),
                    LvalueRef::bind((ds_1).clone()),
                    ds_2.read(),
                )
            })
            .const_cast(),
        );
    }
}
pub fn twice_0(p: LvalueRef<Const<Ptr<G>>>) -> i32 {
    let p = p.const_cast();
    return field!(p.read(), v).read() * 2;
}
pub fn rv_1(p: RvalueRef<Ptr<G>>) -> i32 {
    let p = p.as_pointer();
    return field!(p.read(), v).read();
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Offs {
    #[offset(0)]
    pub x: i32,
}
impl Offs {
    pub fn go_1_struct_G_ptrref(
        this: LvalueRef<Self>,
        mut s: Ptr<Ser>,
        mut b: AnyPtr,
        ds: LvalueRef<Ptr<G>>,
    ) -> bool {
        let this = this.as_pointer();
        let ds = ds.as_pointer();
        return field!(
            ({
                Ser::ser_1_struct_G_ptrref(
                    LvalueRef::bind(s),
                    field!(this, x).read(),
                    LvalueRef::bind((ds).clone()),
                )
            })
            .const_cast(),
            v
        )
        .read()
            > 3;
    }
    pub fn go_1_struct_G_ptr_int(
        this: LvalueRef<Self>,
        mut s: Ptr<Ser>,
        mut b: AnyPtr,
        ds_2: RvalueRef<Ptr<G>>,
        ds_3: RvalueRef<i32>,
    ) -> bool {
        let this = this.as_pointer();
        let ds_2 = ds_2.as_pointer();
        let ds_3 = ds_3.as_pointer();
        return field!(
            ({
                Ser::ser_1_struct_G_ptr_int(
                    LvalueRef::bind(s),
                    field!(this, x).read(),
                    RvalueRef::bind((ds_2).clone()),
                    RvalueRef::bind((ds_3).clone()),
                )
            })
            .const_cast(),
            v
        )
        .read()
            > 3;
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let g: Value<G> = Rc::new(RefCell::new(G { v: 4 }));
    let p: Value<Ptr<G>> = Rc::new(RefCell::new(g.as_pointer()));
    object!(s, Ser::constructor_1());
    {
        temporary!(__tmp_0: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d %d %d\n",
            field!(
                ({
                    Ser::ser_1_struct_G_ptrref(
                        LvalueRef::bind(s.as_pointer()),
                        1,
                        LvalueRef::bind(p.as_pointer()),
                    )
                })
                .const_cast(),
                v
            )
            .read(),
            field!(
                ({
                    temporary!(__tmp_0 = Rc::new(RefCell::new(5)));
                    Ser::ser_1_struct_G_ptrref_int(
                        LvalueRef::bind(s.as_pointer()),
                        1,
                        LvalueRef::bind(p.as_pointer()),
                        RvalueRef::bind(__tmp_0.as_pointer()),
                    )
                })
                .const_cast(),
                v
            )
            .read(),
            { twice_0(LvalueRef::bind(p.as_pointer()),) }
        )
    };
    {
        temporary!(__tmp_1: Value<Ptr< G > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_2: Value<Ptr< G > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d %d\n",
            {
                temporary!(__tmp_1 = Rc::new(RefCell::new(g.as_pointer())));
                rv_1(RvalueRef::bind(__tmp_1.as_pointer()))
            },
            {
                temporary!(__tmp_2 = Rc::new(RefCell::new(g.as_pointer())));
                rv_1(RvalueRef::bind(__tmp_2.as_pointer()))
            }
        )
    };
    let f: Value<Offs> = Rc::new(RefCell::new(Offs { x: 1 }));
    printf!(
        b"%d\n",
        ({
            Offs::go_1_struct_G_ptrref(
                LvalueRef::bind(f.as_pointer()),
                s.as_pointer(),
                (g.as_pointer()).to_any(),
                LvalueRef::bind(p.as_pointer()),
            )
        }) as i32
    );
    {
        temporary!(__tmp_3: Value<Ptr< G > > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_4: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d\n",
            ({
                temporary!(__tmp_3 = Rc::new(RefCell::new(g.as_pointer())));
                temporary!(__tmp_4 = Rc::new(RefCell::new(2)));
                Offs::go_1_struct_G_ptr_int(
                    LvalueRef::bind(f.as_pointer()),
                    s.as_pointer(),
                    (g.as_pointer()).to_any(),
                    RvalueRef::bind(__tmp_3.as_pointer()),
                    RvalueRef::bind(__tmp_4.as_pointer()),
                )
            }) as i32
        )
    };
    0
}
pub fn __cpp2rust_init_globals() {}
