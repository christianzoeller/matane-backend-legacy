use crate::jmdict;

use super::vocabulary::VocabularyOverview;

pub fn entries_to_overviews(entries: &Option<Vec<&jmdict::Entry>>) -> Vec<VocabularyOverview> {
    return match entries.as_ref() {
        Some(_) => entries
            .as_ref()
            .unwrap()
            .iter()
            .filter_map(|e| match VocabularyOverview::new(e) {
                Ok(e) => Some(e),
                Err(e) => {
                    println!("Failed to create vocabulary overview: {:?}", e);
                    None
                }
            })
            .collect::<Vec<VocabularyOverview>>(),
        None => Vec::new(),
    };
}
