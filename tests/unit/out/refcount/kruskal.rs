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
pub struct std_default_delete_Edgearrarr_ {}
impl std_default_delete_Edgearrarr_ {
    pub fn operator_call_3_struct_Edge(this: LvalueRef<Const<Self>>, mut p: Ptr<Edge>) {
        let this = this.const_cast();
        const _: () = assert!(16usize > 0_usize, "sizeof(T) > 0");;
        p.delete();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_intarrarr_ {}
impl std_default_delete_intarrarr_ {
    pub fn operator_call_3_int(this: LvalueRef<Const<Self>>, mut p: Ptr<i32>) {
        let this = this.const_cast();
        const _: () = assert!(::std::mem::size_of::<i32>() > 0_usize, "sizeof(T) > 0");;
        p.delete();
    }
}
impl std___unique_ptr_data_Edge_ptr__std_default_delete_Edgearrarr___true_ {
    pub fn constructor_4_1(
        this: Ptr<Self>,
        mut p: Ptr<Edge>,
        _a1: LvalueRef<std___unique_ptr_data_Edge_ptr__std_default_delete_Edgearrarr___true_>,
        _a2: TrueType,
    ) {
        let _a1 = _a1.as_pointer();
        let _a2: Value<TrueType> = Rc::new(RefCell::new(_a2));
        field!(this, pointer_).write((p).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_Edge_ptr__std_default_delete_Edgearrarr___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<Edge>,
}
impl std___unique_ptr_data_Edge_ptr__std_default_delete_Edgearrarr___true_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<Edge>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<Edge>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_Edgearrarr_> =
            Rc::new(RefCell::new(<std_default_delete_Edgearrarr_>::default()));
        std_default_delete_Edgearrarr_::operator_call_3_struct_Edge(
            LvalueRef::bind(deleter.as_pointer()),
            (p).clone(),
        );
    }
    pub fn __reset(this: LvalueRef<Self>, mut p: Ptr<Edge>) {
        let this = this.as_pointer();
        let mut old: Ptr<Edge> = field!(this, pointer_).cloned();
        field!(this, pointer_).write((p).clone());
        if !((old).is_null()) {
            {
                std___unique_ptr_data_Edge_ptr__std_default_delete_Edgearrarr___true_::__destroy(
                    LvalueRef::bind(this.clone()),
                    (old).clone(),
                )
            };
        }
    }
    pub fn __assign_8_struct_Edge_ptr_struct_std_default_delete_struct_Edgearrarr__1(
        this: LvalueRef<Self>,
        mut p: Ptr<Edge>,
        _a1: LvalueRef<std___unique_ptr_data_Edge_ptr__std_default_delete_Edgearrarr___true_>,
    ) {
        let this = this.as_pointer();
        let _a1 = _a1.as_pointer();
        {
            std___unique_ptr_data_Edge_ptr__std_default_delete_Edgearrarr___true_::__reset(
                LvalueRef::bind(this.clone()),
                (p).clone(),
            )
        };
    }
}
impl Default for std___unique_ptr_data_Edge_ptr__std_default_delete_Edgearrarr___true_ {
    fn default() -> Self {
        {
            std___unique_ptr_data_Edge_ptr__std_default_delete_Edgearrarr___true_ {
                pointer_: Ptr::<Edge>::null(),
            }
        }
    }
}
impl std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_ {
    pub fn constructor_4_1(
        this: Ptr<Self>,
        mut p: Ptr<i32>,
        _a1: LvalueRef<std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_>,
        _a2: TrueType,
    ) {
        let _a1 = _a1.as_pointer();
        let _a2: Value<TrueType> = Rc::new(RefCell::new(_a2));
        field!(this, pointer_).write((p).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<i32>,
}
impl std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<i32>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<i32>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_intarrarr_> =
            Rc::new(RefCell::new(<std_default_delete_intarrarr_>::default()));
        std_default_delete_intarrarr_::operator_call_3_int(
            LvalueRef::bind(deleter.as_pointer()),
            (p).clone(),
        );
    }
    pub fn __reset(this: LvalueRef<Self>, mut p: Ptr<i32>) {
        let this = this.as_pointer();
        let mut old: Ptr<i32> = field!(this, pointer_).cloned();
        field!(this, pointer_).write((p).clone());
        if !((old).is_null()) {
            {
                std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_::__destroy(
                    LvalueRef::bind(this.clone()),
                    (old).clone(),
                )
            };
        }
    }
    pub fn __assign_8_int_ptr_struct_std_default_delete_intarrarr__1(
        this: LvalueRef<Self>,
        mut p: Ptr<i32>,
        _a1: LvalueRef<std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_>,
    ) {
        let this = this.as_pointer();
        let _a1 = _a1.as_pointer();
        {
            std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_::__reset(
                LvalueRef::bind(this.clone()),
                (p).clone(),
            )
        };
    }
}
impl Default for std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_ {
    fn default() -> Self {
        {
            std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_ {
                pointer_: Ptr::<i32>::null(),
            }
        }
    }
}
impl std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__ {
    pub fn construct_1(this: Ptr<Self>) {
        field!(this, data_).write(
            <std___unique_ptr_data_Edge_ptr__std_default_delete_Edgearrarr___true_>::default(),
        );
    }
}
impl std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__ {
    pub fn constructor_3_2(this: Ptr<Self>, mut p: Ptr<Edge>) {
        std___unique_ptr_data_Edge_ptr__std_default_delete_Edgearrarr___true_::constructor_2(
            field_ptr!(this, data_),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_Edge_ptr__std_default_delete_Edgearrarr___true_,
}
impl std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__ {
    pub fn constructor_6(
        this: Ptr<Self>,
        other: RvalueRef<std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__>,
    ) {
        let other = other.as_pointer();
        std___unique_ptr_data_Edge_ptr__std_default_delete_Edgearrarr___true_::constructor_4_1(
            field_ptr!(this, data_),
            {
                std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__::release(
                    LvalueRef::bind((other).clone()),
                )
            },
            LvalueRef::bind(field_ptr!(other, data_)),
            TrueType,
        );
    }
    pub fn operator_index(this: LvalueRef<Const<Self>>, mut i: usize) -> LvalueRef<Edge> {
        let this = this.const_cast();
        return LvalueRef::bind(
            field!(field!(this, data_), pointer_)
                .cloned()
                .offset((i) as isize),
        );
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<Edge> {
        let this = this.as_pointer();
        let mut p: Ptr<Edge> = field!(field!(this, data_), pointer_).cloned();
        field!(field!(this, data_), pointer_).write(Ptr::<Edge>::null());
        return p;
    }
}
impl Destructible for std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((field!(field!(this, data_), pointer_).cloned()).is_null()) {
            {
                std___unique_ptr_data_Edge_ptr__std_default_delete_Edgearrarr___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    field!(field!(this, data_), pointer_).cloned(),
                )
            };
        }
        field!(field!(this, data_), pointer_).write(Ptr::<Edge>::null());
    }
}
impl MoveAssignable for std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__>,
    ) -> LvalueRef<std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            std___unique_ptr_data_Edge_ptr__std_default_delete_Edgearrarr___true_::__assign_8_struct_Edge_ptr_struct_std_default_delete_struct_Edgearrarr__1 ( LvalueRef::bind(field_ptr!(this , data_) ) ,   { std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__::release ( LvalueRef::bind((other ).clone()) , ) }   , LvalueRef ::bind ( field_ptr!(other , data_) ) , )
        };
        return LvalueRef::bind((this).clone());
    }
}
impl std_unique_ptr_intarrarr__std_default_delete_intarrarr__ {
    pub fn construct_1(this: Ptr<Self>) {
        field!(this, data_).write(
            <std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_>::default(),
        );
    }
}
impl std_unique_ptr_intarrarr__std_default_delete_intarrarr__ {
    pub fn constructor_3_2(this: Ptr<Self>, mut p: Ptr<i32>) {
        std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_::constructor_2(
            field_ptr!(this, data_),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_intarrarr__std_default_delete_intarrarr__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_,
}
impl std_unique_ptr_intarrarr__std_default_delete_intarrarr__ {
    pub fn constructor_6(
        this: Ptr<Self>,
        other: RvalueRef<std_unique_ptr_intarrarr__std_default_delete_intarrarr__>,
    ) {
        let other = other.as_pointer();
        std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_::constructor_4_1(
            field_ptr!(this, data_),
            {
                std_unique_ptr_intarrarr__std_default_delete_intarrarr__::release(LvalueRef::bind(
                    (other).clone(),
                ))
            },
            LvalueRef::bind(field_ptr!(other, data_)),
            TrueType,
        );
    }
    pub fn operator_index(this: LvalueRef<Const<Self>>, mut i: usize) -> LvalueRef<i32> {
        let this = this.const_cast();
        return LvalueRef::bind(
            field!(field!(this, data_), pointer_)
                .cloned()
                .offset((i) as isize),
        );
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<i32> {
        let this = this.as_pointer();
        let mut p: Ptr<i32> = field!(field!(this, data_), pointer_).cloned();
        field!(field!(this, data_), pointer_).write(Ptr::<i32>::null());
        return p;
    }
}
impl Destructible for std_unique_ptr_intarrarr__std_default_delete_intarrarr__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((field!(field!(this, data_), pointer_).cloned()).is_null()) {
            {
                std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    field!(field!(this, data_), pointer_).cloned(),
                )
            };
        }
        field!(field!(this, data_), pointer_).write(Ptr::<i32>::null());
    }
}
impl MoveAssignable for std_unique_ptr_intarrarr__std_default_delete_intarrarr__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unique_ptr_intarrarr__std_default_delete_intarrarr__>,
    ) -> LvalueRef<std_unique_ptr_intarrarr__std_default_delete_intarrarr__> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_::__assign_8_int_ptr_struct_std_default_delete_intarrarr__1 ( LvalueRef::bind(field_ptr!(this , data_) ) ,   { std_unique_ptr_intarrarr__std_default_delete_intarrarr__::release ( LvalueRef::bind((other ).clone()) , ) }   , LvalueRef ::bind ( field_ptr!(other , data_) ) , )
        };
        return LvalueRef::bind((this).clone());
    }
}
pub fn make_unique_0(
    __return: Ptr<std_unique_ptr_intarrarr__std_default_delete_intarrarr__>,
    mut size: usize,
) {
    std_unique_ptr_intarrarr__std_default_delete_intarrarr__::constructor_3_2(
        __return.clone(),
        Ptr::alloc_array((0..size).map(|_| 0_i32).collect::<Box<[i32]>>()),
    );
    return;
}
pub fn make_unique_1(
    __return: Ptr<std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__>,
    mut size: usize,
) {
    std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__::constructor_3_2(
        __return.clone(),
        Ptr::alloc_array(
            (0..size)
                .map(|_| <Edge>::default())
                .collect::<Box<[Edge]>>(),
        ),
    );
    return;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct Edge {
    #[offset(0)]
    pub u: i32,
    #[offset(4)]
    pub v: i32,
    #[offset(8)]
    pub weight: f64,
}
pub fn partition_2(
    arr: LvalueRef<std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__>,
    mut start: i32,
    mut end: i32,
) -> i32 {
    let arr = arr.as_pointer();
    let pivot: Ptr<Edge> = ({
        std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__::operator_index(
            LvalueRef::bind((arr).clone()),
            start as usize,
        )
    })
    .as_pointer();
    let mut count: i32 = 0;
    {
        let mut i: i32 = start + 1;
        'loop_: while i <= end {
            'for_body: {
                if {
                    field!((  { std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__ :: operator_index ( LvalueRef::bind((arr ).clone()) ,   i as usize   , ) }   ).as_pointer(), weight).read()
                } <= { field!(pivot, weight).read() }
                {
                    count.postfix_inc();
                }
            }
            i.prefix_inc();
        }
    }
    let mut pidx: i32 = start + count;
    let mut tmp: Edge = Edge {
        u: field!(
            ({
                std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__::operator_index(
                    LvalueRef::bind((arr).clone()),
                    pidx as usize,
                )
            })
            .as_pointer(),
            u
        )
        .read(),
        v: field!(
            ({
                std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__::operator_index(
                    LvalueRef::bind((arr).clone()),
                    pidx as usize,
                )
            })
            .as_pointer(),
            v
        )
        .read(),
        weight: field!(
            ({
                std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__::operator_index(
                    LvalueRef::bind((arr).clone()),
                    pidx as usize,
                )
            })
            .as_pointer(),
            weight
        )
        .read(),
    };
    let __rhs = Edge {
        u: field!(
            ({
                std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__::operator_index(
                    LvalueRef::bind((arr).clone()),
                    start as usize,
                )
            })
            .as_pointer(),
            u
        )
        .read(),
        v: field!(
            ({
                std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__::operator_index(
                    LvalueRef::bind((arr).clone()),
                    start as usize,
                )
            })
            .as_pointer(),
            v
        )
        .read(),
        weight: field!(
            ({
                std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__::operator_index(
                    LvalueRef::bind((arr).clone()),
                    start as usize,
                )
            })
            .as_pointer(),
            weight
        )
        .read(),
    };
    ({
        std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__::operator_index(
            LvalueRef::bind((arr).clone()),
            pidx as usize,
        )
    })
    .as_pointer()
    .write(__rhs);
    let __rhs = Edge {
        u: tmp.u,
        v: tmp.v,
        weight: tmp.weight,
    };
    ({
        std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__::operator_index(
            LvalueRef::bind((arr).clone()),
            start as usize,
        )
    })
    .as_pointer()
    .write(__rhs);
    let mut i: i32 = start;
    let mut j: i32 = end;
    'loop_: while (i < pidx) && (j > pidx) {
        'loop_: while {
            field!(
                ({
                    std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__::operator_index(
                        LvalueRef::bind((arr).clone()),
                        i as usize,
                    )
                })
                .as_pointer(),
                weight
            )
            .read()
        } <= { field!(pivot, weight).read() }
        {
            i.prefix_inc();
        }
        'loop_: while ({
            field!(
                ({
                    std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__::operator_index(
                        LvalueRef::bind((arr).clone()),
                        j as usize,
                    )
                })
                .as_pointer(),
                weight
            )
            .read()
        } > { field!(pivot, weight).read() })
        {
            j.prefix_dec();
        }
        if (i < pidx) && (j > pidx) {
            tmp = Edge {
                u: field!(
                    ({
                        std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__::operator_index(
                            LvalueRef::bind((arr).clone()),
                            i as usize,
                        )
                    })
                    .as_pointer(),
                    u
                )
                .read(),
                v: field!(
                    ({
                        std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__::operator_index(
                            LvalueRef::bind((arr).clone()),
                            i as usize,
                        )
                    })
                    .as_pointer(),
                    v
                )
                .read(),
                weight: field!(
                    ({
                        std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__::operator_index(
                            LvalueRef::bind((arr).clone()),
                            i as usize,
                        )
                    })
                    .as_pointer(),
                    weight
                )
                .read(),
            };
            let __rhs = Edge {
                u: field!(
                    ({
                        std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__::operator_index(
                            LvalueRef::bind((arr).clone()),
                            j as usize,
                        )
                    })
                    .as_pointer(),
                    u
                )
                .read(),
                v: field!(
                    ({
                        std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__::operator_index(
                            LvalueRef::bind((arr).clone()),
                            j as usize,
                        )
                    })
                    .as_pointer(),
                    v
                )
                .read(),
                weight: field!(
                    ({
                        std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__::operator_index(
                            LvalueRef::bind((arr).clone()),
                            j as usize,
                        )
                    })
                    .as_pointer(),
                    weight
                )
                .read(),
            };
            ({
                std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__::operator_index(
                    LvalueRef::bind((arr).clone()),
                    i as usize,
                )
            })
            .as_pointer()
            .write(__rhs);
            let __rhs = Edge {
                u: tmp.u,
                v: tmp.v,
                weight: tmp.weight,
            };
            ({
                std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__::operator_index(
                    LvalueRef::bind((arr).clone()),
                    j as usize,
                )
            })
            .as_pointer()
            .write(__rhs);
            i.postfix_inc();
            j.postfix_dec();
        }
    }
    return pidx;
}
pub fn quicksort_3(
    arr: LvalueRef<std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__>,
    mut start: i32,
    mut end: i32,
) {
    let arr = arr.as_pointer();
    if start >= end {
        return;
    }
    let mut p: i32 = { partition_2(LvalueRef::bind((arr).clone()), start, end) };
    {
        quicksort_3(LvalueRef::bind((arr).clone()), start, p - 1)
    };
    {
        quicksort_3(LvalueRef::bind((arr).clone()), p + 1, end)
    };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(24)]
