pub trait ArraySliceOf {
  type T;

  fn slice_of<const S: usize>(&self, i: usize) -> &[Self::T; S];

  fn slice_of_mut<const S: usize>(&mut self, i: usize) -> &mut [Self::T; S];
}

impl<T> ArraySliceOf for [T] {
  type T = T;

  fn slice_of<const S: usize>(&self, i: usize) -> &[T; S] {
    self[i..].first_chunk::<S>().unwrap()
  }

  fn slice_of_mut<const S: usize>(&mut self, i: usize) -> &mut [T; S] {
    self[i..].first_chunk_mut::<S>().unwrap()
  }
}

impl<const N: usize, T> ArraySliceOf for [T; N] {
  type T = T;

  fn slice_of<const S: usize>(&self, i: usize) -> &[T; S] {
    self[i..].first_chunk::<S>().unwrap()
  }

  fn slice_of_mut<const S: usize>(&mut self, i: usize) -> &mut [T; S] {
    self[i..].first_chunk_mut::<S>().unwrap()
  }
}
