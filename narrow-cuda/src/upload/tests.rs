use super::*;

#[test]
fn upload_uses_the_logical_prefix() {
    let values = [10, 20, 30];
    assert_eq!(prefix(&values, 2).unwrap(), [10, 20]);
    assert!(prefix(&values, 0).unwrap().is_empty());
    assert!(matches!(
        prefix(&values, 4),
        Err(UploadError::TooShort {
            required: 4,
            actual: 3
        })
    ));
}
