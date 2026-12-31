extern crate freetype;
extern crate gfx_text;

use gfx_text::{Error, FontError};
use std::error::Error as StdError;

#[test]
fn font_errors_have_messages_and_no_spurious_source() {
    let errors: &[&dyn StdError] = &[&FontError::NoFont, &FontError::EmptyFont];
    for error in errors {
        assert!(!error.to_string().is_empty());
        assert!(error.source().is_none());
    }
}

#[test]
fn general_error_preserves_the_font_error_chain() {
    let err = Error::from(FontError::from(freetype::Error::InvalidArgument));
    let boxed: Box<dyn StdError> = Box::new(err);
    let source = boxed.source().unwrap();
    assert!(source.is::<FontError>());
    assert_eq!(
        source.source().unwrap().downcast_ref::<freetype::Error>(),
        Some(&freetype::Error::InvalidArgument)
    );
}
