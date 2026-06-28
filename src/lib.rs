#![cfg_attr(not(test), no_std)]
#![cfg_attr(not(test), no_main)]
extern crate alloc;

use odra::prelude::*;
use odra::prelude::Var;
use odra::prelude::Mapping;

#[odra::module]
pub struct FanOracleComic {
    comic_count: Var<u64>,
    owner: Var<String>,
    // comic_id -> title
    comic_titles: Mapping<u64, String>,
    // comic_id -> issue number
    comic_issues: Mapping<u64, String>,
    // comic_id -> grade (x10, so 9.8 = 98)
    comic_grades: Mapping<u64, u32>,
    // comic_id -> is_key_issue
    comic_key_issues: Mapping<u64, bool>,
    // comic_id -> estimated value in cents
    comic_values: Mapping<u64, u64>,
}

#[odra::module]
impl FanOracleComic {
    pub fn init(&mut self) {
        self.comic_count.set(0u64);
        self.owner.set(String::from("FanOracle"));
    }

    pub fn get_count(&self) -> u64 {
        self.comic_count.get_or_default()
    }

    pub fn add_comic(
        &mut self,
        title: String,
        issue: String,
        grade_x10: u32,
        is_key: bool,
        value_cents: u64,
    ) {
        let id = self.comic_count.get_or_default();
        self.comic_titles.set(&id, title);
        self.comic_issues.set(&id, issue);
        self.comic_grades.set(&id, grade_x10);
        self.comic_key_issues.set(&id, is_key);
        self.comic_values.set(&id, value_cents);
        self.comic_count.set(id + 1);
    }

    pub fn get_comic_title(&self, id: u64) -> String {
        self.comic_titles.get(&id).unwrap_or_default()
    }

    pub fn get_comic_issue(&self, id: u64) -> String {
        self.comic_issues.get(&id).unwrap_or_default()
    }

    pub fn get_comic_grade(&self, id: u64) -> u32 {
        self.comic_grades.get(&id).unwrap_or_default()
    }

    pub fn get_comic_is_key(&self, id: u64) -> bool {
        self.comic_key_issues.get(&id).unwrap_or_default()
    }

    pub fn get_comic_value(&self, id: u64) -> u64 {
        self.comic_values.get(&id).unwrap_or_default()
    }

    pub fn increment(&mut self) {
        let count = self.comic_count.get_or_default();
        self.comic_count.set(count + 1);
    }
}
