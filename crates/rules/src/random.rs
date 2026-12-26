//! The random generator mulberry32, in whole numbers.

/// Its whole state is one signed number, as the golden logs write it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Random(pub i32);

impl Random {
    fn draw(&mut self) -> u32 {
        let a = (self.0 as u32).wrapping_add(0x6d2b_79f5);
        self.0 = a as i32;
        let t = (a ^ (a >> 15)).wrapping_mul(1 | a);
        let t = t.wrapping_add((t ^ (t >> 7)).wrapping_mul(61 | t)) ^ t;
        t ^ (t >> 14)
    }

    /// True in so many of a hundred cases. Always one draw.
    pub fn chance(&mut self, percent: u32) -> bool {
        u64::from(self.draw()) * 100 < u64::from(percent) << 32
    }

    /// One of the list, which is not empty. Always one draw.
    pub fn pick<T: Copy>(&mut self, list: &[T]) -> T {
        list[((u64::from(self.draw()) * list.len() as u64) >> 32) as usize]
    }
}
