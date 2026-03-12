use std::{
    fs::File,
    io::{BufRead, BufReader},
    path::PathBuf,
};

pub struct Reader {
    pub parsed: String,
}

impl Reader {
    pub fn new(path: Option<PathBuf>) -> Self {
        if let Some(p) = path {
            let f = File::open(p).unwrap();
            let reader = BufReader::new(f);
            let mut parsed = String::new();
            for l in reader.lines() {
                let line = l.unwrap();
                parsed.push_str(&line);
            }

            Self { parsed }
        } else {
            let f = File::open("./perf.data.txt").unwrap();
            let reader = BufReader::new(f);
            let mut parsed = String::new();
            for l in reader.lines() {
                let line = l.unwrap();
                parsed.push_str(&line);
            }

            Self { parsed }
        }
    }
}