pub struct DisjointSet {
    #[offset(0)]
    #[byte_size(8)]
    pub rank: std_unique_ptr_intarrarr__std_default_delete_intarrarr__,
    #[offset(8)]
    #[byte_size(8)]
    pub parent: std_unique_ptr_intarrarr__std_default_delete_intarrarr__,
    #[offset(16)]
    pub n: i32,
}
impl DisjointSet {
    pub fn makeSet(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let mut i: i32 = 0;
            'loop_: while i < field!(this, n).read() {
                'for_body: {
                    let __rhs = i;
                    ({
                        std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
                            LvalueRef::bind(field_ptr!(this, parent)),
                            i as usize,
                        )
                    })
                    .as_pointer()
                    .write(__rhs);
                    ({
                        std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
                            LvalueRef::bind(field_ptr!(this, rank)),
                            i as usize,
                        )
                    })
                    .as_pointer()
                    .write(1);
                }
                i.postfix_inc();
            }
        }
    }
    pub fn find(this: LvalueRef<Self>, mut x: i32) -> i32 {
        let this = this.as_pointer();
        if (({
            std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
                LvalueRef::bind(field_ptr!(this, parent)),
                x as usize,
            )
        })
        .as_pointer()
        .read())
            != x
        {
            let __rhs = {
                DisjointSet::find(
                    LvalueRef::bind(this.clone()),
                    ({
                        std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
                            LvalueRef::bind(field_ptr!(this, parent)),
                            x as usize,
                        )
                    })
                    .as_pointer()
                    .read(),
                )
            };
            ({
                std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
                    LvalueRef::bind(field_ptr!(this, parent)),
                    x as usize,
                )
            })
            .as_pointer()
            .write(__rhs);
        }
        return ({
            std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
                LvalueRef::bind(field_ptr!(this, parent)),
                x as usize,
            )
        })
        .as_pointer()
        .read();
    }
    pub fn merge(this: LvalueRef<Self>, mut x: i32, mut y: i32) {
        let this = this.as_pointer();
        let mut xset: i32 = { DisjointSet::find(LvalueRef::bind(this.clone()), x) };
        let mut yset: i32 = { DisjointSet::find(LvalueRef::bind(this.clone()), y) };
        if xset == yset {
            return;
        }
        if (({
            std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
                LvalueRef::bind(field_ptr!(this, rank)),
                xset as usize,
            )
        })
        .as_pointer()
        .read())
            < (({
                std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
                    LvalueRef::bind(field_ptr!(this, rank)),
                    yset as usize,
                )
            })
            .as_pointer()
            .read())
        {
            let __rhs = yset;
            ({
                std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
                    LvalueRef::bind(field_ptr!(this, parent)),
                    xset as usize,
                )
            })
            .as_pointer()
            .write(__rhs);
        } else if (({
            std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
                LvalueRef::bind(field_ptr!(this, rank)),
                xset as usize,
            )
        })
        .as_pointer()
        .read())
            > (({
                std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
                    LvalueRef::bind(field_ptr!(this, rank)),
                    yset as usize,
                )
            })
            .as_pointer()
            .read())
        {
            let __rhs = xset;
            ({
                std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
                    LvalueRef::bind(field_ptr!(this, parent)),
                    yset as usize,
                )
            })
            .as_pointer()
            .write(__rhs);
        } else {
            let __rhs = xset;
            ({
                std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
                    LvalueRef::bind(field_ptr!(this, parent)),
                    yset as usize,
                )
            })
            .as_pointer()
            .write(__rhs);
            let __rhs = (({
                std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
                    LvalueRef::bind(field_ptr!(this, rank)),
                    xset as usize,
                )
            })
            .as_pointer()
            .read())
                + 1;
            ({
                std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
                    LvalueRef::bind(field_ptr!(this, rank)),
                    xset as usize,
                )
            })
            .as_pointer()
            .write(__rhs);
        }
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<DisjointSet>) {
        let _a0 = _a0.as_pointer();
        std_unique_ptr_intarrarr__std_default_delete_intarrarr__::constructor_6(
            field_ptr!(this, rank),
            RvalueRef::bind(field_ptr!(_a0, rank)),
        );
        std_unique_ptr_intarrarr__std_default_delete_intarrarr__::constructor_6(
            field_ptr!(this, parent),
            RvalueRef::bind(field_ptr!(_a0, parent)),
        );
        field!(this, n).write({ (*_a0.upgrade().deref()).n });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_unique_ptr_intarrarr__std_default_delete_intarrarr__::construct_1(field_ptr!(
            this, rank
        ));
        std_unique_ptr_intarrarr__std_default_delete_intarrarr__::construct_1(field_ptr!(
            this, parent
        ));
        field!(this, n).write(0_i32);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(16)]
