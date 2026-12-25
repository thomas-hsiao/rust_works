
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
            return Err(NextError::InvalidInput("only 0 and 1".into()));
        }

        let mut chars: Vec<char> = bits.chars().collect();
        let mut found_one = false;
        
        for i in (0..chars.len()).rev() {
            match chars[i] {
                '1' => {
                    chars[i] = '0';
                }
                '0' => {
                    chars[i] = '1';
                    found_one = true;
                    break;
                }
                _ => return Err(NextError::InvalidInput("only 0 and 1".into())),
            }
        }

        if !found_one {
            return Err(NextError::NoLargerExists);
        }

        let result: String = chars.into_iter().collect();
        Ok(result)
    }
}

pub mod combination {
    use super::NextError;

    pub fn next_larger_combination<T: Ord + Clone>(curr: &[T], pool: &[T]) -> Result<Vec<T>, NextError> {
        if curr.is_empty() || pool.is_empty() {
            return Err(NextError::EmptyInput);
        }
        if curr.windows(2).any(|w| w[0] >= w[1]) || pool.windows(2).any(|w| w[0] >= w[1]) {
            return Err(NextError::InvalidInput("not strictly increasing sorted".into()));
        }
        
        let n = pool.len();
        let r = curr.len();
        
        if r > n {
            return Err(NextError::InvalidInput("curr size is bigger than pool".into()));
        }
        
        let mut indices = Vec::with_capacity(r);
        let mut search_start = 0;
        for item in curr {
            match pool[search_start..].binary_search(item) {
                Ok(rel_pos) => {
                    let abs_pos = search_start + rel_pos;
                    indices.push(abs_pos);
                    search_start = abs_pos + 1;
                }
                Err(_) => return Err(NextError::InvalidInput("Not Existed value in pool".into())),
            }
        }
        
        let mut idx: Option<usize> = None;
        
        for i in (0..r).rev() {
            
            let max_pos = n - r + i;
            if indices[i] < max_pos {
                idx = Some(i);
                break;
            }
        }

        let pos = match idx {
            Some(i) => i,
            None => return Err(NextError::NoLargerExists),
        };

        let mut ans = curr.to_vec();
        ans[pos] = pool[indices[pos] + 1].clone();
        
        let mut k = indices[pos] + 2;
        for j in (pos + 1)..r {
            ans[j] = pool[k].clone();
            k += 1;
        }

        Ok(ans)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    mod permutation_tests {
        
        use super::permutation::next_larger_permutation;
        use super::NextError;
        
        #[test]
        fn happy_i32_2() {
            let input = vec![1, 3, 19, 4, 8, 17, 18, 16];
            let res = next_larger_permutation(&input).unwrap();
            assert_eq!(res, vec![1, 3, 19, 4, 8, 18, 16, 17]);
        }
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

    mod bit_string_tests {
        use super::bit_string::next_larger_bit_string;
        use super::NextError;
        
        #[test]
        fn empty_string_error() {
            assert_eq!(next_larger_bit_string(""), Err(NextError::EmptyInput));
        }

        #[test]
        fn non_binary_chars() {
            assert_eq!(next_larger_bit_string("0102"), Err(NextError::InvalidInput("only 0 and 1".into())));
            assert_eq!(next_larger_bit_string("a101"), Err(NextError::InvalidInput("only 0 and 1".into())));
        }

        #[test]
        fn all_ones() {
            assert_eq!(next_larger_bit_string("1"), Err(NextError::NoLargerExists));
            assert_eq!(next_larger_bit_string("1111"), Err(NextError::NoLargerExists));
        }

        #[test]
        fn flips_larger() {
            assert_eq!(next_larger_bit_string("0"), Ok("1".to_string()));
            assert_eq!(next_larger_bit_string("000"), Ok("001".to_string()));
            assert_eq!(next_larger_bit_string("0101"), Ok("0110".to_string()));
            assert_eq!(next_larger_bit_string("0111"), Ok("1000".to_string()));
        }
    }

    mod combination_tests {
        use super::combination::next_larger_combination;
        use super::NextError;

        #[test]
        fn happy_i32_array() {
            let pool = vec![1, 3, 6, 12, 23, 34, 50];
            let curr = vec![1, 6, 12, 50];

            let ans = next_larger_combination(&curr, &pool).unwrap();
            assert_eq!(ans, vec![1, 6, 23, 34]);
        }
    }
}


