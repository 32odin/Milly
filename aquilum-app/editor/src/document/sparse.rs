use std::collections::HashMap;
use std::ops::RangeInclusive;

pub struct Sparse<T>(HashMap<usize, T>);

impl<T> Default for Sparse<T> {
    fn default() -> Self {
        Sparse(HashMap::new())
    }
}

impl<T> Sparse<T> {
    pub fn get(&self, line: usize) -> Option<&T> {
        self.0.get(&line)
    }

    pub fn get_mut(&mut self, line: usize) -> Option<&mut T> {
        self.0.get_mut(&line)
    }

    pub fn insert(&mut self, line: usize, value: T) {
        self.0.insert(line, value);
    }

    pub fn remove(&mut self, line: usize) -> Option<T> {
        self.0.remove(&line)
    }

    pub fn clear(&mut self) {
        self.0.clear();
    }

    pub fn retain(&mut self, keep: impl Fn(usize) -> bool) {
        self.0.retain(|line, _| keep(*line));
    }

    pub fn iter(&self) -> impl Iterator<Item = (usize, &T)> {
        self.0.iter().map(|(line, value)| (*line, value))
    }

    pub fn shift(&mut self, by: usize) {
        self.0 = std::mem::take(&mut self.0).into_iter().map(|(line, value)| (line + by, value)).collect();
    }

    pub fn splice(&mut self, lines: RangeInclusive<usize>, count: usize) {
        let (first, last) = (*lines.start(), *lines.end());
        self.0 = std::mem::take(&mut self.0)
            .into_iter()
            .filter(|(line, _)| !lines.contains(line))
            .map(|(line, value)| (if line > last { line - last - 1 + first + count } else { line }, value))
            .collect();
    }
}
