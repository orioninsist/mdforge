use indicatif::{ProgressBar, ProgressStyle};

const TEMPLATE: &str = "{spinner:.green} {msg:<14} [{bar:32.cyan/blue}] {pos:>4}/{len:<4} {percent:>3}% {elapsed_precise} ETA {eta_precise}";

pub fn progress_bar(length: u64, message: impl Into<String>) -> ProgressBar {
    let bar = ProgressBar::new(length);

    let style = ProgressStyle::with_template(TEMPLATE)
        .expect("progress template must be valid")
        .progress_chars("=> ");

    bar.set_style(style);
    bar.set_message(message.into());

    bar
}

pub fn processing_progress(length: u64) -> ProgressBar {
    progress_bar(length, "Reading sources")
}

pub fn packing_progress(length: u64) -> ProgressBar {
    progress_bar(length, "Packing segments")
}

pub fn writing_progress(length: u64) -> ProgressBar {
    progress_bar(length, "Writing outputs")
}

pub fn rendering_progress(length: u64) -> ProgressBar {
    progress_bar(length, "Rendering parts")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_processing_progress() {
        let bar = processing_progress(10);

        assert_eq!(bar.length(), Some(10));
        assert_eq!(bar.message(), "Reading sources");
    }

    #[test]
    fn creates_packing_progress() {
        let bar = packing_progress(5);

        assert_eq!(bar.length(), Some(5));
        assert_eq!(bar.message(), "Packing segments");
    }

    #[test]
    fn creates_writing_progress() {
        let bar = writing_progress(3);

        assert_eq!(bar.length(), Some(3));
        assert_eq!(bar.message(), "Writing outputs");
    }
}
