use glam::Vec3;

#[derive(Clone, Copy, Debug)]
pub struct Aabb {
    pub min: Vec3,
    pub max: Vec3,
}

impl Aabb {
    pub const EMPTY: Aabb = Aabb {min: Vec3::INFINITY, max: Vec3::NEG_INFINITY};

    pub fn grow(self, point: Vec3) -> Aabb {
        Aabb {min: self.min.min(point), max: self.max.max(point)}
    }

    pub fn union(self, other: Aabb) -> Aabb {
        Aabb {min: self.min.min(other.min), max: self.max.max(other.max)}
    }

    pub fn center(&self) -> Vec3 {
        (self.min + self.max) * 0.5
    }

    pub fn hit(&self, origin: Vec3, inv_dir: Vec3, t_min: f32, t_max: f32) -> bool {
        let t_at_min_planes = (self.min - origin) * inv_dir;
        let t_at_max_planes = (self.max - origin) * inv_dir;
        let near = t_at_min_planes.min(t_at_max_planes).max_element().max(t_min);
        let far = t_at_min_planes.max(t_at_max_planes).min_element().min(t_max);
        near <= far
    }
}

struct Node { 
    bounds: Aabb, 
    // Leaf: index of the first primitive in `order`. Interior: index of the right child 
    // (the left child is always the next node). 
    first: u32, 
    // Number of primitives in a leaf; 0 marks an interior node. 
    count: u32, 
}

// Bounding volume hierarchy over any list of primitives, built by a median split
pub struct Bvh {
    nodes: Vec<Node>,
    order: Vec<u32>,
}

const LEAF_SIZE: usize = 4;
impl Bvh {
    pub fn build(boxes: &[Aabb]) -> Bvh {
        let mut bvh = Bvh {nodes: Vec::new(), order: (0..boxes.len() as u32).collect()};
        if !boxes.is_empty() {
            let centers: Vec<Vec3> = boxes.iter().map(Aabb::center).collect();
            bvh.build_node(boxes, &centers, 0, boxes.len());
        }
        bvh
    }

    fn build_node(&mut self, boxes: &[Aabb], centers: &[Vec3], start: usize, end: usize) -> usize {
        let index = self.nodes.len();
        let primitives = &self.order[start..end];
        let bounds = primitives.iter().fold(Aabb::EMPTY, |so_far, &primitive| so_far.union(boxes[primitive as usize]));
        let center_bounds = primitives.iter().fold(Aabb::EMPTY, |so_far, &primitive| so_far.grow(centers[primitive as usize]));
        let extent = center_bounds.max - center_bounds.min;
        self.nodes.push(Node {bounds, first: start as u32, count: (end - start) as u32});
        if end - start <= LEAF_SIZE || extent.max_element() <= 0.0 {
            return index; // leaf
        }

        // splitting on the longest axis of the centers, at median primitive
        let axis = if extent.x >= extent.y && extent.x >= extent.z {0} else if extent.y >= extent.z {1} else {2};
        let middle = (start + end) /2;
        self.order[start..end].select_nth_unstable_by(middle - start, |&left, &right| {
            centers[left as usize][axis].total_cmp(&centers[right as usize][axis])
        });
        self.build_node(boxes, centers, start, middle);
        let right = self.build_node(boxes, centers, middle, end);
        self.nodes[index].first = right as u32;
        self.nodes[index].count = 0;
        index
    }

    pub fn closest<Payload>(&self, origin: Vec3, direction: Vec3, t_min: f32, mut t_max: f32, mut test: impl FnMut(usize, f32) -> Option<(f32, Payload)>,) -> Option<(f32, Payload)> {
        if self.nodes.is_empty() {
            return None;
        }
        let inv_dir = direction.recip();
        let mut best = None;
        let mut stack = [0usize; 64];
        let mut top = 1;
        while top > 0 {
            top -= 1;
            let index = stack[top];
            let node = &self.nodes[index];
            if !node.bounds.hit(origin, inv_dir, t_min, t_max) {
                continue;
            }
            if node.count > 0 {
                let first = node.first as usize;
                for &primitive in &self.order[first..first + node.count as usize] {
                    if let Some((distance, payload)) = test(primitive as usize, t_max) {
                        t_max = distance; // boxes and triangles will have to beat this hit
                        best = Some((distance, payload));
                    }
                }
            } else {
                stack[top] = node.first as usize; // right child
                stack[top + 1] = index + 1; // left child visited first
                top += 2;
            }
        }
        best
    }
}