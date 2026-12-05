use super::*;

#[test]
fn every_error_identity_spells_its_own_words() {
    // The compiler already rejects a duplicate discriminant (E0081), so this
    // checks the other half: that the number reported in a trace is the compound
    // `name()` prints, and that both halves are real Pyac words.
    let identities = [
        ErrorIdentity::Unsupported,
        ErrorIdentity::UnsupportedUnavailable,
        ErrorIdentity::UnsupportedVector,
        ErrorIdentity::UnsupportedProgram,
        ErrorIdentity::UnsupportedResult,
        ErrorIdentity::UnsupportedCase,
        ErrorIdentity::UnsupportedAddress,
        ErrorIdentity::UnsupportedNumber,
        ErrorIdentity::UnsupportedText,
        ErrorIdentity::UnsupportedCodelet,
        ErrorIdentity::UnsupportedSection,
        ErrorIdentity::DivisionByZero,
        ErrorIdentity::Malformed,
        ErrorIdentity::Mismatch,
        ErrorIdentity::MalformedUnavailable,
        ErrorIdentity::MalformedVector,
        ErrorIdentity::MalformedProgram,
        ErrorIdentity::MalformedResult,
        ErrorIdentity::MalformedCase,
        ErrorIdentity::MalformedAddress,
        ErrorIdentity::MalformedNumber,
        ErrorIdentity::MalformedText,
        ErrorIdentity::MalformedCodelet,
        ErrorIdentity::MalformedSection,
        ErrorIdentity::VectorWidth,
        ErrorIdentity::Branch,
        ErrorIdentity::FrameCapacity,
        ErrorIdentity::ConstantWrite,
        ErrorIdentity::StepBudget,
        ErrorIdentity::ProgramCapacity,
        ErrorIdentity::CallDepth,
        ErrorIdentity::FloatDomain,
        ErrorIdentity::Fixed16Domain,
        ErrorIdentity::DuplicateSignature,
        ErrorIdentity::ExcessReturn,
        ErrorIdentity::InadequateReturn,
    ];
    let mut seen = std::vec::Vec::new();
    for identity in identities {
        assert!(!seen.contains(&(identity as u32)), "{}", identity.name());
        seen.push(identity as u32);
        let spelling = identity.name();
        let (first, second) = spelling
            .split_once(' ')
            .unwrap_or_else(|| panic!("{spelling} is not two words"));
        assert_eq!(
            identity as u32,
            pack_error_word_pair(
                crate::word_code::encode(first).unwrap(),
                crate::word_code::encode(second).unwrap(),
            ),
            "{spelling}"
        );
    }
}

#[test]
fn an_unknown_identity_is_not_given_a_name() {
    // A value the build does not know must not be reported as a known cause.
    assert_eq!(ErrorIdentity::from_identity(0x1111_2222), None);
    assert_eq!(
        ErrorIdentity::from_identity(ERROR_MALFORMED_VECTOR),
        Some(ErrorIdentity::MalformedVector)
    );
}
