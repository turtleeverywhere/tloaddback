/// The 20 predefined letter series (30 letters each) and their expected 1-back responses.
/// Response: true = current letter matches previous (target), false = no match.

pub struct Series {
    pub letters: [char; 30],
    pub responses: [bool; 30],
}

pub const DIGIT_TRAINING_1: &[char] = &[
    '9', '1', '2', '8', '4', '6', '7', '8', '9', '3', '1', '6', '4',
    '2', '7', '4', '1', '3', '9', '2', '3', '4', '1', '9', '3',
];

pub const DIGIT_TRAINING_2: &[char] = &[
    '3', '2', '9', '3', '2', '6', '8', '7', '1', '2', '3', '4', '6',
    '7', '8', '1', '4', '1', '6', '3', '7', '1', '8', '7', '2',
];

pub const LETTER_TRAINING_1: [char; 20] = [
    'E', 'P', 'P', 'L', 'A', 'P', 'L', 'A', 'A', 'N',
    'T', 'N', 'N', 'N', 'U', 'T', 'T', 'P', 'R', 'R',
];

pub const LETTER_TRAINING_2: [char; 20] = [
    'C', 'T', 'C', 'C', 'A', 'A', 'R', 'N', 'L', 'L',
    'N', 'P', 'P', 'N', 'U', 'R', 'R', 'T', 'R', 'E',
];

/// All valid digits (5 is excluded per the experiment design)
pub const VALID_DIGITS: [char; 8] = ['1', '2', '3', '4', '6', '7', '8', '9'];

