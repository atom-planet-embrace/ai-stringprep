// Examples from http://josefsson.org/idn.php
extern crate ai_stringprep as stringprep;

use stringprep::nodeprep;

#[test]
fn test_nodeprep() {
    assert_eq!(
        "räksmörgås.josefsson.org",
        nodeprep("räksmörgås.josefßon.org").unwrap()
    );
}
