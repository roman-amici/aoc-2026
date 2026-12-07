use std::{cmp::Reverse, collections::{BinaryHeap, HashMap, HashSet}, fs::File, io::{BufRead, BufReader}, path::PathBuf};

pub fn run(input_file: PathBuf, part: u8) {
    let value = match part {
        1 => part_1(input_file),
        2 => part_2(input_file),
        _ => {
            println!("Part {} not implemented", part);
            return;
        }
    };

    println!("{}", value);
}

fn read_input(input_file : PathBuf) -> Vec<(u64, Vec<u64>)>{
    let file = File::open(input_file).expect("Could not open file.");
    let reader = BufReader::new(file);

    let mut lines : Vec<(u64, Vec<u64>)>  = vec![];

    for line in reader.lines() {
        let line = line.expect("Failed to read line");

        let mut splits = line.split('-');

        let node = splits.next().expect("No node.");
        let node_num = node.parse().expect("Node was not a number");

        let list = splits
            .next()
            .expect("No list")
            .split(',')
            .map(|num| num.parse().expect("Failed to parse list element"))
            .collect();

        lines.push((node_num, list));
    }

    lines
}

#[derive(Eq, PartialEq)]
struct GraphMove{
    path_length : u64,
    start : u64,
    end : u64
}

impl PartialOrd for GraphMove {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Reverse(self.path_length).partial_cmp(&Reverse(other.path_length))
    }
}

impl Ord for GraphMove {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        Reverse(self.path_length).cmp(&Reverse(other.path_length))
    }
}

struct Graph {
    data : HashMap<u64,HashSet<u64>>
}

impl Graph {

    fn new(connections : Vec<(u64,Vec<u64>)>) -> Self {
        let mut graph = Graph{data :  HashMap::new()};

        for (node,conns) in connections {
            for destination in conns {
                graph.add_connection(node, destination);
                graph.add_connection(destination, node);

            }
        }

        graph
    }

    pub fn add_connection(&mut self, source : u64, destination : u64) {
        if let Some(set) = self.data.get_mut(&source) {
            set.insert(destination);
        } else {
            let mut set = HashSet::new();
            set.insert(destination);
            self.data.insert(source, set);
        };
    }

    pub fn shortest_path(&self, source : u64, destination : u64) -> u64 {
        let mut pqueue : BinaryHeap<GraphMove> = BinaryHeap::new();
        let mut visited: HashSet<u64> = HashSet::new();

        pqueue.push(GraphMove { path_length: 0, start: 0, end: source });

        while let Some(move_to) = pqueue.pop() {
            if visited.contains(&move_to.end) {
                continue;
            }

            if move_to.end == destination {
                // minus 1 from initialization
                return (1 + move_to.path_length) - 1;
            }

            visited.insert(move_to.end);

            for next_node in self.data.get(&move_to.end).unwrap().iter() {
                pqueue.push(GraphMove { path_length: 1 + move_to.path_length, start: move_to.end, end: *next_node });
            };
        }

        panic!("No path from {} to {}", source, destination);
    }

    pub fn find_grid_corners(&self) -> Vec<u64> {

        let mut grid_edge_nodes = vec![];

        for (node, edges) in self.data.iter() {
            if edges.len() == 2 {
                grid_edge_nodes.push(*node);
            }
        }

        grid_edge_nodes
    }

    pub fn find_center(&self) -> u64 {

        let corners = self.find_grid_corners();

        for start in self.data.keys().copied() {

            let distance = self.shortest_path(start, corners[0]);
            let mut found = true;
            for end in corners.iter().skip(1) {
                let d = self.shortest_path(start, *end);

                if d != distance {
                    found = false;
                    break;
                }
            }

            if found {
                return start;
            }
        }

        panic!("No center found");
    }

    pub fn make_grid(&self, top_left_node : u64, orientation : bool) -> Grid {

        let mut visited: HashSet<u64> = HashSet::new();
        let mut grid : Grid = HashMap::new();
        grid.insert(top_left_node, (0,0));
        visited.insert(top_left_node);

        let mut pqueue : BinaryHeap<GraphMove> = BinaryHeap::new();

        let (right_node, down_node) = if orientation {
            let right = self.data[&top_left_node].iter().cloned().nth(0).unwrap();
            let down = self.data[&top_left_node].iter().cloned().nth(1).unwrap();

            (right,down)
        } else {
            let right = self.data[&top_left_node].iter().cloned().nth(1).unwrap();
            let down = self.data[&top_left_node].iter().cloned().nth(0).unwrap();

            (right,down)
        };


        pqueue.push(GraphMove { path_length: 1, start: top_left_node, end: right_node });
        grid.insert(right_node, (0,1));

        pqueue.push(GraphMove { path_length: 1, start: top_left_node, end: down_node });
        grid.insert(down_node, (1,0));

        while let Some(move_to) = pqueue.pop() {
            if visited.contains(&move_to.end) {
                continue;
            }

            visited.insert(move_to.end);

            let neighbors = self.data.get(&move_to.end).unwrap();

            let unmapped_neighbors : Vec<u64> = neighbors.iter().cloned().filter(|node| !grid.contains_key(node)).collect();
            // 0 - we're done
            // 1 - we're on an edge, figure out which edge
            if unmapped_neighbors.len() == 1 {
                let (row,col) = grid.get(&move_to.end).unwrap().clone();

                // Top
                if row == 0 {

                }
            
            }

            for next_node in self.data.get(&move_to.end).unwrap().iter() {
                pqueue.push(GraphMove { path_length: 1 + move_to.path_length, start: move_to.end, end: *next_node });
            };
        }

        grid

    }
}

type Grid = HashMap<u64, (usize,usize)>;

fn part_2(input_file : PathBuf) -> u64 {
    let input = read_input(input_file);
    let graph = Graph::new(input);

    graph.make_grid();

    todo!();
}

fn part_1(input_file : PathBuf) -> u64 {
    let input = read_input(input_file);
    let graph = Graph::new(input);

    graph.find_center()
}