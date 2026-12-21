use crate::ServerError;

pub struct BucketName;

impl BucketName {
    const SHORTEST: usize = 3;
    const LONGEST: usize = 63;

    pub fn check(name: &str) -> Result<(), ServerError> {
        let checks = [
            Self::has_good_length(name),
            Self::has_good_letters(name),
            Self::has_good_ends(name),
        ];
        (!checks.contains(&false))
            .then_some(())
            .ok_or_else(|| ServerError::BucketName(name.to_string()))
    }

    fn has_good_length(name: &str) -> bool {
        (Self::SHORTEST..=Self::LONGEST).contains(&name.len())
    }

    fn has_good_letters(name: &str) -> bool {
        name.chars().all(Self::is_good_letter)
    }

    fn is_good_letter(letter: char) -> bool {
        [
            letter.is_ascii_lowercase(),
            letter.is_ascii_digit(),
            letter == '.',
            letter == '-',
        ]
        .contains(&true)
    }

    fn has_good_ends(name: &str) -> bool {
        [name.chars().next(), name.chars().last()]
            .into_iter()
            .all(|end| end.is_some_and(Self::is_letter_or_digit))
    }

    fn is_letter_or_digit(letter: char) -> bool {
        [letter.is_ascii_lowercase(), letter.is_ascii_digit()].contains(&true)
    }
}
