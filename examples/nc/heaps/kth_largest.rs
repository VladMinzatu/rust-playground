use std::cmp::Reverse;
use std::collections::BinaryHeap;

struct KthLargest {
    k: usize,
    heap: BinaryHeap<Reverse<i32>>, // min-heap holding the k largest values seen so far
}

impl KthLargest {
    pub fn new(k: i32, nums: Vec<i32>) -> Self {
        let k = k as usize;
        let mut this = Self {
            k,
            heap: BinaryHeap::with_capacity(k),
        };
        for n in nums {
            this.offer(n);
        }
        this
    }

    pub fn add(&mut self, val: i32) -> i32 {
        self.offer(val);
        // The heap holds k elements here (LeetCode guarantees at least k values overall).
        self.heap.peek().expect("fewer than k elements seen").0
    }

    /// Keep only the k largest values.
    fn offer(&mut self, val: i32) {
        if self.heap.len() < self.k {
            self.heap.push(Reverse(val));
        } else if let Some(mut smallest) = self.heap.peek_mut() {
            if val > smallest.0 {
                // Replace the top in place; the heap re-sifts when `smallest` drops.
                *smallest = Reverse(val);
            }
        }
    }
}

fn main() {
    // LeetCode example
    let mut kth = KthLargest::new(3, vec![4, 5, 8, 2]);
    assert_eq!(kth.add(3), 4);
    assert_eq!(kth.add(5), 5);
    assert_eq!(kth.add(10), 5);
    assert_eq!(kth.add(9), 8);
    assert_eq!(kth.add(4), 8);

    // Duplicates count as separate elements
    let mut kth = KthLargest::new(2, vec![1, 1]);
    assert_eq!(kth.add(1), 1); // [1,1,1] -> 2nd largest is 1
    assert_eq!(kth.add(2), 1); // [2,1,1,1] -> 1
    assert_eq!(kth.add(2), 2); // [2,2,1,1,1] -> 2

    // k = 1 with an empty start, negatives
    let mut kth = KthLargest::new(1, vec![]);
    assert_eq!(kth.add(-3), -3);
    assert_eq!(kth.add(-2), -2);
    assert_eq!(kth.add(-4), -2);

    // Initial list longer than k
    let mut kth = KthLargest::new(2, vec![0, 0, 0, 0, 7]);
    assert_eq!(kth.add(0), 0);
    assert_eq!(kth.add(9), 7);

    println!("All tests passed");
}