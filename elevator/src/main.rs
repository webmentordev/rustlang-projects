use std::collections::BTreeSet;

#[derive(Clone, Copy, PartialEq)]
enum Direction {
    Up,
    Down,
    Idle,
    Stay,
}

#[derive(Debug)]
struct Elevator {
    floors: Vec<String>,
    stops_count: usize,
    direction: Direction,
    stops: BTreeSet<i32>,
}

impl Elevator {
    fn new() -> Self {
        let floors: Vec<String> = vec!["B", "G", "M", "1", "2", "3", "4", "5", "6"]
            .into_iter()
            .map(|val| val.to_string())
            .collect();

        let stops_count = floors.len() as usize;

        Elevator {
            floors,
            stops_count,
            direction: Direction::Idle,
            stops: BTreeSet::new(),
        }
    }
}

fn main() {
    let elevator = Elevator::new();
    let total_floors = elevator.stops_count;

    println!("Total floors: {}", total_floors);
}
