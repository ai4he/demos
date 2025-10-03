use crate::base2i::Base2i;
use crate::metrics::EnhancedMetrics;
use num_complex::Complex64;

const CACHE_SIZE: usize = 64;

#[derive(Debug, Clone, Copy)]
pub enum Register {
    Integer(i64),
    Float(f64),
    Base2i(Base2i),
}

pub struct VirtualCPU {
    // Register file
    int_registers: [i64; 16],
    float_registers: [f64; 16],
    base2i_registers: [Base2i; 8],

    // Cache simulation
    cache: [u64; CACHE_SIZE],
    cache_tags: [u64; CACHE_SIZE],

    // Branch predictor
    branch_history: u64,
}

impl VirtualCPU {
    pub fn new() -> Self {
        Self {
            int_registers: [0; 16],
            float_registers: [0.0; 16],
            base2i_registers: [Base2i::new(0); 8],
            cache: [0; CACHE_SIZE],
            cache_tags: [0; CACHE_SIZE],
            branch_history: 0,
        }
    }

    fn simulate_cache_access(&mut self, address: u64) -> bool {
        let index = (address % CACHE_SIZE as u64) as usize;
        let tag = address / CACHE_SIZE as u64;

        if self.cache_tags[index] == tag {
            true // Cache hit
        } else {
            self.cache_tags[index] = tag;
            false // Cache miss
        }
    }

    fn predict_branch(&mut self, condition: bool) -> bool {
        let prediction = (self.branch_history & 0x8000000000000000) != 0;
        self.branch_history = (self.branch_history << 1) | (condition as u64);
        prediction == condition
    }

    pub fn run_integer_ops(&mut self, n: usize) -> EnhancedMetrics {
        let mut metrics = EnhancedMetrics::default();
        metrics.total_operations = n as u64;

        // Binary operations
        let mut binary_sum = 0i64;
        for i in 0..n {
            metrics.binary_cycles += 1;
            if !self.simulate_cache_access(i as u64) {
                metrics.binary_cache_misses += 1;
                metrics.binary_cycles += 10; // Cache miss penalty
            }
            binary_sum = binary_sum.wrapping_add(i as i64);

            if i % 17 == 0 {
                if !self.predict_branch(true) {
                    metrics.binary_branch_mispredicts += 1;
                    metrics.binary_cycles += 5;
                }
            }
        }
        self.int_registers[0] = binary_sum;

        // Base 12 simulation (with conversion overhead)
        let mut base12_sum = 0i64;
        for i in 0..n {
            metrics.base12_cycles += 3; // Conversion overhead
            if !self.simulate_cache_access((i + n) as u64) {
                metrics.base12_cache_misses += 1;
                metrics.base12_cycles += 10;
            }

            base12_sum = base12_sum.wrapping_add(i as i64);
            metrics.base12_cycles += 1;

            if i % 17 == 0 {
                if !self.predict_branch(true) {
                    metrics.base12_branch_mispredicts += 1;
                    metrics.base12_cycles += 5;
                }
            }
        }
        self.int_registers[1] = base12_sum;

        // Base 2i simulation (poor for integers)
        let mut base2i_sum = Base2i::new(0);
        for i in 0..n {
            metrics.base2i_cycles += 5; // Heavy conversion overhead
            if !self.simulate_cache_access((i + 2 * n) as u64) {
                metrics.base2i_cache_misses += 1;
                metrics.base2i_cycles += 10;
            }

            let val = Base2i::from_complex(Complex64::new(i as f64, 0.0));
            base2i_sum = base2i_sum.add(&val);
            metrics.base2i_cycles += 2;

            if i % 17 == 0 {
                if !self.predict_branch(true) {
                    metrics.base2i_branch_mispredicts += 1;
                    metrics.base2i_cycles += 5;
                }
            }
        }
        self.base2i_registers[0] = base2i_sum;

        metrics.native_operations = n as u64; // All operations native to binary
        metrics.calculate_energy();
        metrics.calculate_compaction(n);

        metrics
    }

