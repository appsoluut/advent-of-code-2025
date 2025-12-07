pub enum Rotate {
    Left,
    Right,
}

pub struct Safe {
    position: u8
}

impl Safe {
    const MAX_POSITION: u8 = 99;

    pub fn rotate(&mut self, direction: Rotate, distance: u8) {
        self.position = match direction {
            Rotate::Left => self.wrapping_sub(distance),
            Rotate::Right => self.wrapping_add(distance),
        }
    }

    fn wrapping_add(&self, distance: u8) -> u8 {
        let max = Self::MAX_POSITION + 1;
        (self.position + distance) % max
    }

    fn wrapping_sub(&self, distance: u8) -> u8 {
        let max = Self::MAX_POSITION + 1;
        (self.position + max - distance) % max
    }
}

impl Safe {
    fn new(start_position: u8) -> Safe {
        Self {
            position: start_position
        }
    }
}

fn main() {
    println!("Hello, world!");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_safe_starts_at_50() {
        let safe = Safe::new(50);
        assert_eq!(safe.position, 50);
    }

    #[test]
    fn test_rotation_to_r8_from_11_results_in_19() {
        let mut safe = Safe::new(11);
        safe.rotate(Rotate::Right, 8);
        assert_eq!(safe.position, 19);
    }

    #[test]
    fn test_rotation_to_r8_than_l19_results_in_0() {
        let mut safe = Safe::new(11);
        safe.rotate(Rotate::Right, 8);
        safe.rotate(Rotate::Left, 19);
        assert_eq!(safe.position, 0);
    }

    #[test]
    fn test_rotation_l1_from_0_results_in_99() {
        let mut safe = Safe::new(0);
        safe.rotate(Rotate::Left, 1);
        assert_eq!(safe.position, 99);
    }
}