pub struct Graph {
    #[offset(0)]
    #[byte_size(8)]
    pub edges: std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__,
    #[offset(8)]
    pub V: i32,
    #[offset(12)]
    pub E: i32,
}
impl Graph {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Graph>) {
        let _a0 = _a0.as_pointer();
        std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__::constructor_6(
            field_ptr!(this, edges),
            RvalueRef::bind(field_ptr!(_a0, edges)),
        );
        field!(this, V).write({ (*_a0.upgrade().deref()).V });
        field!(this, E).write({ (*_a0.upgrade().deref()).E });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__::construct_1(field_ptr!(
            this, edges
        ));
        field!(this, V).write(0_i32);
        field!(this, E).write(0_i32);
    }
}
pub fn MSTKruskal_4(graph: LvalueRef<Graph>) -> f64 {
    let graph = graph.as_pointer();
    {
        quicksort_3(
            LvalueRef::bind(field_ptr!(graph, edges)),
            0,
            field!(graph, E).read() - 1,
        )
    };
    object!(set, DisjointSet, |set| {
        {
            make_unique_0(
                field_ptr!(set.clone(), rank),
                field!(graph, V).read() as usize,
            )
        };
        {
            make_unique_0(
                field_ptr!(set.clone(), parent),
                field!(graph, V).read() as usize,
            )
        };
        (field_ptr!(set.clone(), n)).write(field!(graph, V).read());
    });
    {
        DisjointSet::makeSet(LvalueRef::bind(set.as_pointer()))
    };
    let mut total_weight: f64 = 0_f64;
    {
        let mut i: i32 = 0;
        'loop_: while { i } < { field!(graph, E).read() } {
            'for_body: {
                let mut x: i32 = field!(
                    ({
                        std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__::operator_index(
                            LvalueRef::bind(field_ptr!(graph, edges)),
                            i as usize,
                        )
                    })
                    .as_pointer(),
                    u
                )
                .read();
                let mut y: i32 = field!(
                    ({
                        std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__::operator_index(
                            LvalueRef::bind(field_ptr!(graph, edges)),
                            i as usize,
                        )
                    })
                    .as_pointer(),
                    v
                )
                .read();
                let mut w: f64 = field!(
                    ({
                        std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__::operator_index(
                            LvalueRef::bind(field_ptr!(graph, edges)),
                            i as usize,
                        )
                    })
                    .as_pointer(),
                    weight
                )
                .read();
                if ({ DisjointSet::find(LvalueRef::bind(set.as_pointer()), x) })
                    != ({ DisjointSet::find(LvalueRef::bind(set.as_pointer()), y) })
                {
                    {
                        DisjointSet::merge(LvalueRef::bind(set.as_pointer()), x, y)
                    };
                    total_weight += w;
                }
            }
            i.prefix_inc();
        }
    }
    return total_weight;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut V: i32 = 4;
    let mut E: i32 = 5;
    object!(graph, Graph, |graph| {
        {
            make_unique_1(field_ptr!(graph.clone(), edges), E as usize)
        };
        (field_ptr!(graph.clone(), V)).write(V);
        (field_ptr!(graph.clone(), E)).write(E);
    });
    ({
        std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__::operator_index(
            LvalueRef::bind(field_ptr!(graph.as_pointer(), edges)),
            0_usize,
        )
    })
    .as_pointer()
    .write(Edge {
        u: 0,
        v: 1,
        weight: 10_f64,
    });
    ({
        std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__::operator_index(
            LvalueRef::bind(field_ptr!(graph.as_pointer(), edges)),
            1_usize,
        )
    })
    .as_pointer()
    .write(Edge {
        u: 1,
        v: 3,
        weight: 15_f64,
    });
    ({
        std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__::operator_index(
            LvalueRef::bind(field_ptr!(graph.as_pointer(), edges)),
            2_usize,
        )
    })
    .as_pointer()
    .write(Edge {
        u: 2,
        v: 3,
        weight: 4_f64,
    });
    ({
        std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__::operator_index(
            LvalueRef::bind(field_ptr!(graph.as_pointer(), edges)),
            3_usize,
        )
    })
    .as_pointer()
    .write(Edge {
        u: 2,
        v: 0,
        weight: 6_f64,
    });
    ({
        std_unique_ptr_Edgearrarr__std_default_delete_Edgearrarr__::operator_index(
            LvalueRef::bind(field_ptr!(graph.as_pointer(), edges)),
            4_usize,
        )
    })
    .as_pointer()
    .write(Edge {
        u: 0,
        v: 3,
        weight: 5_f64,
    });
    let mut total_weight: f64 = { MSTKruskal_4(LvalueRef::bind(graph.as_pointer())) };
    assert!(total_weight == 19_f64);
    return 0;
}
pub fn __cpp2rust_init_globals() {}