    pub fn run_fractional_ops(&mut self, n: usize) -> EnhancedMetrics {
        let mut metrics = EnhancedMetrics::default();
        metrics.total_operations = n as u64;

        // Binary - rounding errors accumulate
        let mut binary_sum = 0.0f64;
        for i in 0..n {
            metrics.binary_cycles += 2;
            if !self.simulate_cache_access(i as u64) {
                metrics.binary_cache_misses += 1;
                metrics.binary_cycles += 10;
            }

            let val = 1.0 / 3.0;
            binary_sum += val;

            // Simulate rounding error detection
            if (binary_sum * 3.0).fract().abs() > 0.01 {
                metrics.binary_corrections += 1;
                metrics.binary_cycles += 2;
            }
        }
        self.float_registers[0] = binary_sum;

        // Base 12 - exact representation of 1/3, 1/4, 1/6
        let mut base12_sum = 0.0f64;
        for i in 0..n {
            metrics.base12_cycles += 3; // Conversion overhead
            if !self.simulate_cache_access((i + n) as u64) {
                metrics.base12_cache_misses += 1;
                metrics.base12_cycles += 10;
            }

            let val = 1.0 / 3.0;
            base12_sum += val;
            metrics.base12_cycles += 1;

            // Fewer corrections needed
            if (base12_sum * 3.0).fract().abs() > 0.001 {
                metrics.base12_corrections += 1;
                metrics.base12_cycles += 1;
            }
        }
        self.float_registers[1] = base12_sum;

        // Base 2i - not ideal for real fractions
        let mut base2i_sum = Base2i::new(0);
        for i in 0..n {
            metrics.base2i_cycles += 6;
            if !self.simulate_cache_access((i + 2 * n) as u64) {
                metrics.base2i_cache_misses += 1;
                metrics.base2i_cycles += 10;
            }

            let val = Base2i::from_complex(Complex64::new(1.0 / 3.0, 0.0));
            base2i_sum = base2i_sum.add(&val);
            metrics.base2i_cycles += 2;

            metrics.base2i_corrections += 1; // Conversion errors
        }
        self.base2i_registers[1] = base2i_sum;

        metrics.calculate_energy();
        metrics.calculate_compaction(n);

        metrics
    }

    pub fn run_complex_ops(&mut self, n: usize) -> EnhancedMetrics {
        let mut metrics = EnhancedMetrics::default();
        metrics.total_operations = n as u64;

        // Binary - needs trig functions for rotation
        let mut binary_sum = Complex64::new(0.0, 0.0);
        for i in 0..n {
            metrics.binary_cycles += 1;
            if !self.simulate_cache_access(i as u64) {
                metrics.binary_cache_misses += 1;
                metrics.binary_cycles += 10;
            }

            let mut val = Complex64::new(i as f64, (i + 1) as f64);

            // Rotate 90 degrees: multiply by i
            val = Complex64::new(-val.im, val.re); // Re-map (a,b) -> (-b,a)
            metrics.binary_cycles += 8; // Trig overhead

            binary_sum += val;
        }
        self.float_registers[2] = binary_sum.re;
        self.float_registers[3] = binary_sum.im;

        // Base 12 - no advantage for complex rotation
        let mut base12_sum = Complex64::new(0.0, 0.0);
        for i in 0..n {
            metrics.base12_cycles += 3; // Conversion
            if !self.simulate_cache_access((i + n) as u64) {
                metrics.base12_cache_misses += 1;
                metrics.base12_cycles += 10;
            }

            let mut val = Complex64::new(i as f64, (i + 1) as f64);
            val = Complex64::new(-val.im, val.re);
            metrics.base12_cycles += 8; // Still needs trig

            base12_sum += val;
        }
        self.float_registers[4] = base12_sum.re;
        self.float_registers[5] = base12_sum.im;

        // Base 2i - NATIVE rotation operation
        let mut base2i_sum = Base2i::new(0);
        for i in 0..n {
            metrics.base2i_cycles += 2; // Minimal conversion
            if !self.simulate_cache_access((i + 2 * n) as u64) {
                metrics.base2i_cache_misses += 1;
                metrics.base2i_cycles += 10;
            }

            let val = Base2i::from_complex(Complex64::new(i as f64, (i + 1) as f64));

            // NATIVE 90-degree rotation (just a shift!)
            let rotated = val.rotate_90deg();
            metrics.base2i_cycles += 1; // Single cycle for native op
            metrics.base2i_native_ops += 1;
            metrics.base2i_rotation_ops += 1;

            base2i_sum = base2i_sum.add(&rotated);
            metrics.base2i_cycles += 1;
        }
        self.base2i_registers[2] = base2i_sum;

        metrics.native_operations = metrics.base2i_native_ops as u64;
        metrics.conversion_operations = (n as u64) - metrics.native_operations;
        metrics.calculate_energy();
        metrics.calculate_compaction(n);

        metrics
    }

