#[derive(Debug)]
pub struct Bubble<T: PartialOrd> {
    arr: Vec<T>,
    i: usize,
    j: usize,
}

impl<T: PartialOrd> Bubble<T> {
    pub fn new(arr: Vec<T>) -> Self {
        Self { arr, i: 0, j: 0 }
    }

    pub fn values(&self) -> &[T] {
        &self.arr
    }
}

impl<T: PartialOrd> Iterator for Bubble<T> {
    type Item = (usize, usize);

    fn next(&mut self) -> Option<Self::Item> {
        if self.arr.is_empty() || self.i == self.arr.len() - 1 {
            return None;
        }
        let current_j = self.j;

        if self.arr[self.j] > self.arr[self.j + 1] {
            self.arr.swap(self.j, self.j + 1);
        }
        self.j += 1;

        if self.j == self.arr.len() - 1 - self.i {
            self.j = 0;
            self.i += 1;
        }

        Some((current_j, current_j + 1))
    }
}
