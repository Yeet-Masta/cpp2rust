// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

use crate::thread::runtime_static;
use crate::{
    AnyPtr, ByteRepr, CopyConstructible, DefaultConstructible, FnPtrArg, MoveConstructible, Ptr,
    Record, Swappable, TriviallyCopyable, TriviallyDefaultConstructible, ZeroInitialization,
    cpp2rust_errno,
};
use std::cell::RefCell;
use std::collections::HashMap;

pub type Compare = unsafe extern "C" fn(*const libc::c_void, *const libc::c_void) -> i32;

unsafe extern "C" {
    pub fn lfind(
        key: *const libc::c_void,
        base: *const libc::c_void,
        len: *mut usize,
        size: usize,
        compare: Option<Compare>,
    ) -> *mut libc::c_void;
    pub fn lsearch(
        key: *const libc::c_void,
        base: *mut libc::c_void,
        len: *mut usize,
        size: usize,
        compare: Option<Compare>,
    ) -> *mut libc::c_void;
    pub fn tsearch(
        key: *const libc::c_void,
        root: *mut *mut libc::c_void,
        compare: Option<Compare>,
    ) -> *mut libc::c_void;
    pub fn tfind(
        key: *const libc::c_void,
        root: *const *mut libc::c_void,
        compare: Option<Compare>,
    ) -> *mut libc::c_void;
    pub fn tdelete(
        key: *const libc::c_void,
        root: *mut *mut libc::c_void,
        compare: Option<Compare>,
    ) -> *mut libc::c_void;
    pub fn twalk_r(
        root: *const libc::c_void,
        action: Option<unsafe extern "C" fn(*const libc::c_void, u32, *mut libc::c_void)>,
        closure: *mut libc::c_void,
    );
    pub fn twalk(
        root: *const libc::c_void,
        action: Option<unsafe extern "C" fn(*const libc::c_void, u32, i32)>,
    );
    pub fn tdestroy(root: *mut libc::c_void, free: Option<unsafe extern "C" fn(*mut libc::c_void)>);
    pub fn hcreate(size: usize) -> i32;
    pub fn hdestroy();
    pub fn hsearch(item: Entry, action: u32) -> *mut Entry;
    pub fn insque(element: *mut libc::c_void, previous: *mut libc::c_void);
    pub fn remque(element: *mut libc::c_void);
}

/// Sorts the elements of size bytes, like the merge sort of glibc, which keeps
/// the order of equal ones.
pub fn c_sort(base: AnyPtr, len: usize, size: usize, compare: impl Fn(AnyPtr, AnyPtr) -> i32) {
    let bytes = base.reinterpret_cast::<u8>();
    let element = |i: usize| bytes.offset(i * size).to_any();
    let mut order: Vec<usize> = (0..len).collect();
    let mut width = 1;
    while width < len {
        let mut merged = Vec::with_capacity(len);
        for run in order.chunks(2 * width) {
            let (mut left, mut right) = run.split_at(width.min(run.len()));
            while let (Some(&l), Some(&r)) = (left.first(), right.first()) {
                if compare(element(l), element(r)) <= 0 {
                    merged.push(l);
                    left = &left[1..];
                } else {
                    merged.push(r);
                    right = &right[1..];
                }
            }
            merged.extend_from_slice(left);
            merged.extend_from_slice(right);
        }
        order = merged;
        width *= 2;
    }
    // Swaps each element with that at its place, which moves the pointers in
    // them as well.
    let mut place: Vec<usize> = (0..len).collect();
    let mut at = place.clone();
    for (i, &wanted) in order.iter().enumerate() {
        let from = at[wanted];
        if from != i {
            for b in 0..size {
                let x = bytes.offset(i * size + b);
                let y = bytes.offset(from * size + b);
                let byte = x.read();
                x.write(y.read());
                y.write(byte);
            }
            let moved = place[i];
            place.swap(i, from);
            at[moved] = from;
            at[wanted] = i;
        }
    }
}

