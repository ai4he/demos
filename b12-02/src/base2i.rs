use num_complex::Complex64;

/// Quater-imaginary (base 2i) number representation
/// Represents complex numbers using powers of 2i where i² = -1
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Base2i {
    pub digits: u64, // Bit pattern representing base-2i digits
}

impl Base2i {
    pub fn new(digits: u64) -> Self {
        Self { digits }
    }

    /// Convert from complex number to base 2i
    pub fn from_complex(c: Complex64) -> Self {
        let mut real = c.re.round() as i64;
        let mut imag = c.im.round() as i64;
        let mut digits = 0u64;
        let mut pos = 0;

        while (real != 0 || imag != 0) && pos < 64 {
            let digit = if pos % 2 == 0 {
                // Even position: contributes to real part
                if real % 2 != 0 {
                    real -= 1;
                    1
                } else {
                    0
                }
            } else {
                // Odd position: contributes to imaginary part
                if imag % 2 != 0 {
                    imag -= 1;
                    1
                } else {
                    0
                }
            };

            if digit == 1 {
                digits |= 1 << pos;
            }

            // Division by 2i: (a+bi)/(2i) = b/2 - ai/2
            let new_real = imag / 2;
            let new_imag = -real / 2;
            real = new_real;
            imag = new_imag;

            pos += 1;
        }

        Self { digits }
    }

    /// Convert to complex number
    pub fn to_complex(&self) -> Complex64 {
        let mut result = Complex64::new(0.0, 0.0);
        let mut power = Complex64::new(1.0, 0.0);
        let base_2i = Complex64::new(0.0, 2.0);

        for pos in 0..64 {
            if (self.digits >> pos) & 1 == 1 {
                result += power;
            }
            power *= base_2i;
        }

        result
    }

    /// Add two base-2i numbers natively
    pub fn add(&self, other: &Self) -> Self {
        let mut result = self.digits ^ other.digits;
        let mut carry = self.digits & other.digits;

        while carry != 0 {
            let shifted_carry = carry << 1;
            let new_carry = result & shifted_carry;
            result ^= shifted_carry;
            carry = new_carry;
        }

        Self { digits: result }
    }

    /// Multiply two base-2i numbers
    pub fn multiply(&self, other: &Self) -> Self {
        let mut result = Base2i::new(0);

        for pos in 0..64 {
            if (other.digits >> pos) & 1 == 1 {
                let mut term = self.digits;
                // Multiply by 2i^pos
                for _ in 0..pos {
                    term = Self::multiply_by_2i(term);
                }
                result = result.add(&Base2i::new(term));
            }
        }

        result
    }

    /// Multiply by 2i (shift operation in base 2i)
    fn multiply_by_2i(digits: u64) -> u64 {
        digits << 1
    }

    /// Rotate by 90 degrees (multiply by i) - VERY efficient in base 2i
    pub fn rotate_90deg(&self) -> Self {
        // Multiply by i in base 2i is a simple pattern shift
        // i = ...0-1 in base 2i (represented as specific bit pattern)
        let i_pattern = 0b10; // i in base 2i
        let mut result = 0u64;

        for pos in 0..63 {
            if (self.digits >> pos) & 1 == 1 {
                result ^= i_pattern << pos;
            }
        }

        Self { digits: result }
    }

    /// Get magnitude squared (for complex operations)
    pub fn magnitude_squared(&self) -> f64 {
        let c = self.to_complex();
        c.norm_sqr()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_conversion() {
        let c = Complex64::new(5.0, 3.0);
        let b2i = Base2i::from_complex(c);
        let c2 = b2i.to_complex();

        assert!((c.re - c2.re).abs() < 0.1);
        assert!((c.im - c2.im).abs() < 0.1);
    }

    #[test]
    fn test_addition() {
        let a = Base2i::from_complex(Complex64::new(3.0, 2.0));
        let b = Base2i::from_complex(Complex64::new(1.0, 4.0));
        let c = a.add(&b);
        let result = c.to_complex();

        assert!((result.re - 4.0).abs() < 0.1);
        assert!((result.im - 6.0).abs() < 0.1);
    }

    #[test]
    fn test_rotation() {
        let a = Base2i::from_complex(Complex64::new(1.0, 0.0));
        let rotated = a.rotate_90deg();
        let result = rotated.to_complex();

        assert!(result.re.abs() < 0.1);
        assert!((result.im - 1.0).abs() < 0.1);
    }
}
