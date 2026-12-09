use crate::barcodes::fewest_instructions;

/// The fewest instructions needed to reprint every barcode, added up.
/// `barcodes` must come from `barcodes::read_barcodes`.
pub fn solve(barcodes: &[&[u8]]) -> usize {
    barcodes
        .iter()
        .map(|&barcode| fewest_instructions(barcode))
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::barcodes::read_barcodes;

    #[test]
    fn example_total() {
        let input = "rgbrgbrgbr\n?rv\no??v???y\n??bg?v??\n??b?????\n???";
        assert_eq!(solve(&read_barcodes(input)), 16);
    }
}