pub fn c_lfind(
    key: AnyPtr,
    base: AnyPtr,
    len: usize,
    size: usize,
    compare: impl Fn(AnyPtr, AnyPtr) -> i32,
) -> AnyPtr {
    let bytes = base.reinterpret_cast::<u8>();
    (0..len)
        .map(|i| bytes.offset(i * size).to_any())
        .find(|element| compare(key.clone(), element.clone()) == 0)
        .unwrap_or_default()
}

pub fn c_lsearch(
    key: AnyPtr,
    base: AnyPtr,
    len: crate::Ptr<usize>,
    size: usize,
    compare: impl Fn(AnyPtr, AnyPtr) -> i32,
) -> AnyPtr {
    let count = len.read();
    let found = c_lfind(key.clone(), base.clone(), count, size, compare);
    if !found.is_null() {
        return found;
    }
    let from = key.reinterpret_cast::<u8>();
    let to = base.reinterpret_cast::<u8>().offset(count * size);
    for b in 0..size {
        to.offset(b).write(from.offset(b).read());
    }
    len.write(count + 1);
    to.to_any()
}

// The tree of tsearch. A node is a pointer to its key, and the nodes are in the
// order of the keys.
pub struct Tree {
    nodes: Vec<Ptr<AnyPtr>>,
}

impl ByteRepr for Tree {
    const IS_OBJECT: bool = true;
}

impl Tree {
    fn find(
        tree: &Ptr<Tree>,
        key: &AnyPtr,
        compare: impl Fn(AnyPtr, AnyPtr) -> i32,
    ) -> Result<usize, usize> {
        // The function may use the tree.
        let nodes = tree.with(|tree| tree.nodes.clone());
        nodes.binary_search_by(|node| compare(key.clone(), node.read()).cmp(&0).reverse())
    }
}

pub fn c_tsearch(
    key: AnyPtr,
    root: Ptr<AnyPtr>,
    compare: impl Fn(AnyPtr, AnyPtr) -> i32,
) -> AnyPtr {
    if root.is_null() {
        return AnyPtr::default();
    }
    if root.read().is_null() {
        root.write(Ptr::alloc(Tree { nodes: Vec::new() }).to_any());
    }
    let tree = root.read().downcast::<Tree>();
    match Tree::find(&tree, &key, compare) {
        Ok(i) => tree.with(|tree| tree.nodes[i].to_any()),
        Err(i) => {
            let node = Ptr::alloc(key);
            tree.with_mut(|tree| tree.nodes.insert(i, node.clone()));
            node.to_any()
        }
    }
}

pub fn c_tfind(key: AnyPtr, root: Ptr<AnyPtr>, compare: impl Fn(AnyPtr, AnyPtr) -> i32) -> AnyPtr {
    if root.is_null() || root.read().is_null() {
        return AnyPtr::default();
    }
    let tree = root.read().downcast::<Tree>();
    let found = Tree::find(&tree, &key, compare);
    found.map_or_else(
        |_| AnyPtr::default(),
        |i| tree.with(|tree| tree.nodes[i].to_any()),
    )
}

/// The result is a node that isn't deleted, or a pointer that isn't null if
/// there is none, as for the root in C.
pub fn c_tdelete(
    key: AnyPtr,
    root: Ptr<AnyPtr>,
    compare: impl Fn(AnyPtr, AnyPtr) -> i32,
) -> AnyPtr {
    if root.is_null() || root.read().is_null() {
        return AnyPtr::default();
    }
    let tree = root.read().downcast::<Tree>();
    let Ok(i) = Tree::find(&tree, &key, compare) else {
        return AnyPtr::default();
    };
    tree.with_mut(|tree| tree.nodes.remove(i)).delete();
    let parent = tree.with(|tree| tree.nodes.get(i.saturating_sub(1)).cloned());
    match parent {
        Some(parent) => parent.to_any(),
        None => {
            tree.delete();
            root.write(AnyPtr::default());
            root.to_any()
        }
    }
}

