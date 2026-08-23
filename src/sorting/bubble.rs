use std::sync::mpsc::Sender;

use crate::sorting::{SortEvent, Sortable};

#[derive(Debug)]
pub struct Bubble<T: PartialOrd> {
    arr: Sortable<T>,
}

impl<T: PartialOrd + Clone> Bubble<T> {
    pub fn new(arr: Sortable<T>) -> Self {
        Self { arr }
    }

    pub fn sort(&mut self, sender: Sender<SortEvent<T>>) {
        let len = self.arr.len();
        for i in 0..len {
            for j in 0..len - i - 1 {
                sender
                    .send(SortEvent::Compare(j, j + 1, self.arr.clone()))
                    .unwrap();
                if self.arr[j] > self.arr[j + 1] {
                    sender
                        .send(SortEvent::Swap(j, j + 1, self.arr.clone()))
                        .unwrap();
                    self.arr.swap(j, j + 1);
                }
            }
        }
    }
}
