use crate::core::*;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Habit {
    pub id: String,
    pub name: String,
    pub target: String,
}
#[derive(Clone, PartialEq, Serialize, Deserialize)]
pub struct Plan {
    pub habits: Vec<Habit>,
    pub goal: usize,
    pub base: usize,
}
impl Default for Plan {
    fn default() -> Self {
        Self {
            goal: 5,
            base: 6,
            habits: [
                "Problem Solving",
                "Core CS Learning",
                "Project Preparation",
                "Exercise or Walking",
                "Post on X",
                "Plan Tomorrow",
            ]
            .into_iter()
            .enumerate()
            .map(|(i, name)| Habit {
                id: i.to_string(),
                name: name.into(),
                target: if i < 3 { "60 minutes" } else { "" }.into(),
            })
            .collect(),
        }
    }
}
#[derive(Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Data {
    pub plans: BTreeMap<i32, Plan>,
    pub checks: BTreeSet<(i32, String)>,
}
impl Data {
    pub fn plan(&self, d: i32) -> Option<&Plan> {
        self.plans.range(..=d).next_back().map(|(_, p)| p)
    }
    pub fn count(&self, d: i32, id: &str) -> (usize, usize) {
        let mut k = 0;
        let mut n = 0;
        if let Some(p) = self.plan(d) {
            for h in &p.habits {
                if id.is_empty() || id == h.id {
                    n += 1;
                    k += usize::from(self.checks.contains(&(d, h.id.clone())))
                }
            }
        }
        (k, n)
    }
    pub fn stats(&self, start: i32, end: i32, id: &str) -> Stats {
        let mut s = Stats::default();
        for d in start..=end {
            if let Some(p) = self.plan(d) {
                let (k, n) = self.count(d, id);
                s.day(k, n, p.goal, p.base, d == end)
            }
        }
        s
    }
    pub fn apply(&mut self, op: &serde_json::Value) {
        let d = op["day"].as_i64().unwrap() as i32;
        if op["plan"].is_object() {
            self.plans
                .insert(d, serde_json::from_value(op["plan"].clone()).unwrap());
        } else {
            let key = (d, op["habit"].as_str().unwrap().to_owned());
            if op["done"] == true {
                self.checks.insert(key);
            } else {
                self.checks.remove(&key);
            }
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test]
    fn history() {
        let mut a = Data::default();
        let mut p = Plan::default();
        a.plans.insert(1, p.clone());
        p.habits[0].target = "20".into();
        p.habits.pop();
        a.plans.insert(2, p);
        assert!(a.plan(0).is_none());
        assert_eq!(a.plan(1).unwrap().habits[0].target, "60 minutes");
        assert_eq!(a.stats(0, 2, "").total, 11)
    }
    #[test]
    fn devices() {
        let mut a = Data::default();
        a.plans.insert(1, Plan::default());
        let op = json!({"day":1,"habit":"0","done":true});
        a.apply(&op);
        a.apply(&op);
        let mut b: Data = serde_json::from_str(&serde_json::to_string(&a).unwrap()).unwrap();
        assert_eq!(b.stats(1, 1, "0").current, 1);
        assert_eq!(b.checks.len(), 1);
        b.apply(&json!({"day":1,"habit":"0","done":false}));
        assert!(b.checks.is_empty())
    }
}
