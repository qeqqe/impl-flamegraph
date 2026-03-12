pub mod reader;

#[cfg(test)]
mod test {
    use crate::reader::Reader;

    use super::*;
    #[test]
    fn test() {
        let s = Reader::new(None);
        println!("{}", s.parsed);
    }
}
