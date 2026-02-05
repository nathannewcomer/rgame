struct Point3 {
    x: f32,
    y: f32,
    z: f32
}

struct Mat4 {
    values: [f32; 16]
}

impl Mat4 {
    fn get(&self, col: usize, row: usize) -> f32 {
        return self.values[col * 4 + row];
    }

    fn set(&mut self, col: usize, row: usize, val: f32) {
        self.values[col * 4 + row] = val;
    }
}