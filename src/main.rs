mod renderer;
mod rng;
mod sorting;
use std::{thread, time::Duration};

use sorting::bubble::Bubble;

fn main() {
    //let start = Instant::now();
    let mut bubble = Bubble::new(rng::generate_random_vec(50, 2, 20));
    //println!("GENERATED {:?}", start.elapsed());
    //bubble.sort();
    //println!("SORTED {:?}", start.elapsed());
    //println!("Initial array state: {:?}", bubble.values());
    while let Some((first, second)) = bubble.next() {
        renderer::draw_vertical_bars(bubble.values(), (first, second));
        thread::sleep(Duration::from_millis(20));
        //println!("First: {:?}; Second: {:?}", first, second);
        //println!("Array state: {:?}", bubble.values());
    }
}
