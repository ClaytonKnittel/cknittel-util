use std::ops::{Add, Sub};

pub trait SegmentTreeValue: Clone + Add<Output = Self> + Sub<Output = Self> + Sized {}

impl<T: Clone + Add<Output = Self> + Sub<Output = Self>> SegmentTreeValue for T {}

pub struct SegmentTree<T> {
  //               7
  //       3              11
  //   1       5       9      13
  // 0   2   4   6   8  10  12  14 ...
  tree: Vec<T>,
}

impl<T> SegmentTree<T>
where
  T: SegmentTreeValue,
{
  pub fn new(initial_values: Vec<T>) -> Self {
    debug_assert_ne!(initial_values.len(), 0);

    let mut tree = initial_values;
    let len = tree.len();

    for level in 1..(len + 1).bit_width() {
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
    let level = Self::level_of_index(i);
    let child_step_size = 1 << level;
    let result = self.tree[i] - self.tree[i - child_step_size];
  }

  pub fn set(i: usize, val: T) {}
}
