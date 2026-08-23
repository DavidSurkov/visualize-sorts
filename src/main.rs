mod renderer;
mod rng;
mod sorting;
use std::{sync::mpsc, thread, time::Duration};

use sorting::bubble::Bubble;

fn main() {
    let mut bubble = Bubble::new(rng::generate_random_vec(33, 2, 20));
    let (tx, rx) = mpsc::channel();

    thread::spawn(move || {
        bubble.sort(tx);
    });

    for msg in rx {
        match msg {
            sorting::SortEvent::Swap(a, b, arr) => {
                renderer::draw_vertical_bars(&arr, (a, b));
            }
            sorting::SortEvent::Compare(a, b, arr) => {
                renderer::draw_vertical_bars(&arr, (a, b));
            }
        }
        thread::sleep(Duration::from_millis(10));
    }
}