/// Visits the nodes as if the tree were balanced: an inner node before, between
/// and after its subtrees, and a leaf once.
pub fn c_twalk(root: AnyPtr, action: impl Fn(AnyPtr, u32, i32)) {
    fn walk(nodes: &[Ptr<AnyPtr>], depth: i32, action: &impl Fn(AnyPtr, u32, i32)) {
        if let [leaf] = nodes {
            return action(leaf.to_any(), 3, depth);
        }
        let middle = nodes.len() / 2;
        if let Some(node) = nodes.get(middle) {
            action(node.to_any(), 0, depth);
            walk(&nodes[..middle], depth + 1, action);
            action(node.to_any(), 1, depth);
            walk(&nodes[middle + 1..], depth + 1, action);
            action(node.to_any(), 2, depth);
        }
    }
    if !root.is_null() {
        let nodes = root.downcast::<Tree>().with(|tree| tree.nodes.clone());
        walk(&nodes, 0, &action);
    }
}

pub fn c_tdestroy(root: AnyPtr, free: impl Fn(AnyPtr)) {
    if root.is_null() {
        return;
    }
    let tree = root.downcast::<Tree>();
    for node in tree.with_mut(|tree| std::mem::take(&mut tree.nodes)) {
        free(node.read());
        node.delete();
    }
    tree.delete();
}

#[derive(
    Clone,
    Record,
    ZeroInitialization,
    DefaultConstructible,
    TriviallyDefaultConstructible,
    CopyConstructible,
    MoveConstructible,
    Swappable,
    TriviallyCopyable,
    FnPtrArg,
)]
#[byte_size(16)]
pub struct TableEntry {
    #[offset(0)]
    pub key: Ptr<i8>,
    #[offset(8)]
    pub data: AnyPtr,
}

/// The entry in the unsafe model.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Entry {
    pub key: *mut libc::c_char,
    pub data: *mut libc::c_void,
}

impl ByteRepr for Entry {}

crate::constructor::impl_trivial_copy_move!(Entry,);

crate::constructor::impl_default_by_zeroed!(Entry,);

struct Table {
    entries: HashMap<Vec<u8>, Ptr<TableEntry>>,
    capacity: usize,
}

runtime_static! {
    // The table of hsearch.
    static TABLE: RefCell<Option<Table>> = const { RefCell::new(None) };
}

pub fn c_hcreate(capacity: usize) -> i32 {
    TABLE.with(|table| {
        let mut table = table.borrow_mut();
        let is_new = table.is_none();
        if is_new {
            *table = Some(Table {
                entries: HashMap::new(),
                capacity: capacity.max(3),
            });
        }
        is_new as i32
    })
}

pub fn c_hdestroy() {
    TABLE.with(|table| table.borrow_mut().take());
}

pub fn c_hsearch(item: TableEntry, action: u32) -> Ptr<TableEntry> {
    let key = item.key.to_c_u8_bytes();
    let result = TABLE.with(|table| {
        let mut table = table.borrow_mut();
        let table = table.as_mut().ok_or(libc::EINVAL)?;
        if let Some(entry) = table.entries.get(&key) {
            return Ok(entry.clone());
        }
        // FIND
        if action == 0 {
            return Err(libc::ESRCH);
        }
        if table.entries.len() >= table.capacity {
            return Err(libc::ENOMEM);
        }
        Ok(table.entries.entry(key).or_insert(Ptr::alloc(item)).clone())
    });
    result.unwrap_or_else(|error| {
        cpp2rust_errno().write(error);
        Ptr::null()
    })
}

// An element of insque begins with pointers to the next and the previous one.
pub fn c_insque(element: AnyPtr, previous: AnyPtr) {
    let links = element.reinterpret_cast::<AnyPtr>();
    links.offset(1).write(previous.clone());
    if previous.is_null() {
        links.write(AnyPtr::default());
        return;
    }
    let before = previous.reinterpret_cast::<AnyPtr>();
    let next = before.read();
    before.write(element.clone());
    links.write(next.clone());
    if !next.is_null() {
        next.reinterpret_cast::<AnyPtr>().offset(1).write(element);
    }
}

pub fn c_remque(element: AnyPtr) {
    let links = element.reinterpret_cast::<AnyPtr>();
    let (next, previous) = (links.read(), links.offset(1).read());
    if !next.is_null() {
        let next = next.reinterpret_cast::<AnyPtr>();
        next.offset(1).write(previous.clone());
    }
    if !previous.is_null() {
        previous.reinterpret_cast::<AnyPtr>().write(next);
    }
}
