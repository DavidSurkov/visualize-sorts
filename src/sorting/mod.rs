pub mod bubble;

#[derive(Debug)]
pub enum SortEvent<T: PartialOrd> {
    Compare(usize, usize, Sortable<T>),
    Swap(usize, usize, Sortable<T>),
}

pub type Sortable<T> = Vec<T>;
