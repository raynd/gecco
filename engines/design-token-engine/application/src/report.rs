//! Build events. Drivers decide how to present or suppress them.

use std::path::Path;

pub enum BuildEvent<'a> {
    Started(usize),
    DomainStarted(&'a str),
    SourceLoaded {
        description: &'a str,
        contract: bool,
    },
    /// Contract/axis diagnostics remain visible even in quiet CLI builds.
    ProjectWarning(String),
    DomainWarning(String),
    Preview {
        format: &'a str,
        content: &'a str,
        multiple_formats: bool,
    },
    Written(&'a Path),
}

pub trait BuildReporter {
    fn report(&mut self, event: BuildEvent<'_>);
}

impl<F> BuildReporter for F
where
    F: FnMut(BuildEvent<'_>),
{
    fn report(&mut self, event: BuildEvent<'_>) {
        self(event);
    }
}
