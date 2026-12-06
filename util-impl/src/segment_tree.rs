use std::ops::{Add, Sub};

use crate::debug_assert_ge;

pub trait SegmentTreeValue: Clone + Add<Output = Self> + Sub<Output = Self> + Sized {}

impl<T: Clone + Add<Output = Self> + Sub<Output = Self>> SegmentTreeValue for T {}

pub struct SegmentTree<T> {
  //                               16
  //               8                               17
  //       4               9               18              19
  //   2       5       10      11      20      21      22      23
  // 1   3   6   7   12  13  14  15  24  25  26  27  28  29  30  31 ...
  tree: Vec<T>,
}

impl<T> SegmentTree<T>
where
  T: SegmentTreeValue,
{
  fn levels_for_tree(len: usize) -> u32 {
    (len + 1).bit_width()
  }

  fn levels(&self) -> u32 {
    Self::levels_for_tree(self.tree.len())
  }

  pub fn new(initial_values: Vec<T>) -> Self {
    debug_assert_ne!(initial_values.len(), 0);

    let mut tree = initial_values;
    let len = tree.len();

    for level in 1..Self::levels_for_tree(len) {
      let start_idx = (1 << level) - 1;
      let child_step_size = 1 << (level - 1);
      let sibling_step_size = 2 << level;

      for i in (start_idx..len).step_by(sibling_step_size) {
        tree[i] = tree[i].clone() + tree[i - child_step_size].clone();
        if i + child_step_size < len {
          tree[i] = tree[i].clone() + tree[i + child_step_size].clone();
        }
      }
    }

    Self { tree }
  }

  fn level_of_index(i: usize) -> u32 {
    (i + 1).trailing_zeros()
  }

  pub fn get(&self, i: usize) -> T {
    if i.is_multiple_of(2) {
      return self.tree[i].clone();
    }

    let level = Self::level_of_index(i);
    debug_assert_ge!(level, 1);
    let child_step_size = 1 << (level - 1);
    let mut result = self.tree[i].clone() - self.tree[i - child_step_size].clone();
    if i + child_step_size < self.tree.len() {
      result = result - self.tree[i + child_step_size].clone();
    }
    result
  }

  pub fn set(&mut self, mut i: usize, val: T) {
    let difference = val.clone() - self.tree[i].clone();
    self.tree[i] = val;

    for level in (Self::level_of_index(i) + 1)..self.levels() {
      i = i & (i - 1);
      i |= 1 << level;
      if i < self.tree.len() {}
    }
  }
}
