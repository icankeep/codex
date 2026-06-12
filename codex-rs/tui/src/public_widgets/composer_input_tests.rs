use crossterm::event::KeyCode;
use crossterm::event::KeyEvent;
use crossterm::event::KeyModifiers;
use pretty_assertions::assert_eq;

use super::ComposerAction;
use super::ComposerInput;

#[test]
fn bare_exit_words_submit_as_plain_text() {
    for input in ["exit", "quit"] {
        let mut composer = ComposerInput::new();
        assert!(composer.handle_paste(input.to_string()));

        match composer.input(KeyEvent::new(KeyCode::Enter, KeyModifiers::NONE)) {
            ComposerAction::Submitted(text) => assert_eq!(text, input),
            ComposerAction::None => panic!("expected {input:?} to submit as plain text"),
        }
    }
}
