use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EnhancedMetrics {
    // Timing
    pub binary_cycles: u64,
    pub base12_cycles: u64,
    pub base2i_cycles: u64,

    // Error correction
    pub binary_corrections: u32,
    pub base12_corrections: u32,
    pub base2i_corrections: u32,

    // Branch prediction
    pub binary_branch_mispredicts: u32,
    pub base12_branch_mispredicts: u32,
    pub base2i_branch_mispredicts: u32,

    // Cache performance
    pub binary_cache_misses: u32,
    pub base12_cache_misses: u32,
    pub base2i_cache_misses: u32,

    // Base 2i specific
    pub base2i_native_ops: u32,
    pub base2i_rotation_ops: u32,

    // NEW: Energy consumption (estimated)
    pub binary_energy_mj: f64,      // millijoules
    pub base12_energy_mj: f64,
    pub base2i_energy_mj: f64,

    // NEW: Data compaction
    pub binary_bits_used: u64,
    pub base12_bits_used: u64,
    pub base2i_bits_used: u64,

    // NEW: Operation breakdown
    pub total_operations: u64,
    pub native_operations: u64,     // Operations done natively in each base
    pub conversion_operations: u64,  // Operations requiring conversion
}

impl Default for EnhancedMetrics {
    fn default() -> Self {
        Self {
            binary_cycles: 0,
            base12_cycles: 0,
            base2i_cycles: 0,
            binary_corrections: 0,
            base12_corrections: 0,
            base2i_corrections: 0,
            binary_branch_mispredicts: 0,
            base12_branch_mispredicts: 0,
            base2i_branch_mispredicts: 0,
            binary_cache_misses: 0,
            base12_cache_misses: 0,
            base2i_cache_misses: 0,
            base2i_native_ops: 0,
            base2i_rotation_ops: 0,
            binary_energy_mj: 0.0,
            base12_energy_mj: 0.0,
            base2i_energy_mj: 0.0,
            binary_bits_used: 0,
            base12_bits_used: 0,
            base2i_bits_used: 0,
            total_operations: 0,
            native_operations: 0,
            conversion_operations: 0,
        }
    }
}

impl EnhancedMetrics {
    /// Calculate energy based on cycle count and operation complexity
    /// Binary: 1.0 pJ/cycle (baseline)
    /// Base12: 1.3 pJ/cycle (conversion overhead)
    /// Base2i: 0.9 pJ/cycle for native ops, 1.4 pJ/cycle for conversions
    pub fn calculate_energy(&mut self) {
        const BINARY_PJ_PER_CYCLE: f64 = 1.0;
        const BASE12_PJ_PER_CYCLE: f64 = 1.3;
        const BASE2I_NATIVE_PJ: f64 = 0.9;
        const BASE2I_CONVERSION_PJ: f64 = 1.4;

        self.binary_energy_mj = (self.binary_cycles as f64 * BINARY_PJ_PER_CYCLE) / 1_000_000.0;
        self.base12_energy_mj = (self.base12_cycles as f64 * BASE12_PJ_PER_CYCLE) / 1_000_000.0;

        let base2i_native_energy = self.base2i_native_ops as f64 * BASE2I_NATIVE_PJ;
        let base2i_conversion_energy = (self.base2i_cycles as f64 - self.base2i_native_ops as f64) * BASE2I_CONVERSION_PJ;
        self.base2i_energy_mj = (base2i_native_energy + base2i_conversion_energy) / 1_000_000.0;
    }

    /// Calculate bits used for data representation
    pub fn calculate_compaction(&mut self, data_size: usize) {
        // Binary: standard 64-bit floats
        self.binary_bits_used = (data_size * 64) as u64;

        // Base 12: needs ~1.08x more bits due to conversion overhead
        self.base12_bits_used = ((data_size as f64 * 64.0 * 1.08) as u64);

        // Base 2i: can be more compact for complex numbers (single representation)
        // but needs more bits for conversion table
        self.base2i_bits_used = (data_size * 56) as u64 + 512; // 512 bits for lookup table
    }

    /// Get speedup factor relative to binary
    pub fn get_speedup(&self, base: &str) -> f64 {
        let cycles = match base {
            "base12" => self.base12_cycles,
            "base2i" => self.base2i_cycles,
            _ => return 1.0,
        };

        if cycles == 0 {
            return 1.0;
        }

        self.binary_cycles as f64 / cycles as f64
    }

    /// Get energy efficiency relative to binary
    pub fn get_energy_efficiency(&self, base: &str) -> f64 {
        let energy = match base {
            "base12" => self.base12_energy_mj,
            "base2i" => self.base2i_energy_mj,
            _ => return 1.0,
        };

        if energy == 0.0 {
            return 1.0;
        }

        self.binary_energy_mj / energy
    }

    /// Get data compaction ratio relative to binary
    pub fn get_compaction_ratio(&self, base: &str) -> f64 {
        let bits = match base {
            "base12" => self.base12_bits_used,
            "base2i" => self.base2i_bits_used,
            _ => return 1.0,
        };

        if bits == 0 {
            return 1.0;
        }

        self.binary_bits_used as f64 / bits as f64
    }
}