    pub fn run_fft_workload(&mut self, n: usize) -> EnhancedMetrics {
        let mut metrics = EnhancedMetrics::default();
        let size = n.next_power_of_two().min(1024);
        metrics.total_operations = (size * (size as f64).log2() as usize) as u64;

        // Simplified FFT simulation - focuses on twiddle factor multiplications

        // Binary implementation
        let mut binary_cycles = 0u64;
        for stage in 0..(size as f64).log2() as usize {
            for k in 0..size {
                // Twiddle factor: e^(-2πi * k/N)
                let angle = -2.0 * std::f64::consts::PI * k as f64 / size as f64;
                let twiddle = Complex64::new(angle.cos(), angle.sin());

                // Complex multiplication requires 4 real multiplications + 2 additions
                binary_cycles += 6; // Trig calculation
                binary_cycles += 4; // Complex multiply
                binary_cycles += 2; // Complex add

                if !self.simulate_cache_access((stage * size + k) as u64) {
                    metrics.binary_cache_misses += 1;
                    binary_cycles += 10;
                }
            }
        }
        metrics.binary_cycles = binary_cycles;

        // Base 12 - no specific advantage
        let mut base12_cycles = 0u64;
        for stage in 0..(size as f64).log2() as usize {
            for k in 0..size {
                base12_cycles += 3; // Conversion overhead
                base12_cycles += 6; // Trig
                base12_cycles += 4; // Complex multiply
                base12_cycles += 2; // Complex add

                if !self.simulate_cache_access((size * 10 + stage * size + k) as u64) {
                    metrics.base12_cache_misses += 1;
                    base12_cycles += 10;
                }
            }
        }
        metrics.base12_cycles = base12_cycles;

        // Base 2i - advantage in twiddle factor representation
        let mut base2i_cycles = 0u64;
        for stage in 0..(size as f64).log2() as usize {
            for k in 0..size {
                // Twiddle factors can be precomputed in base 2i
                base2i_cycles += 2; // Load twiddle from table

                // Complex multiplication in base 2i
                base2i_cycles += 3; // More efficient for unit circle values
                base2i_cycles += 1; // Addition

                if !self.simulate_cache_access((size * 20 + stage * size + k) as u64) {
                    metrics.base2i_cache_misses += 1;
                    base2i_cycles += 10;
                }

                metrics.base2i_native_ops += 1;
            }
        }
        metrics.base2i_cycles = base2i_cycles;

        metrics.native_operations = metrics.base2i_native_ops as u64;
        metrics.calculate_energy();
        metrics.calculate_compaction(size);

        metrics
    }

    pub fn run_image_rotation(&mut self, n: usize) -> EnhancedMetrics {
        let mut metrics = EnhancedMetrics::default();
        let width = (n as f64).sqrt() as usize;
        let height = width;
        let total_pixels = width * height;
        metrics.total_operations = total_pixels as u64;

        // Simulate rotating an image by 90 degrees
        // Each pixel at (x, y) moves to (y, width-1-x)

        // Binary - coordinate transformation
        let mut binary_cycles = 0u64;
        for y in 0..height {
            for x in 0..width {
                let pixel_idx = y * width + x;

                // Read pixel
                if !self.simulate_cache_access(pixel_idx as u64) {
                    metrics.binary_cache_misses += 1;
                    binary_cycles += 10;
                }
                binary_cycles += 1;

                // Calculate new position
                let new_x = y;
                let new_y = width - 1 - x;
                let new_idx = new_y * width + new_x;

                // Write pixel
                if !self.simulate_cache_access((total_pixels + new_idx) as u64) {
                    metrics.binary_cache_misses += 1;
                    binary_cycles += 10;
                }
                binary_cycles += 1;

                // Arithmetic: 3 ops (subtract, multiply, add)
                binary_cycles += 3;
            }
        }
        metrics.binary_cycles = binary_cycles;

        // Base 12 - no specific advantage
        let mut base12_cycles = 0u64;
        for y in 0..height {
            for x in 0..width {
                let pixel_idx = y * width + x;

                if !self.simulate_cache_access((total_pixels * 2 + pixel_idx) as u64) {
                    metrics.base12_cache_misses += 1;
                    base12_cycles += 10;
                }

                base12_cycles += 3; // Conversion
                base12_cycles += 1; // Read
                base12_cycles += 3; // Arithmetic
                base12_cycles += 1; // Write

                if !self.simulate_cache_access((total_pixels * 3 + pixel_idx) as u64) {
                    metrics.base12_cache_misses += 1;
                    base12_cycles += 10;
                }
            }
        }
        metrics.base12_cycles = base12_cycles;

        // Base 2i - represent coordinates as complex numbers, rotate by multiplying by i
        let mut base2i_cycles = 0u64;
        for y in 0..height {
            for x in 0..width {
                let pixel_idx = y * width + x;

                if !self.simulate_cache_access((total_pixels * 4 + pixel_idx) as u64) {
                    metrics.base2i_cache_misses += 1;
                    base2i_cycles += 10;
                }

                // Represent position as complex number
                base2i_cycles += 2; // Convert x+iy

                // Rotate: multiply by i (NATIVE operation)
                base2i_cycles += 1; // Single rotation op
                metrics.base2i_rotation_ops += 1;
                metrics.base2i_native_ops += 1;

                // Convert back to coordinates
                base2i_cycles += 2;

                if !self.simulate_cache_access((total_pixels * 5 + pixel_idx) as u64) {
                    metrics.base2i_cache_misses += 1;
                    base2i_cycles += 10;
                }
            }
        }
        metrics.base2i_cycles = base2i_cycles;

        metrics.native_operations = metrics.base2i_native_ops as u64;
        metrics.calculate_energy();
        metrics.calculate_compaction(total_pixels);

        metrics
    }
}
