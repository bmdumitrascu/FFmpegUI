//! Applies a filter to the listed files in the background, since files may need reading.

use std::path::PathBuf;

use crate::events::{Event, Reporter};
use crate::media::reader;
use crate::model::filter::{Filter, Traits};
use crate::model::item::{ItemId, Status};
use crate::model::queue::Queue;

/// What is known of a file before the filter runs.
struct Candidate {
    id: ItemId,
    file_size_mb: f64,
    /// Nothing while the file has not been read.
    traits: Option<Traits>,
    input: PathBuf,
}

pub fn start(queue: &Queue, filter: Filter, reporter: Reporter) {
    let candidates: Vec<Candidate> = queue
        .items()
        .iter()
        .map(|item| Candidate {
            id: item.id(),
            file_size_mb: item.file_size_mb(),
            traits: (item.status != Status::Initializing).then(|| reader::traits_of_item(item)),
            input: item.input().to_path_buf(),
        })
        .collect();
    std::thread::spawn(move || {
        let examined = candidates.iter().map(|candidate| candidate.id).collect();
        let matching = candidates
            .into_iter()
            .filter(|candidate| {
                let traits = candidate.traits;
                let traits = traits.unwrap_or_else(|| reader::traits_of_file(&candidate.input));
                filter.matches(candidate.file_size_mb, traits)
            })
            .map(|candidate| candidate.id)
            .collect();
        reporter.send(Event::Filtered { examined, matching });
    });
}
