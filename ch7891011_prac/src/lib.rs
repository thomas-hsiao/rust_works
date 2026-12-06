
use std::fmt;

#[derive(Debug, PartialEq, Eq)]
pub enum NextError {
    EmptyInput,
    NoLargerExists,
    InvalidInput(String),
}

impl fmt::Display for NextError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            NextError::EmptyInput => write!(f, "no empty input"),
            NextError::NoLargerExists => write!(f, "no larger one"),
            NextError::InvalidInput(msg) => write!(f, "invalid input: {msg}"),
        }
    }
}

pub mod permutation {
    use super::NextError;

    pub fn next_larger_permutation<T: Ord + Clone>(slice: &[T]) -> Result<Vec<T>, NextError> {
        if slice.is_empty() {
            return Err(NextError::EmptyInput);
        }

        let mut copy = slice.to_vec();
        let n = copy.len();
        if n < 2 {
            return Err(NextError::NoLargerExists);
        }
        
        let mut pivot: Option<usize> = None;
        for i in (0..n - 1).rev() {
            if copy[i] < copy[i + 1] {
                pivot = Some(i);
                break;
            }
        }

        let j = match pivot {
            Some(idx) => idx,
            None => return Err(NextError::NoLargerExists), // all descending
        };
        
        let mut k = n - 1;
        while copy[j] > copy[k] {
            k -= 1;
        }

        copy.swap(j, k);

        copy[j + 1..].reverse();

        Ok(copy)
    }
}

pub mod bit_string {
    use super::NextError;

    pub fn next_larger_bit_string(bits: &str) -> Result<String, NextError> {
        if bits.is_empty() {
            return Err(NextError::EmptyInput);
        }

        if !bits.chars().all(|c| c == '0' || c == '1') {
            return Err(NextError::InvalidInput("need only 0 and 1".into()));
        }

        // TODO:
        Err(NextError::NoLargerExists)
    }
}

pub mod combination {
    use super::NextError;

    pub fn next_larger_combination<T: Ord + Clone>(curr: &[T], pool: &[T]) -> Result<Vec<T>, NextError> {
        if curr.is_empty() || pool.is_empty() {
            return Err(NextError::EmptyInput);
        }

        // TODO:
        Err(NextError::NoLargerExists)
    }
}

#[cfg(test)]
mod tests {
    use super::permutation::next_larger_permutation;
    use super::NextError;


    #[test]
    fn happy_i32() {
        let input = vec![1, 2, 3];
        let res = next_larger_permutation(&input).unwrap();
        assert_eq!(res, vec![1, 3, 2]);
    }

    #[test]
    fn dup_elements() {
        let input = vec![1, 1, 5];
        let res = next_larger_permutation(&input).unwrap();
        assert_eq!(res, vec![1, 5, 1]);
    }

    #[test]
    fn test_with_str() {
        let input = ["a", "c", "b"];
        let res = next_larger_permutation(&input).unwrap();
        assert_eq!(res, vec!["b", "a", "c"]);
    }

    #[test]
    fn no_larger_err() {
        let input = [3, 2, 1];
        assert_eq!(next_larger_permutation(&input), Err(NextError::NoLargerExists));
    }

    #[test]
    fn empty_input_err() {
        let input: [i32; 0] = [];
        assert_eq!(next_larger_permutation(&input), Err(NextError::EmptyInput));
    }
}


