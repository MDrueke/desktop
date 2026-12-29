//! The tests' memory: small pieces come from the thread's own lists, and go back to the
//! lists of the thread that frees them. Drawing a frame asks for a hundred thousand of
//! them, for as long as the frame, and the user flows (`app::flow_tests`) draw thousands.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::ptr::null_mut;

/// Sizes go by steps of `STEP` bytes, up to `STEP * SIZES`: the system has the others.
const STEP: usize = 16;
const SIZES: usize = 64;
const BLOCK: usize = 256 * 1024;

struct Lists {
    /// The free pieces of each size, each holding where the next one is.
    free: [Cell<*mut u8>; SIZES],
    /// What is left of the block being cut.
    block: Cell<*mut u8>,
    left: Cell<usize>,
}

thread_local! {
    // Without a destructor, so that it is there from a thread's first piece to its last.
    static LISTS: Lists = const {
        Lists {
            free: [const { Cell::new(null_mut()) }; SIZES],
            block: Cell::new(null_mut()),
            left: Cell::new(0),
        }
    };
}

pub struct Memory;

#[global_allocator]
static MEMORY: Memory = Memory;

fn size_of(layout: Layout) -> Option<usize> {
    let small = layout.align() <= STEP && layout.size() <= STEP * SIZES;
    small.then(|| layout.size().saturating_sub(1) / STEP)
}

// SAFETY: a small piece is a multiple of `STEP` from the start of a block that is aligned to
// it, is in one list at most, and only its thread takes from a list. The size's list is
// found from the layout alone, which is the same when the piece is freed.
unsafe impl GlobalAlloc for Memory {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let Some(size) = size_of(layout) else {
            return unsafe { System.alloc(layout) };
        };
        LISTS.with(|lists| {
            let piece = lists.free[size].get();
            if !piece.is_null() {
                lists.free[size].set(unsafe { piece.cast::<*mut u8>().read() });
                return piece;
            }
            let bytes = (size + 1) * STEP;
            if lists.left.get() < bytes {
                let block = Layout::from_size_align(BLOCK, STEP).expect("a block's layout");
                let made = unsafe { System.alloc(block) };
                if made.is_null() {
                    return made;
                }
                lists.block.set(made);
                lists.left.set(BLOCK);
            }
            let piece = lists.block.get();
            lists.block.set(unsafe { piece.add(bytes) });
            lists.left.set(lists.left.get() - bytes);
            piece
        })
    }

    unsafe fn dealloc(&self, piece: *mut u8, layout: Layout) {
        let Some(size) = size_of(layout) else {
            return unsafe { System.dealloc(piece, layout) };
        };
        LISTS.with(|lists| {
            unsafe { piece.cast::<*mut u8>().write(lists.free[size].get()) };
            lists.free[size].set(piece);
        });
    }

    unsafe fn realloc(&self, piece: *mut u8, layout: Layout, bytes: usize) -> *mut u8 {
        let new = unsafe { Layout::from_size_align_unchecked(bytes, layout.align()) };
        match (size_of(layout), size_of(new)) {
            (None, None) => unsafe { System.realloc(piece, layout, bytes) },
            (Some(old), Some(new)) if old == new => piece,
            _ => {
                let made = unsafe { self.alloc(new) };
                if !made.is_null() {
                    let kept = layout.size().min(bytes);
                    unsafe { piece.copy_to_nonoverlapping(made, kept) };
                    unsafe { self.dealloc(piece, layout) };
                }
                made
            }
        }
    }
}
