use std::collections::HashMap;
pub struct Solution;

impl Solution {
    pub const YEAR: u32 = 2026;
    pub const DAY: u32 = 1;
}

impl crate::Solution for Solution {
    fn year(&self) -> u32 {
        Self::YEAR
    }

    fn day(&self) -> u32 {
        Self::DAY
    }

    #[allow(unused_variables)]
    fn part_1(&self, input: &str) -> String {
        let items: Vec<&str> = input.lines().collect();

        let mut map = HashMap::<&str, u32>::new();

        for (i, item) in items.iter().enumerate() {
            *map.entry(*item).or_insert(0) += 1;
        }
        // [{"32":1}, "33":2]
        let mut ids: Vec<(&&str, &u32)> = map.iter().collect();  // tuple in parens


        ids.sort_by(|a,b|  b.1.cmp(a.1));

        let top3: Vec<_> = ids.into_iter().take(3).collect();



        let x: u32 = top3[0].0.parse().unwrap();
        let y: u32 = top3[1].0.parse().unwrap();
        let z: u32 = top3[2].0.parse().unwrap();

        let item_id = x * y * z;

        return item_id.to_string();
    }

    #[allow(unused_variables)]
    fn part_2(&self, input: &str) -> String {
              let items: Vec<&str> = input.lines().collect();

                let mut map = HashMap::<&str, u32>::new();

                for (i, item) in items.iter().enumerate() {
                    *map.entry(*item).or_insert(0) += 1;
                }
                // [{"32":1}, "33":2]
                let mut ids: Vec<(&&str, &u32)> = map.iter().collect();  // tuple in parens


                ids.sort_by(|a,b|  a.1.cmp(b.1));
                let least3: Vec<_> = ids.into_iter().take(3).collect();

                let x: u32 = least3[0].0.parse().unwrap();
                let y: u32 = least3[1].0.parse().unwrap();
                let z: u32 = least3[2].0.parse().unwrap();


                let item_id = x * y * z;

                return item_id.to_string();
    }

    fn expected(&self) -> (Option<&'static str>, Option<&'static str>) {
        // Lock in your answers once a part is solved, e.g.
        // (Some("1234"), Some("5678")). The runner then fails if a later
        // edit changes the result.
        (None, None)
    }
}