pub fn all_series() -> Vec<Series> {
    vec![
        Series {
            letters: ['L','A','A','R','N','N','R','T','E','E','N','U','N','N','N','P','P','R','E','E','T','U','T','R','R','A','L','L','P','P'],
            responses: [false,false,true,false,false,true,false,false,false,true,false,false,false,true,true,false,true,false,false,true,false,false,false,false,true,false,false,true,false,true],
        },
        Series {
            letters: ['A','C','C','L','N','R','R','L','E','E','A','P','P','T','N','T','U','T','C','C','R','R','E','L','L','A','A','A','U','U'],
            responses: [false,false,true,false,false,false,true,false,false,true,false,false,true,false,false,false,false,false,false,true,false,true,false,false,true,false,true,true,false,true],
        },
        Series {
            letters: ['C','R','R','E','E','N','L','L','T','U','R','C','C','E','E','N','U','C','L','L','P','R','R','A','A','T','L','L','P','P'],
            responses: [false,false,true,false,true,false,false,true,false,false,false,false,true,false,true,false,false,false,false,true,false,false,true,false,true,false,false,true,false,true],
        },
        Series {
            letters: ['N','N','E','L','L','C','U','C','C','R','L','P','P','A','A','N','R','R','L','U','U','L','C','E','C','C','P','P','N','N'],
            responses: [false,true,false,false,true,false,false,false,true,false,false,false,true,false,true,false,false,true,false,false,true,false,false,false,false,true,false,true,false,true],
        },
        Series {
            letters: ['A','T','U','U','R','R','R','C','N','N','L','L','R','E','E','A','T','T','C','C','U','L','U','P','T','R','C','C','P','P'],
            responses: [false,false,false,true,false,true,true,false,false,true,false,true,false,false,true,false,false,true,false,true,false,false,false,false,false,false,false,true,false,true],
        },
        Series {
            letters: ['T','T','E','R','R','N','A','C','T','L','L','C','C','E','U','U','L','L','C','R','C','C','T','R','R','A','A','N','A','A'],
            responses: [false,true,false,false,true,false,false,false,false,false,true,false,true,false,false,true,false,true,false,false,false,true,false,false,true,false,true,false,false,true],
        },
        Series {
            letters: ['L','C','C','E','E','A','C','L','L','U','R','N','N','P','A','T','P','P','C','C','U','U','L','E','R','R','T','T','A','A'],
            responses: [false,false,true,false,true,false,false,false,true,false,false,false,true,false,false,false,false,true,false,true,false,true,false,false,false,true,false,true,false,true],
        },
        Series {
            letters: ['R','R','L','P','P','A','C','C','E','E','C','E','N','N','P','T','T','A','C','U','L','L','U','U','R','T','T','P','R','R'],
            responses: [false,true,false,false,true,false,false,true,false,true,false,false,false,true,false,false,true,false,false,false,false,true,false,true,false,false,true,false,false,true],
        },
        Series {
            letters: ['U','L','L','A','T','T','E','E','R','R','R','C','C','R','A','U','U','A','A','L','P','P','C','U','R','R','T','E','U','N'],
            responses: [false,false,true,false,false,true,false,true,false,true,true,false,true,false,false,false,true,false,true,false,false,true,false,false,false,true,false,false,false,false],
        },
        Series {
            letters: ['C','E','C','C','R','T','A','U','N','N','P','P','A','P','P','U','T','T','R','R','U','U','C','E','E','L','A','A','L','L'],
            responses: [false,false,false,true,false,false,false,false,false,true,false,true,false,false,true,false,false,true,false,true,false,true,false,false,true,false,false,true,false,true],
        },
        Series {
            letters: ['A','L','R','R','T','U','C','U','U','U','U','A','E','A','P','P','R','N','N','L','C','E','E','R','R','L','U','U','E','E'],
            responses: [false,false,false,true,false,false,false,false,true,true,true,false,false,false,false,true,false,false,true,false,false,false,true,false,true,false,false,true,false,true],
        },
        Series {
            letters: ['T','C','C','A','A','T','L','L','E','U','P','P','A','A','T','T','N','E','U','U','R','A','C','T','L','L','L','U','P','P'],
            responses: [false,false,true,false,true,false,false,true,false,false,false,true,false,true,false,true,false,false,false,true,false,false,false,false,false,true,true,false,false,true],
        },
        Series {
            letters: ['A','A','R','R','T','U','U','E','E','N','P','A','A','A','P','T','T','T','N','N','C','E','N','N','P','L','U','C','C','C'],
            responses: [false,true,false,true,false,false,true,false,true,false,false,false,true,false,false,false,true,true,false,true,false,false,false,true,false,false,false,false,true,false],
        },
        Series {
            letters: ['E','E','T','A','U','U','T','R','R','R','L','L','U','E','T','P','P','A','L','P','A','A','C','A','A','C','C','N','R','R'],
            responses: [false,true,false,false,false,true,false,false,true,true,false,true,false,false,false,false,true,false,false,false,false,true,false,false,true,false,true,false,false,true],
        },
        Series {
            letters: ['U','C','R','R','C','C','L','N','N','U','U','R','A','A','T','L','L','E','U','U','R','A','C','T','T','N','N','U','U','E'],
            responses: [false,false,false,true,false,true,false,false,true,false,true,false,false,true,false,false,true,false,false,true,false,false,false,false,true,false,true,false,true,false],
        },
        Series {
            letters: ['U','T','L','L','A','C','C','A','E','E','R','C','R','R','P','P','N','A','T','T','N','U','U','E','N','N','N','A','C','C'],
            responses: [false,false,false,true,false,false,true,false,false,true,false,false,false,true,false,true,false,false,false,true,false,false,true,false,false,true,true,false,false,true],
        },
        Series {
            letters: ['E','E','U','A','A','R','R','N','P','N','E','E','T','E','T','T','C','A','A','T','C','C','T','R','R','L','E','N','N','L'],
            responses: [false,true,false,false,true,false,true,false,false,false,false,true,false,false,false,true,false,false,true,false,false,true,false,false,true,false,false,false,true,true],
        },
        Series {
            letters: ['T','C','C','T','C','A','E','E','N','N','R','P','P','A','A','U','A','A','C','T','T','L','C','C','E','E','T','C','C','R'],
            responses: [false,false,true,false,false,false,false,true,false,true,false,false,true,false,true,false,false,true,false,false,true,false,false,true,false,true,false,false,true,false],
        },
        Series {
            letters: ['N','N','L','A','N','U','U','T','R','R','A','A','R','P','L','T','T','E','A','U','U','N','A','T','T','N','C','C','C','C'],
            responses: [false,true,false,false,false,false,true,false,false,true,false,true,false,false,false,false,true,false,false,false,true,false,false,false,true,false,false,true,true,true],
        },
        Series {
            letters: ['C','T','T','E','R','E','E','U','U','N','P','P','A','C','C','A','T','R','R','N','N','P','U','U','L','L','P','L','L','E'],
            responses: [false,false,true,false,false,false,true,false,true,false,false,true,false,false,true,false,false,false,true,false,true,false,false,true,false,true,false,false,true,false],
        },
    ]
}
