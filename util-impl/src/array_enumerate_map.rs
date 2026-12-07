pub trait ArrayEnumerateMap {
  type T;
  type Mapped<U>;

  fn enumerate_map<U, F: FnMut(usize, Self::T) -> U>(self, f: F) -> Self::Mapped<U>;
}

impl<T, const N: usize> ArrayEnumerateMap for [T; N] {
  type T = T;
  type Mapped<U> = [U; N];

  fn enumerate_map<U, F: FnMut(usize, Self::T) -> U>(self, mut f: F) -> Self::Mapped<U> {
    let mut i = 0;
    self.map(|v| {
      let v = f(i, v);
      i += 1;
      v
    })
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn test_simple() {
    assert_eq!([10, 20, 30].enumerate_map(|i, v| 2 * i + v), [10, 22, 34]);
  }
}
